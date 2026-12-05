<#
.SYNOPSIS
    Test the Claude Fallback Proxy endpoints

.DESCRIPTION
    Runs health checks and test requests against the running fallback proxy
    to verify it's working correctly.
#>

param(
    [string]$BaseUrl = "http://127.0.0.1:8083",
    [int]$Timeout = 10
)

$ErrorActionPreference = "Stop"

Write-Host "=== Testing Claude Fallback Proxy ===" -ForegroundColor Cyan
Write-Host "Base URL: $BaseUrl" -ForegroundColor Gray

function Test-Endpoint {
    param(
        [string]$Path,
        [string]$Method = "GET",
        [string]$Body = $null,
        [hashtable]$Headers = @{}
    )

    $url = "$BaseUrl$Path"
    Write-Host "`n$Method $url" -ForegroundColor Yellow

    try {
        $params = @{
            Uri         = $url
            Method      = $Method
            TimeoutSec  = $Timeout
            Headers     = $Headers
        }
        if ($Body) { $params.Body = $Body; $params.ContentType = "application/json" }

        $response = Invoke-RestMethod @params
        Write-Host "Status: OK" -ForegroundColor Green
        $response | ConvertTo-Json -Depth 5
        return $true
    }
    catch {
        Write-Host "Status: FAILED" -ForegroundColor Red
        Write-Host "Error: $($_.Exception.Message)" -ForegroundColor Red
        if ($_.Exception.Response) {
            $stream = $_.Exception.Response.GetResponseStream()
            $reader = New-Object System.IO.StreamReader($stream)
            $body = $reader.ReadToEnd()
            Write-Host "Response: $body" -ForegroundColor Red
        }
        return $false
    }
}

$allPassed = $true

# Test 1: Health check
Write-Host "`n=== 1. Health Check ===" -ForegroundColor Cyan
$allPassed = Test-Endpoint "/health" -and $allPassed

# Test 2: Readiness check
Write-Host "`n=== 2. Readiness Check ===" -ForegroundColor Cyan
$allPassed = Test-Endpoint "/ready" -and $allPassed

# Test 3: Statistics
Write-Host "`n=== 3. Statistics ===" -ForegroundColor Cyan
$allPassed = Test-Endpoint "/stats" -and $allPassed

# Test 4: Proxy a simple request (if primary proxy is running)
Write-Host "`n=== 4. Test Proxy Request (to primary) ===" -ForegroundColor Cyan
# This will forward to primary proxy at 127.0.0.1:8080
# Expecting either success or a fallback response
try {
    $result = Test-Endpoint "/v1/models" -Method "GET"
    $allPassed = $result -and $allPassed
}
catch {
    Write-Host "Primary proxy not available (expected if not running)" -ForegroundColor Gray
}

Write-Host "`n=== Summary ===" -ForegroundColor Cyan
if ($allPassed) {
    Write-Host "ALL TESTS PASSED" -ForegroundColor Green
    exit 0
}
else {
    Write-Host "SOME TESTS FAILED" -ForegroundColor Red
    exit 1
}