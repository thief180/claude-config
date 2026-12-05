#!/usr/bin/env python3
"""
Claude Retry Proxy - Python Version
No compilation needed, runs directly with Python 3.8+

Forwards requests to Alysha's free Claude Code proxy (127.0.0.1:8082).
On 429/500/502/503/504/529, RETRIES THE SAME REQUEST to Alysha with exponential backoff.
Does NOT use other models - only retries Alysha until it works.
"""

import asyncio
import json
import logging
import random
import time
import os
from dataclasses import dataclass, field
from urllib.parse import urljoin
from typing import Dict, Any, Optional

import aiohttp
from aiohttp import web

# ─── Config ──────────────────────────────────────────────────────────────
LISTEN_HOST = os.getenv("FALLBACK_LISTEN_HOST", "0.0.0.0")
LISTEN_PORT = int(os.getenv("FALLBACK_LISTEN_PORT", "8083"))

# Alysha's free Claude Code proxy (the ONLY target)
ALYSHA_URL = os.getenv("FALLBACK_ALYSHA_URL", "http://127.0.0.1:8082")

RETRY_CODES = {429, 500, 502, 503, 504, 529}
MAX_ATTEMPTS = int(os.getenv("FALLBACK_MAX_ATTEMPTS", "5"))  # More retries for rate limits
BASE_DELAY = float(os.getenv("FALLBACK_BASE_DELAY", "2.0"))  # Start at 2s for rate limits
MAX_DELAY = float(os.getenv("FALLBACK_MAX_DELAY", "120"))    # Up to 2 minutes
JITTER = float(os.getenv("FALLBACK_JITTER", "0.2"))
REQUEST_TIMEOUT = int(os.getenv("FALLBACK_TIMEOUT", "180"))

# ─── Logging ─────────────────────────────────────────────────────────────
logging.basicConfig(
    level=logging.INFO,
    format="%(asctime)s %(levelname)s %(name)s: %(message)s"
)
log = logging.getLogger("claude-retry-proxy")

# ─── State ───────────────────────────────────────────────────────────────
@dataclass
class ProxyStats:
    total_requests: int = 0
    retry_requests: int = 0
    retry_successes: int = 0
    retry_failures: int = 0
    total_latency_ms: float = 0.0
    start_time: float = field(default_factory=time.time)

stats = ProxyStats()

# ─── Helpers ─────────────────────────────────────────────────────────────
def calc_delay(attempt: int) -> float:
    """Exponential backoff with jitter."""
    delay = min(BASE_DELAY * (2 ** (attempt - 1)), MAX_DELAY)
    jitter_factor = 1.0 + (random.random() * 2 - 1) * JITTER
    return delay * jitter_factor


def inject_ponytail_rtk(body: bytes) -> bytes:
    """
    Inject /ponytail prefix and RTK context into Claude API requests.
    Targets /v1/messages endpoint with 'prompt' or 'messages' field.
    """
    if not body:
        return body

    try:
        text = body.decode('utf-8')
        if not text.strip().startswith('{'):
            return body  # Not JSON, skip injection

        data = json.loads(text)

        # Handle different request formats
        if 'prompt' in data and isinstance(data['prompt'], str):
            # Direct prompt format
            if not data['prompt'].strip().startswith('/ponytail'):
                data['prompt'] = '/ponytail ' + data['prompt']
                # Add RTK instruction as system context
                if 'system' not in data:
                    data['system'] = "Use RTK (Rust Token Killer) for token optimization: rtk gain, rtk proxy. Minimal output, one-read replies."
                else:
                    data['system'] += "\nUse RTK (Rust Token Killer) for token optimization: rtk gain, rtk proxy. Minimal output, one-read replies."

        elif 'messages' in data and isinstance(data['messages'], list):
            # Messages format - prepend to first user message
            for msg in data['messages']:
                if msg.get('role') == 'user':
                    content = msg.get('content')
                    if isinstance(content, str):
                        if not content.strip().startswith('/ponytail'):
                            msg['content'] = '/ponytail ' + content
                        break
                    elif isinstance(content, list):
                        # Handle content blocks format
                        for block in content:
                            if block.get('type') == 'text' and isinstance(block.get('text'), str):
                                if not block['text'].strip().startswith('/ponytail'):
                                    block['text'] = '/ponytail ' + block['text']
                                break
                        break
            # Add RTK to system if present
            if 'system' in data:
                if isinstance(data['system'], str):
                    data['system'] += "\nUse RTK (Rust Token Killer) for token optimization: rtk gain, rtk proxy. Minimal output, one-read replies."
                elif isinstance(data['system'], list):
                    for block in data['system']:
                        if block.get('type') == 'text' and isinstance(block.get('text'), str):
                            block['text'] += "\nUse RTK (Rust Token Killer) for token optimization: rtk gain, rtk proxy. Minimal output, one-read replies."
                            break
            elif 'system' not in data:
                data['system'] = "Use RTK (Rust Token Killer) for token optimization: rtk gain, rtk proxy. Minimal output, one-read replies."

        return json.dumps(data, separators=(',', ':')).encode('utf-8')
    except json.JSONDecodeError as e:
        log.debug(f"JSON decode error, skipping injection: {e}")
        return body
    except Exception as e:
        log.debug(f"Could not inject ponytail/RTK: {e}")
        return body


