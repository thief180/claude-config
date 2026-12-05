# Claude Fallback Proxy

A proxy server that sits between **Claude Code** and your primary proxy (Alysha's free Claude Code proxy). When the primary proxy returns retryable errors (429, 500, 502, 503, 504, 529), it automatically retries the request via alternative models (Gemini, Groq, OpenRouter) available at `127.0.0.1:8082`.

## Architecture

```
┌─────────────┐     ┌──────────────────────┐     ┌─────────────────┐
│ Claude Code │────▶│  Fallback Proxy      │────▶│ Primary Proxy   │
│  (Client)   │     │  (Port 8083)         │     │  (Alysha, 8080) │
└─────────────┘     └──────────────────────┘     └─────────────────┘
                           │
                           ▼ (on 429/5xx)
                    ┌──────────────────────┐
                    │ Fallback Models      │
                    │ (127.0.0.1:8082)     │
                    │  • Gemini            │
                    │  • Groq              │
                    │  • OpenRouter        │
                    └──────────────────────┘
```

## Features

- **Automatic fallback** on 429 (rate limit), 500, 502, 503, 504, 529
- **Multiple model support**: Gemini, Groq, OpenRouter via single endpoint
- **Configurable retry strategies**: priority, round-robin, random, fastest
- **Exponential backoff** with jitter
- **Health checks** for fallback models
- **Metrics & monitoring** via `/health`, `/ready`, `/stats`
- **Runs as background service** - perfect for overnight coding sessions

## Quick Start

### 1. Build

```bash
cd C:/projects/fallback
cargo build --release
```

### 2. Configure

Copy `config.toml` to `config.local.toml` and adjust if needed:

```toml
listen_addr = "0.0.0.0:8083"
primary_proxy_url = "http://127.0.0.1:8080"  # Alysha's proxy
fallback_url = "http://127.0.0.1:8082"       # Your Gemini/Groq/OpenRouter proxy
```

Or use environment variables:
```bash
set FALLBACK_LISTEN_ADDR=0.0.0.0:8083
set FALLBACK_PRIMARY_PROXY_URL=http://127.0.0.1:8080
set FALLBACK_FALLBACK_URL=http://127.0.0.1:8082
```

### 3. Run

```bash
# Foreground
cargo run --release

# Or use the built binary
./target/release/claude-fallback-proxy.exe
```

### 4. Configure Claude Code

Set the proxy to use the fallback proxy instead of Alysha's directly:

```bash
# In your shell/profile
export ANTHROPIC_BASE_URL=http://127.0.0.1:8083
export ANTHROPIC_API_KEY=your-key  # Still needed for auth
```

Or in Claude Code config:
```json
{
  "api_base_url": "http://127.0.0.1:8083"
}
```

## How It Works

1. **Claude Code** sends request to **Fallback Proxy (8083)**
2. **Fallback Proxy** forwards to **Primary Proxy (8080 - Alysha)**
3. If primary returns **429, 500, 502, 503, 504, or 529**:
   - Proxy selects a fallback model (Gemini/Groq/OpenRouter)
   - Retries request via **Fallback Endpoint (8082)**
   - Up to 3 attempts with exponential backoff
4. Returns successful response to Claude Code

## Model Selection Strategies

| Strategy | Behavior |
|----------|----------|
| `priority` | Tries models in configured order (default) |
| `round_robin` | Cycles through healthy models |
| `random` | Randomly picks a healthy model |
| `fastest` | Picks model with lowest recent latency |

## Endpoints

| Endpoint | Description |
|----------|-------------|
| `GET /health` | Basic health check |
| `GET /ready` | Readiness check with stats |
| `GET /stats` | Detailed statistics |
| `/*` | Proxies all other requests |

## Running as a Service (Windows)

### Option 1: NSSM (Non-Sucking Service Manager)

```powershell
# Install NSSM if not present
# https://nssm.cc/download

nssm install ClaudeFallbackProxy
# Path: C:\projects\fallback\target\release\claude-fallback-proxy.exe
# Startup directory: C:\projects\fallback
# Arguments: (empty)
nssm set ClaudeFallbackProxy AppStdout C:\projects\fallback\logs\stdout.log
nssm set ClaudeFallbackProxy AppStderr C:\projects\fallback\logs\stderr.log
nssm start ClaudeFallbackProxy
```

### Option 2: Task Scheduler (Run at startup)

Create a basic task that runs at login with highest privileges.

## Running as a Service (Linux/macOS)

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

## Monitoring

### Check health
```bash
curl http://127.0.0.1:8083/health
# {"status":"healthy","service":"claude-fallback-proxy","version":"0.1.0"}

curl http://127.0.0.1:8083/ready
# {"ready":true,"stats":{...}}

curl http://127.0.0.1:8083/stats
# {"uptime_seconds":3600,"total_requests":150,"fallback_requests":12,...}
```

### Logs

The proxy logs structured JSON logs. Key events:
- `Fallback succeeded for <request_id> using groq (attempt 1, 245ms)`
- `All fallback attempts exhausted for <request_id>`
- `Model gemini health changed: Healthy -> Degraded`

## Configuration Reference

See `config.toml` for all options. Key settings:

```toml
[retry]
retry_status_codes = [429, 500, 502, 503, 504, 529]
max_fallback_attempts = 3
base_delay = 0.5    # seconds
max_delay = 30      # seconds
jitter = 0.1        # 10% jitter
retry_network_errors = true

[model_selection]
strategy = "priority"
model_endpoints = [
    "gemini:/v1/models/gemini-1.5-pro:generateContent",
    "groq:/v1/chat/completions",
    "openrouter:/v1/chat/completions",
]
sticky_model = true
health_check_interval = 60
```

## Troubleshooting

### "No healthy fallback models available"
- Check that your fallback proxy at `127.0.0.1:8082` is running
- Verify the model endpoints in config match your proxy's API paths
- Check `/health` on the fallback proxy

### Requests still fail with 429
- Increase `max_fallback_attempts`
- Increase `base_delay` for longer backoff
- Check if all fallback models are also rate limited

### High latency
- Use `strategy = "fastest"` to prefer lower-latency models
- Check model health via `/stats` endpoint

## License

MIT