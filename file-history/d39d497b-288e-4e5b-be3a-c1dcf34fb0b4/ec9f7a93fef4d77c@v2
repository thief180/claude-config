---
name: claude-fallback-proxy
description: Global fallback proxy for Claude Code that automatically retries failed requests (429, 500, 502, 503, 504, 529) via alternative models (Gemini, Groq, OpenRouter at 127.0.0.1:8082) when primary proxy (Alysha's at 127.0.0.1:8080) fails. Use when Claude Code sessions experience rate limits or server errors during long-running tasks like overnight coding.
category: debugging
tags: [fallback, proxy, retry, rate-limit, 429, 5xx, gemini, groq, openrouter, overnight]
status: draft
created: 2026-11-27
updated: 2026-11-27
---

# Claude Fallback Proxy

## Overview

A global skill that provides an automatic fallback proxy for Claude Code. When the primary proxy (Alysha's free Claude Code proxy) returns retryable errors (429 rate limit, 500, 502, 503, 504, 529), the proxy transparently retries the request via alternative models (Gemini, Groq, OpenRouter) running on a local fallback endpoint (127.0.0.1:8082). This enables uninterrupted overnight coding sessions even when the primary proxy hits rate limits or experiences outages.

## When To Use

Use this skill when:
- Running long-running Claude Code tasks overnight or unattended
- Primary proxy (Alysha's) frequently returns 429 rate limit errors
- Primary proxy experiences 5xx server errors
- You need guaranteed continuity for background AI tasks
- You have alternative models available via a local proxy (Gemini, Groq, OpenRouter at 127.0.0.1:8082)

Do NOT use when:
- Primary proxy is stable and doesn't hit rate limits
- You don't have fallback models configured at 127.0.0.1:8082
- You need the exact same model behavior (fallback models may differ in output style)

## Quick Start

### 1. Start the Fallback Proxy

```bash
# Build and run the proxy (one-time setup)
cd ~/projects/fallback
cargo build --release
./target/release/claude-fallback-proxy.exe
# Or run as a service (see Installation below)
```

### 2. Configure Claude Code to Use the Fallback Proxy

```bash
# Set in your shell profile (.bashrc, .zshrc, or PowerShell profile)
export ANTHROPIC_BASE_URL=http://127.0.0.1:8083
export ANTHROPIC_API_KEY=your-api-key  # Still required for auth
```

Or in Claude Code config:
```json
{
  "api_base_url": "http://127.0.0.1:8083"
}
```

### 3. Verify It Works

```bash
# Check health
curl http://127.0.0.1:8083/health
# {"status":"healthy","service":"claude-fallback-proxy","version":"0.1.0"}

# Check stats
curl http://127.0.0.1:8083/stats
```

### 4. Run Your Overnight Task

```bash
# Start your Claude Code task before sleeping
claude-code "continue working on the feature branch..."
# The proxy will handle 429/5xx automatically via fallback models
```

## Core Principles

1. **Transparent Fallback**: Claude Code doesn't need to know about fallback - it just sees successful responses
2. **Priority-Based Model Selection**: Tries models in configured order (Gemini → Groq → OpenRouter by default)
3. **Exponential Backoff with Jitter**: Prevents thundering herd on fallback endpoints
4. **Health Monitoring**: Continuously checks fallback model health, avoids unhealthy models
5. **Statistics & Observability**: Tracks fallback rates, latency, model health via `/stats` endpoint
6. **Graceful Degradation**: If all fallbacks fail, returns clear error instead of hanging

## Configuration

The proxy reads `config.toml` (or `FALLBACK_` environment variables):

```toml
listen_addr = "0.0.0.0:8083"
primary_proxy_url = "http://127.0.0.1:8080"
fallback_url = "http://127.0.0.1:8082"

[retry]
retry_status_codes = [429, 500, 502, 503, 504, 529]
max_fallback_attempts = 3
base_delay = 0.5    # seconds
max_delay = 30      # seconds
jitter = 0.1
retry_network_errors = true

[model_selection]
strategy = "priority"  # or "round_robin", "random", "fastest"
model_endpoints = [
    "gemini:/v1/models/gemini-1.5-pro:generateContent",
    "groq:/v1/chat/completions",
    "openrouter:/v1/chat/completions",
]
sticky_model = true
health_check_interval = 60
```

## Installation as a Service (Windows)

### Option 1: NSSM (Recommended for Background)

```powershell
# Install NSSM: https://nssm.cc/download
nssm install ClaudeFallbackProxy
# Path: C:\projects\fallback\target\release\claude-fallback-proxy.exe
# Startup directory: C:\projects\fallback
nssm set ClaudeFallbackProxy AppStdout C:\projects\fallback\logs\stdout.log
nssm set ClaudeFallbackProxy AppStderr C:\projects\fallback\logs\stderr.log
nssm start ClaudeFallbackProxy
```

### Option 2: Task Scheduler (Run at Login)

Create a task triggered "At log on" with highest privileges:
- Program: `C:\projects\fallback\target\release\claude-fallback-proxy.exe`
- Start in: `C:\projects\fallback`

## Installation as a Service (Linux/macOS)

### systemd

```ini
# /etc/systemd/system/claude-fallback-proxy.service
[Unit]
Description=Claude Fallback Proxy
After=network.target

[Service]
Type=simple
User=youruser
WorkingDirectory=/home/youruser/projects/fallback
ExecStart=/home/youruser/projects/fallback/target/release/claude-fallback-proxy
Restart=always
RestartSec=10
Environment=FALLBACK_CONFIG=/home/youruser/projects/fallback/config.toml

[Install]
WantedBy=multi-user.target
```

```bash
sudo systemctl daemon-reload
sudo systemctl enable --now claude-fallback-proxy
```

## Monitoring & Debugging

### Health Endpoints

```bash
# Basic health
curl http://127.0.0.1:8083/health

# Readiness with stats
curl http://127.0.0.1:8083/ready

# Detailed statistics
curl http://127.0.0.1:8083/stats
```

### Key Metrics to Watch

- `fallback_requests` / `total_requests` - Fallback rate
- `fallback_success_rate` - Should be > 90%
- `model_health` - All models should be "Healthy"
- `avg_latency_ms` - Should be reasonable (< 5000ms)

### Logs

Structured JSON logs show:
```
Fallback succeeded for <request_id> using groq (attempt 1, 245ms)
Model gemini health changed: Healthy -> Degraded
All fallback attempts exhausted for <request_id>
```

## Troubleshooting

### "No healthy fallback models available"
- Check fallback proxy at 127.0.0.1:8082 is running
- Verify model endpoints in config match your proxy's API paths
- Check `/health` on the fallback proxy

### Requests still fail with 429
- Increase `max_fallback_attempts` to 5
- Increase `base_delay` to 1.0 for longer backoff
- Check if all fallback models are also rate limited

### High latency
- Use `strategy = "fastest"` to prefer lower-latency models
- Check model health via `/stats` endpoint

### Proxy won't start
- Check port 8083 is free: `netstat -an | findstr 8083`
- Verify config.toml syntax
- Check logs for specific error

## Related Skills

- See also: `systematic-debugging` - For debugging fallback issues
- Complements: `using-git-worktrees` - For running multiple overnight sessions

## References

- Project: `C:\projects\fallback\` (Rust implementation)
- Primary proxy: Alysha's free Claude Code proxy (port 8080)
- Fallback endpoint: Gemini/Groq/OpenRouter via local proxy (port 8082)
- Configuration: `config.toml` in project directory