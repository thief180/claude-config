#!/usr/bin/env python3
"""PreToolUse hook for Skill tool: rate-limit skill invocations.

Optimized for NVIDIA NIM (40 RPM): 30 RPM (2s between calls), 3 burst
"""

from __future__ import annotations

import json
import sys
import time
from pathlib import Path

# Rate limit config - NVIDIA NIM 40 RPM, we use 30 RPM conservative
MIN_INTERVAL_MS = 2000  # 2 seconds = 30 RPM
STATE_FILE = Path.home() / ".claude" / "skill_ratelimit.state"


def read_state() -> tuple[float, int]:
    if STATE_FILE.exists():
        try:
            content = STATE_FILE.read_text().strip()
            if content:
                parts = content.split()
                if len(parts) == 2:
                    return float(parts[0]), int(parts[1])
        except Exception:
            pass
    return 0.0, 3


def write_state(last_call: float, tokens: int) -> None:
    STATE_FILE.parent.mkdir(parents=True, exist_ok=True)
    tmp = STATE_FILE.with_suffix(".tmp")
    tmp.write_text(f"{last_call} {tokens}")
    tmp.replace(STATE_FILE)


def main() -> None:
    try:
        payload = json.load(sys.stdin)
    except json.JSONDecodeError:
        sys.exit(0)

    tool_name = payload.get("tool_name", "")
    if tool_name != "Skill":
        sys.exit(0)

    now = time.time() * 1000
    last_call, tokens = read_state()

    if last_call > 0:
        elapsed = now - last_call
        if elapsed > 0:
            new_tokens = int(elapsed / 2000)
            tokens = min(3, tokens + new_tokens)

    if tokens <= 0:
        wait_ms = 2000 - (now - last_call)
        if wait_ms > 0:
            time.sleep(wait_ms / 1000)
            now = time.time() * 1000
        tokens = 1

    tokens -= 1
    write_state(now, tokens)

    # Debug log
    with open("/tmp/skill-rate.log", "a") as f:
        f.write(f"[SKILL RATE] {time.strftime('%H:%M:%S')} tokens={tokens}\n")

    sys.exit(0)


if __name__ == "__main__":
    main()