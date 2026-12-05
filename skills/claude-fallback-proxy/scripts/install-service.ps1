<#
.SYNOPSIS
    Install Claude Fallback Proxy as a Windows Service using NSSM

.DESCRIPTION
    Installs the fallback proxy as a background Windows service that starts
    automatically at boot. Requires NSSM (Non-Sucking Service Manager).

.PREREQUISITES
    - NSSM installed (https://nssm.cc/download) and in PATH
    - Proxy built in release mode (run start-proxy.ps1 -Build first)
    - Administrator privileges

.EXAMPLE
    .\install-service.ps1
    .\install-service.ps1 -ServiceName "MyClaudeFallback" -AutoStart
#>

param(
    [string]$ServiceName = "ClaudeFallbackProxy",
    [string]$DisplayName = "Claude Fallback Proxy",
    [string]$Description = "Automatic fallback proxy for Claude Code - retries 429/5xx via Gemini/Groq/OpenRouter",
    [string]$ProjectPath = "C:\projects\fallback",
    [switch]$AutoStart = $true,
    [switch]$StartNow = $true
)

$ErrorActionPreference = "Stop"

Write-Host "=== Install Claude Fallback Proxy as Windows Service ===" -ForegroundColor Cyan

# Check for NSSM
if (-not (Get-Command nssm -ErrorAction SilentlyContinue)) {
    Write-Error "NSSM not found in PATH. Install from https://nssm.cc/download"
    exit 1
}

# Check project path
if (-not (Test-Path $ProjectPath)) {
    Write-Error "Project not found at $ProjectPath"
    exit 1
}

# Check binary
$binaryPath = Join-Path $ProjectPath "target\release\claude-fallback-proxy.exe"
if (-not (Test-Path $binaryPath)) {
    Write-Error "Release binary not found at $binaryPath. Run start-proxy.ps1 -Build first."
    exit 1
}

# Check config
$configPath = Join-Path $ProjectPath "config.toml"
if (-not (Test-Path $configPath)) {
    Write-Warning "Config not found at $configPath, service will use defaults"
}

# Create logs directory
$logsDir = Join-Path $ProjectPath "logs"
if (-not (Test-Path $logsDir)) {
    New-Item -ItemType Directory -Path $logsDir | Out-Null
}

Write-Host "Service Name: $ServiceName" -ForegroundColor Gray
Write-Host "Binary: $binaryPath" -ForegroundColor Gray
Write-Host "Config: $configPath" -ForegroundColor Gray
Write-Host "Logs:   $logsDir" -ForegroundColor Gray

# Install service
Write-Host "`nInstalling service..." -ForegroundColor Yellow
nssm install "$ServiceName" "$binaryPath" ""
nssm set "$ServiceName" AppDirectory "$ProjectPath"
nssm set "$ServiceName" AppStdout (Join-Path $logsDir "stdout.log")
nssm set "$ServiceName" AppStderr (Join-Path $logsDir "stderr.log")
nssm set "$ServiceName" AppEnvironmentExtra "FALLBACK_CONFIG=$configPath"
nssm set "$ServiceName" AppEnvironmentExtra "RUST_LOG=info,claude_fallback_proxy=debug"
nssm set "$ServiceName" DisplayName "$DisplayName"
nssm set "$ServiceName" Description "$Description"
nssm set "$ServiceName" Start "SERVICE_AUTO_START"
nssm set "$ServiceName" Type "SERVICE_WIN32_OWN_PROCESS"
nssm set "$ServiceName" ErrorControl "SERVICE_ERROR_NORMAL"

# Restart on failure
nssm set "$ServiceName" AppExit Default Restart
nssm set "$ServiceName" AppThrottle 5000

Write-Host "Service installed!" -ForegroundColor Green

if ($AutoStart) {
    Write-Host "Configuring auto-start..." -ForegroundColor Yellow
    nssm set "$ServiceName" Start "SERVICE_AUTO_START"
}

if ($StartNow) {
    Write-Host "Starting service..." -ForegroundColor Yellow
    nssm start "$ServiceName"
    Start-Sleep -Seconds 2

    # Verify
    $status = nssm status "$ServiceName"
    Write-Host "Status: $status" -ForegroundColor Gray

    if ($status -like "*RUNNING*") {
        Write-Host "Service started successfully!" -ForegroundColor Green
    } else {
        Write-Warning "Service may not have started correctly. Check logs at $logsDir"
    }
}

Write-Host "`n=== Next Steps ===" -ForegroundColor Cyan
Write-Host "1. Configure Claude Code to use the fallback proxy:" -ForegroundColor White
Write-Host "   \$env:ANTHROPIC_BASE_URL = 'http://127.0.0.1:8083'" -ForegroundColor Yellow
Write-Host "   (Add to your PowerShell profile for persistence)" -ForegroundColor Gray
Write-Host "" -ForegroundColor White
Write-Host "2. Test the proxy:" -ForegroundColor White
Write-Host "   curl http://127.0.0.1:8083/health" -ForegroundColor Yellow
Write-Host "   curl http://127.0.0.1:8083/stats" -ForegroundColor Yellow
Write-Host "" -ForegroundColor White
Write-Host "3. View logs:" -ForegroundColor White
Write-Host "   Get-Content $logsDir\stdout.log -Wait" -ForegroundColor Yellow
Write-Host "" -ForegroundColor White
Write-Host "4. Manage service:" -ForegroundColor White
Write-Host "   nssm start $ServiceName" -ForegroundColor Yellow
Write-Host "   nssm stop $ServiceName" -ForegroundColor Yellow
Write-Host "   nssm status $ServiceName" -ForegroundColor Yellow
Write-Host "   nssm remove $ServiceName confirm" -ForegroundColor Yellow