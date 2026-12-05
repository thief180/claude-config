<#
.SYNOPSIS
    Start the Claude Fallback Proxy service

.DESCRIPTION
    Builds (if needed) and starts the fallback proxy that sits between
    Claude Code and the primary proxy, providing automatic fallback to
    Gemini/Groq/OpenRouter on 429/5xx errors.

.NOTES
    Requires: Rust toolchain (cargo), fallback models at 127.0.0.1:8082
    Primary proxy expected at: 127.0.0.1:8080 (Alysha's)
    Fallback proxy listens on: 127.0.0.1:8083
#>

param(
    [switch]$Build = $true,
    [switch]$Release = $true,
    [string]$Config = "config.toml",
    [string]$ProjectPath = "C:\projects\fallback"
)

$ErrorActionPreference = "Stop"

Write-Host "=== Claude Fallback Proxy Launcher ===" -ForegroundColor Cyan
Write-Host "Project: $ProjectPath" -ForegroundColor Gray
Write-Host "Config:  $Config" -ForegroundColor Gray

# Check if project exists
if (-not (Test-Path $ProjectPath)) {
    Write-Error "Project not found at $ProjectPath"
    exit 1
}

Set-Location $ProjectPath

# Build if requested
if ($Build) {
    Write-Host "`nBuilding..." -ForegroundColor Yellow
    $cargoArgs = @("build")
    if ($Release) { $cargoArgs += "--release" }

    try {
        cargo @cargoArgs
        Write-Host "Build successful!" -ForegroundColor Green
    }
    catch {
        Write-Error "Build failed: $_"
        exit 1
    }
}

# Determine binary path
$binary = if ($Release) { "target\release\claude-fallback-proxy.exe" } else { "target\debug\claude-fallback-proxy.exe" }
$binaryPath = Join-Path $ProjectPath $binary

if (-not (Test-Path $binaryPath)) {
    Write-Error "Binary not found at $binaryPath. Run with -Build first."
    exit 1
}

# Check config
$configPath = Join-Path $ProjectPath $Config
if (-not (Test-Path $configPath)) {
    Write-Warning "Config not found at $configPath, using defaults"
}

# Set environment variables
$env:FALLBACK_CONFIG = $configPath
$env:RUST_LOG = "info,claude_fallback_proxy=debug"

Write-Host "`nStarting proxy..." -ForegroundColor Yellow
Write-Host "Primary:  http://127.0.0.1:8080 (Alysha's)" -ForegroundColor Gray
Write-Host "Fallback: http://127.0.0.1:8082 (Gemini/Groq/OpenRouter)" -ForegroundColor Gray
Write-Host "Listening: http://127.0.0.1:8083" -ForegroundColor Gray
Write-Host "Health:    http://127.0.0.1:8083/health" -ForegroundColor Gray
Write-Host "Stats:     http://127.0.0.1:8083/stats" -ForegroundColor Gray
Write-Host "`nPress Ctrl+C to stop" -ForegroundColor Cyan
Write-Host "Configure Claude Code: \$env:ANTHROPIC_BASE_URL='http://127.0.0.1:8083'" -ForegroundColor Cyan

# Run the proxy
try {
    & $binaryPath
}
catch {
    Write-Error "Proxy failed: $_"
    exit 1
}