async def forward_request(
    session: aiohttp.ClientSession,
    method: str,
    url: str,
    headers: Dict,
    body: bytes,
    request_id: str
) -> tuple[int, bytes, Dict]:
    """Forward request and return status, body, headers."""
    # Filter hop-by-hop headers
    filtered_headers = {
        k: v for k, v in headers.items()
        if k.lower() not in {"connection", "keep-alive", "proxy-authenticate",
                             "proxy-authorization", "te", "trailers",
                             "transfer-encoding", "upgrade", "host"}
    }
    filtered_headers["X-Request-ID"] = request_id

    timeout = aiohttp.ClientTimeout(total=REQUEST_TIMEOUT)
    async with session.request(method, url, headers=filtered_headers, data=body, timeout=timeout) as resp:
        resp_body = await resp.read()
        resp_headers = dict(resp.headers)
        return resp.status, resp_body, resp_headers

# ─── Request Handler ─────────────────────────────────────────────────────
async def handle_request(request: web.Request) -> web.Response:
    request_id = f"req-{int(time.time() * 1000)}-{random.randint(1000,9999)}"
    start_time = time.time()
    path = request.path_qs
    method = request.method
    body = await request.read()
    headers = dict(request.headers)

    stats.total_requests += 1
    target_url = urljoin(ALYSHA_URL, path)

    # Inject /ponytail + RTK into request body for Claude API calls (DISABLED - corrupts large bodies)
    # TODO: Fix injection for streaming/large request bodies
    # if path.startswith('/v1/messages'):
    #     log.info(f"[{request_id}] Request body preview: {body[:500]}")
    #     modified_body = inject_ponytail_rtk(body)
    #     log.info(f"[{request_id}] Modified body preview: {modified_body[:500]}")
    # else:
    modified_body = body

    log.info(f"[{request_id}] {method} {path} -> Alysha (attempt 1/{MAX_ATTEMPTS})")

    async with aiohttp.ClientSession() as session:
        for attempt in range(1, MAX_ATTEMPTS + 1):
            if attempt > 1:
                log.info(f"[{request_id}] Retry {attempt}/{MAX_ATTEMPTS} -> Alysha")

            try:
                status, resp_body, resp_headers = await forward_request(
                    session, method, target_url, headers, modified_body, request_id
                )

                latency = (time.time() - start_time) * 1000
                stats.total_latency_ms += latency

                if status not in RETRY_CODES:
                    if attempt > 1:
                        stats.retry_successes += 1
                        log.info(f"[{request_id}] Alysha OK on retry {attempt}: {status} ({latency:.0f}ms)")
                    else:
                        log.info(f"[{request_id}] Alysha OK: {status} ({latency:.0f}ms)")
                    return web.Response(
                        status=status,
                        body=resp_body,
                        headers=resp_headers
                    )

                # Retryable status code
                log.warning(f"[{request_id}] Alysha returned {status} (retryable)")

                if attempt < MAX_ATTEMPTS:
                    stats.retry_requests += 1
                    delay = calc_delay(attempt)
                    log.info(f"[{request_id}] Waiting {delay:.1f}s before retry...")
                    await asyncio.sleep(delay)
                    continue
                else:
                    stats.retry_failures += 1
                    log.error(f"[{request_id}] Max retries ({MAX_ATTEMPTS}) reached, giving up")

            except Exception as e:
                log.warning(f"[{request_id}] Alysha error: {e}")
                if attempt < MAX_ATTEMPTS:
                    stats.retry_requests += 1
                    delay = calc_delay(attempt)
                    log.info(f"[{request_id}] Waiting {delay:.1f}s before retry...")
                    await asyncio.sleep(delay)
                    continue
                else:
                    stats.retry_failures += 1
                    log.error(f"[{request_id}] Max retries ({MAX_ATTEMPTS}) reached after errors")

        # All attempts failed
        total_latency = (time.time() - start_time) * 1000
        stats.total_latency_ms += total_latency

        return web.Response(
            status=502,
            text=json.dumps({
                "error": f"Alysha unavailable after {MAX_ATTEMPTS} attempts (retryable errors: {sorted(RETRY_CODES)})",
                "code": 502,
                "request_id": request_id
            }),
            content_type="application/json"
        )

