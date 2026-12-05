# Snapshot file
# Unset all aliases to avoid conflicts with functions
unalias -a 2>/dev/null || true
shopt -s expand_aliases
# Check for rg availability
if ! hash rg 2>/dev/null && ! typeset -f rg >/dev/null 2>&1; then
  function rg {
  if [[ -x 'C:\Users\Luciano\AppData\Roaming\npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe' ]]; then
  ARGV0=rg 'C:\Users\Luciano\AppData\Roaming\npm\node_modules\@anthropic-ai\claude-code\bin\claude.exe' ${1+"$@"}
  elif [[ -x /c/Users/Luciano/.local/bin/claude.exe ]]; then
  ARGV0=rg /c/Users/Luciano/.local/bin/claude.exe ${1+"$@"}
  else command rg ${1+"$@"}; fi
}
fi
# Shadow pkill to refuse patterns matching the CLI process
unalias pkill 2>/dev/null || true
function pkill {
  if [ -n "${CLAUDE_PID:-}" ] && [ -r "/proc/${CLAUDE_PID}/comm" ]; then
    local _cc_skip="" _cc_a
    local -a _cc_probe=()
    for _cc_a in ${1+"$@"}; do
      if [ -n "$_cc_skip" ]; then _cc_skip=""; continue; fi
      case "$_cc_a" in
        --signal) _cc_skip=1 ;;
        --signal=*|-e|--echo) ;;
        -[0-9]*) ;;
        -[PUGOF]?*) _cc_probe+=("$_cc_a") ;;
        -[ABCDEFGHIJKLMNOPQRSTUVWXYZ][ABCDEFGHIJKLMNOPQRSTUVWXYZ0-9]*) ;;
        *) _cc_probe+=("$_cc_a") ;;
      esac
    done
    if command pgrep ${_cc_probe[@]+"${_cc_probe[@]}"} 2>/dev/null | command grep -qx "${CLAUDE_PID}"; then
      printf 'pkill: refusing to run — this pattern matches the Claude CLI process (PID %s). Narrow the pattern, or target your own children with `pkill -P $$ ...`.\n' "${CLAUDE_PID}" >&2
      return 1
    fi
  fi
  command pkill ${1+"$@"}
}
export PATH=/c/Users/Luciano/bin:/ucrt64/bin:/usr/local/bin:/usr/bin:/bin:/ucrt64/bin:/usr/bin:/c/Users/Luciano/bin:/c/Windows/system32:/c/Windows:/c/Windows/System32/Wbem:/c/Windows/System32/WindowsPowerShell/v1.0:/c/Windows/System32/OpenSSH:/c/Program\ Files/Process\ Lasso:/c/Program\ Files/nodejs:/c/ProgramData/chocolatey/bin:/cmd:/c/Program\ Files/Tailscale:/c/Program\ Files/WSL:/c/Users/Luciano/AppData/Local/hermes/bin:/c/Users/Luciano/.local/bin:/c/Users/Luciano/AppData/Local/Programs/Python/Python312/Scripts:/c/Users/Luciano/AppData/Local/Programs/Python/Python312:/c/Users/Luciano/AppData/Local/Programs/Python/Launcher:/c/Users/Luciano/AppData/Local/Microsoft/WindowsApps:/c/aircrack-ng/bin:/c/Users/Luciano/AppData/Roaming/npm:/c/Users/Luciano/AppData/Local/Programs/Microsoft\ VS\ Code/bin:/c/Users/Luciano/AppData/Local/GitHubCopilotCLI:/c/Users/Luciano/AppData/Local/Programs/Microsoft\ VS\ Code/bin/copilot-shim:/c/Users/Luciano/.lmstudio/bin:/c/Users/Luciano/AppData/Local/Programs/Ollama:/c/Users/Luciano/.bun/bin:/c/Program\ Files\ \(x86\)/Nmap:/c/Users/Luciano/AppData/Local/Programs/DockerDesktop/resources/bin:/c/Users/Luciano/AppData/Local/Pandoc:/usr/bin/vendor_perl:/usr/bin/core_perl
export PATH='/c/Users/Luciano/bin:/ucrt64/bin:/usr/local/bin:/usr/bin:/bin:/ucrt64/bin:/usr/bin:/c/Users/Luciano/bin:/c/Windows/system32:/c/Windows:/c/Windows/System32/Wbem:/c/Windows/System32/WindowsPowerShell/v1.0:/c/Windows/System32/OpenSSH:/c/Program Files/Process Lasso:/c/Program Files/nodejs:/c/ProgramData/chocolatey/bin:/cmd:/c/Program Files/Tailscale:/c/Program Files/WSL:/c/Users/Luciano/AppData/Local/hermes/bin:/c/Users/Luciano/.local/bin:/c/Users/Luciano/AppData/Local/Programs/Python/Python312/Scripts:/c/Users/Luciano/AppData/Local/Programs/Python/Python312:/c/Users/Luciano/AppData/Local/Programs/Python/Launcher:/c/Users/Luciano/AppData/Local/Microsoft/WindowsApps:/c/aircrack-ng/bin:/c/Users/Luciano/AppData/Roaming/npm:/c/Users/Luciano/AppData/Local/Programs/Microsoft VS Code/bin:/c/Users/Luciano/AppData/Local/GitHubCopilotCLI:/c/Users/Luciano/AppData/Local/Programs/Microsoft VS Code/bin/copilot-shim:/c/Users/Luciano/.lmstudio/bin:/c/Users/Luciano/AppData/Local/Programs/Ollama:/c/Users/Luciano/.bun/bin:/c/Program Files (x86)/Nmap:/c/Users/Luciano/AppData/Local/Programs/DockerDesktop/resources/bin:/c/Users/Luciano/AppData/Local/Pandoc:/usr/bin/vendor_perl:/usr/bin/core_perl'
