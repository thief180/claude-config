# Claude Retry Proxy Setup & Usage

## Proxy Configuration

**File:** `C:\projects\fallback\proxy.py`  
**Port:** 8083  
**Target:** Alysha's free Claude Code proxy (127.0.0.1:8082)

### Retry Policy
- **Retry on HTTP codes:** `{429, 500, 502, 503, 504, 529}`
- **Max attempts:** 5
- **Exponential backoff:** 2s → 4s → 8s → 16s → 32s (max 120s)
- **Jitter:** 20%
- **Timeout:** 180s per request

---

## Starting the Proxy

```powershell
# Windows PowerShell
cd C:\projects\fallback
python proxy.py
```

```bash
# WSL2 / Linux
cd /mnt/c/projects/fallback
python3 proxy.py
```

### Verify It's Running
```bash
curl http://127.0.0.1:8083/health
curl http://127.0.0.1:8083/ready
curl http://127.0.0.1:8083/stats
```

---

## Using with Claude Code (FCC - Free Claude Code)

### Environment Variables (Required)
```powershell
$env:ANTHROPIC_API_KEY="dummy"
$env:ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
```

```bash
# WSL2 / Linux
export ANTHROPIC_API_KEY="dummy"
export ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
```

### Run Claude with Proxy + Ponytail + RTK
```powershell
# Windows PowerShell
$env:ANTHROPIC_API_KEY="dummy"
$env:ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
claude --bare --dangerously-skip-permissions --model fable --add-dir "C:/projects/net" -p "/ponytail Resuelve el problema del cargo build"
```

```bash
# WSL2 / Linux
export ANTHROPIC_API_KEY="dummy"
export ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
claude --bare --dangerously-skip-permissions --model fable --add-dir "/mnt/c/projects/net" -p "/ponytail Resuelve el problema del cargo build"
```

### Key Flags Explained
| Flag | Purpose |
|------|---------|
| `--bare` | No UI, JSON output only |
| `--dangerously-skip-permissions` | Auto-approve all tool calls |
| `--model fable` | Use Fable 5.2 (best for coding) |
| `--add-dir` | Allow access to project directory |
| `/ponytail` | **Prefix prompt** - triggers lazy senior dev mode (minimal tokens) |
| `RTK` | Token-optimized CLI proxy (rtk gain, rtk proxy) |

---

## Why Ponytail + RTK?

### Ponytail (`/ponytail`)
- **Lazy senior dev mode** - smallest change that fully solves task
- Cuts token usage ~60-80%
- Levels: `lite`, `full` (default), `ultra`
- Reply fits in one read for busy humans

### RTK (Rust Token Killer)
```bash
rtk gain          # Show token savings analytics
rtk gain --history # Command usage history with savings
rtk discover      # Analyze Claude Code history for missed opportunities
rtk proxy <cmd>   # Execute raw command without filtering
```
- Cuts bash output tokens up to 90%
- Hook-based: `git status` → `rtk git status` (transparent)

---

## Automatic Ponytail + RTK Injection

The proxy **automatically injects** `/ponytail` prefix and RTK context into all Claude API requests (`/v1/messages` endpoint):

- **Prepends** `/ponytail ` to user prompts/messages
- **Adds** RTK system instruction: "Use RTK (Rust Token Killer) for token optimization: rtk gain, rtk proxy. Minimal output, one-read replies."

This means **every request through the proxy** gets token optimization automatically - no need to manually add `/ponytail` in your prompts.

## Proxy Stats Monitoring

```bash
curl http://127.0.0.1:8083/stats | jq
```

**Key metrics:**
- `total_requests` - All requests through proxy
- `retry_requests` - Requests that hit 429/5xx and triggered retry
- `retry_successes` - Retries that eventually succeeded
- `retry_failures` - Exhausted all 5 attempts
- `retry_success_rate` - Success rate of retries
- `avg_latency_ms` - Average latency (includes backoff wait)

---

## Troubleshooting

### Port 8083 Already in Use
```powershell
netstat -ano | findstr :8083
taskkill /F /PID <PID>
```

### Alysha (8082) Not Running
- Check if Alysha's proxy is started on port 8082
- `/ready` endpoint returns `"alysha_reachable": false` if down

### Rate Limits Still Happening
- Increase `MAX_ATTEMPTS` in proxy.py (default 5)
- Increase `MAX_DELAY` (default 120s)
- Check `/stats` for `retry_failures` - if >0, Alysha is overwhelmed

---

## Build in WSL2 (Recommended)

For `xdp`, `ebpf` features (AF_XDP, eBPF - Linux only):

```bash
# In WSL2 terminal
cd /mnt/c/projects/net/engine
export ANTHROPIC_API_KEY="dummy"
export ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
cargo build --release --workspace --features xdp,ebpf,sigma,dsl
```

**Note:** Windows native build fails on `dlltool.exe` (MinGW). WSL2 uses native Linux toolchain.

---

## Quick Reference Card

```powershell
# One-liner to start proxy + run claude with ponytail + RTK
cd C:\projects\fallback; Start-Process python -ArgumentList "proxy.py" -WindowStyle Hidden
$env:ANTHROPIC_API_KEY="dummy"; $env:ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
claude --bare --dangerously-skip-permissions --model fable --add-dir "C:/projects/net" -p "/ponytail TU_PROMPT_AQUI"
```

```bash
# WSL2 equivalent
cd /mnt/c/projects/fallback; nohup python3 proxy.py > proxy.log 2>&1 &
export ANTHROPIC_API_KEY="dummy"
export ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
claude --bare --dangerously-skip-permissions --model fable --add-dir "/mnt/c/projects/net" -p "/ponytail TU_PROMPT_AQUI"
```