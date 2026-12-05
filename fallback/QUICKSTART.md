# Quick Start: Proxy + Claude Code (FCC)

## One-Time Setup (Terminal 1 - Keep Running)

```powershell
# Start the retry proxy on port 8083
cd C:\projects\fallback
python proxy.py
```

Leave this running. It logs all requests/retries.

---

## In Your Working Terminal (Terminal 2)

```powershell
# Set env vars (do this once per session)
$env:ANTHROPIC_API_KEY="dummy"
$env:ANTHROPIC_BASE_URL="http://127.0.0.1:8083"

# Run Claude with ponytail + RTK
claude --bare --dangerously-skip-permissions --model fable --add-dir "C:/projects/net" -p "/ponytail TU_PROMPT_AQUI"
```

---

## Example Prompts

```powershell
# Fix cargo build
claude --bare --dangerously-skip-permissions --model fable --add-dir "C:/projects/net" -p "/ponytail Resuelve el cargo build en C:/projects/net/engine"

# Review code
claude --bare --dangerously-skip-permissions --model fable --add-dir "C:/projects/net" -p "/ponytail Revisa crates/capture/src/lib.rs"

# Debug issue
claude --bare --dangerously-skip-permissions --model fable --add-dir "C:/projects/net" -p "/ponytail Por que falla el linking con dlltool.exe"
```

---

## Verify Proxy Working

```powershell
# Health check
Invoke-WebRequest http://127.0.0.1:8083/health

# Stats (shows retries)
Invoke-WebRequest http://127.0.0.1:8083/stats
```

---

## Key Flags

| Flag | Purpose |
|------|---------|
| `--bare` | No UI, JSON output |
| `--dangerously-skip-permissions` | Auto-approve tools |
| `--model fable` | Best model for coding |
| `--add-dir` | Allow project access |
| `/ponytail` | **Prefix prompt** - minimal tokens |
| `RTK` | Auto-injected via proxy (token optimizer) |

---

## WSL2 Alternative (for xdp/ebpf features)

```bash
# In WSL2 terminal:
cd /mnt/c/projects/net/engine
export ANTHROPIC_API_KEY="dummy"
export ANTHROPIC_BASE_URL="http://127.0.0.1:8083"
cargo build --release --workspace --features xdp,ebpf,sigma,dsl
```

---

## If Port 8083 Busy

```powershell
netstat -ano | findstr :8083
taskkill /F /PID <PID_FROM_OUTPUT>
```