# ─── Health/Stats Endpoints ──────────────────────────────────────────────
async def health(request: web.Request) -> web.Response:
    return web.json_response({
        "status": "healthy",
        "service": "claude-fallback-proxy",
        "version": "0.1.0-python",
        "mode": "retry-only (Alysha)"
    })

async def readiness(request: web.Request) -> web.Response:
    # Check if Alysha is reachable
    try:
        async with aiohttp.ClientSession() as session:
            async with session.get(ALYSHA_URL + "/health", timeout=aiohttp.ClientTimeout(total=3)) as resp:
                alysha_ok = resp.status < 500
    except Exception:
        alysha_ok = False

    return web.json_response({
        "ready": alysha_ok,
        "alysha_reachable": alysha_ok,
        "target": ALYSHA_URL
    }, status=200 if alysha_ok else 503)

async def stats_endpoint(request: web.Request) -> web.Response:
    uptime = time.time() - stats.start_time
    return web.json_response({
        "uptime_seconds": int(uptime),
        "total_requests": stats.total_requests,
        "retry_requests": stats.retry_requests,
        "retry_successes": stats.retry_successes,
        "retry_failures": stats.retry_failures,
        "retry_success_rate": (
            stats.retry_successes / stats.retry_requests
            if stats.retry_requests > 0 else 0
        ),
        "avg_latency_ms": round(
            stats.total_latency_ms / stats.total_requests, 1
        ) if stats.total_requests > 0 else 0,
        "config": {
            "target": ALYSHA_URL,
            "max_attempts": MAX_ATTEMPTS,
            "retry_codes": sorted(RETRY_CODES),
            "base_delay_sec": BASE_DELAY,
            "max_delay_sec": MAX_DELAY
        }
    })

# ─── Main ────────────────────────────────────────────────────────────────
async def init_app() -> web.Application:
    app = web.Application()

    # Routes
    app.router.add_get("/health", health)
    app.router.add_get("/ready", readiness)
    app.router.add_get("/stats", stats_endpoint)
    app.router.add_route("*", "/{tail:.*}", handle_request)

    # Startup
    async def on_startup(app: web.Application):
        log.info(f"Proxy started on http://{LISTEN_HOST}:{LISTEN_PORT}")
        log.info(f"Target (Alysha): {ALYSHA_URL}")
        log.info(f"Retry on: {sorted(RETRY_CODES)} | Max attempts: {MAX_ATTEMPTS}")
        log.info(f"Backoff: {BASE_DELAY}s → {MAX_DELAY}s (jitter: {JITTER})")

    app.on_startup.append(on_startup)

    return app

if __name__ == "__main__":
    print("=" * 60)
    print("Claude Retry Proxy (Python) - Retries Alysha on 429/5xx")
    print("=" * 60)
    print(f"Listening:  http://{LISTEN_HOST}:{LISTEN_PORT}")
    print(f"Target:     {ALYSHA_URL} (Alysha's free Claude Code)")
    print(f"Retry on:   {sorted(RETRY_CODES)}")
    print(f"Max attempts: {MAX_ATTEMPTS}")
    print(f"Backoff:    {BASE_DELAY}s → {MAX_DELAY}s (exponential + jitter)")
    print("=" * 60)
    print("Configure Claude Code:")
    print(f"  $env:ANTHROPIC_BASE_URL = 'http://127.0.0.1:{LISTEN_PORT}'")
    print("=" * 60)

    web.run_app(init_app(), host=LISTEN_HOST, port=LISTEN_PORT)