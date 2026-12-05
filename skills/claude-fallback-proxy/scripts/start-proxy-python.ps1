<#
.SYNOPSIS
    Start the Python version of Claude Fallback Proxy (no Rust needed)

.DESCRIPTION
    Runs the proxy directly with Python. Requires Python 3.8+ and aiohttp.
    Installs dependencies automatically if needed.
#>

param(
    [string]$ProjectPath = "C:\projects\fallback",
    [switch]$InstallDeps = $true
)

$ErrorActionPreference = "Stop"

Write-Host "=== Claude Fallback Proxy (Python) ===" -ForegroundColor Cyan

# Check Python
$python = "python"
if (-not (Get-Command $python -ErrorAction SilentlyContinue)) {
    $python = "python3"
}
if (-not (Get-Command $python -ErrorAction SilentlyContinue)) {
    Write-Error "Python not found. Install from https://python.org or 'winget install Python.Python.3.12'"
    exit 1
}

$version = & $python --version
Write-Host "Using: $version" -ForegroundColor Gray

# Check project
if (-not (Test-Path $ProjectPath)) {
    Write-Error "Project not found at $ProjectPath"
    exit 1
}

Set-Location $ProjectPath

# Install dependencies
if ($InstallDeps) {
    Write-Host "`nInstalling dependencies..." -ForegroundColor Yellow
    try {
        & $python -m pip install -r requirements.txt -q
        Write-Host "Dependencies installed!" -ForegroundColor Green
    }
    catch {
        Write-Warning "Could not install deps automatically. Run manually: $python -m pip install aiohttp"
    }
}

# Check proxy.py exists
$proxyScript = Join-Path $ProjectPath "proxy.py"
if (-not (Test-Path $proxyScript)) {
    Write-Error "proxy.py not found at $proxyScript"
    exit 1
}

Write-Host "`nStarting proxy..." -ForegroundColor Yellow
Write-Host "Primary:  http://127.0.0.1:8080 (Alysha's)" -ForegroundColor Gray
Write-Host "Fallback: http://127.0.0.1:8082 (Gemini/Groq/OpenRouter)" -ForegroundColor Gray
Write-Host "Listening: http://127.0.0.1:8083" -ForegroundColor Gray
Write-Host "Health:    http://127.0.0.1:8083/health" -ForegroundColor Gray
Write-Host "Stats:     http://127.0.0.1:8083/stats" -ForegroundColor Gray
Write-Host "`nPress Ctrl+C to stop" -ForegroundColor Cyan
Write-Host "Configure Claude Code: `$env:ANTHROPIC_BASE_URL='http://127.0.0.1:8083'" -ForegroundColor Cyan

# Run
try {
    & $python $proxyScript
}
catch {
    Write-Error "Proxy failed: $_"
    exit 1
}