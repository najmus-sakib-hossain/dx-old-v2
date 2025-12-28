# Package Manager Benchmark Suite
# Compares DX package manager vs Bun install performance

param(
    [Parameter(Mandatory = $true)]
    [string]$DxPath,
    [Parameter(Mandatory = $true)]
    [string]$BunPath,
    [int]$Runs = 5,
    [int]$Warmup = 1
)

$ErrorActionPreference = "Stop"
$ScriptRoot = $PSScriptRoot
$FixturesPath = "$ScriptRoot/fixtures"

# Import stats library
. "$ScriptRoot/../../lib/stats.ps1"

<#
.SYNOPSIS
    Clean up installed packages and caches for cold install benchmark.
.PARAMETER ProjectPath
    Path to the project directory.
.PARAMETER ClearCache
    Whether to clear package manager caches.
#>
function Clear-InstallArtifacts {
    param(
        [string]$ProjectPath,
        [bool]$ClearCache = $false
    )
    
    # Remove node_modules
    $nodeModules = Join-Path $ProjectPath "node_modules"
    if (Test-Path $nodeModules) {
        Remove-Item -Recurse -Force $nodeModules -ErrorAction SilentlyContinue
    }
    
    # Remove lock files
    Remove-Item -Path (Join-Path $ProjectPath "package-lock.json") -ErrorAction SilentlyContinue
    Remove-Item -Path (Join-Path $ProjectPath "bun.lockb") -ErrorAction SilentlyContinue
    Remove-Item -Path (Join-Path $ProjectPath "dx.lock") -ErrorAction SilentlyContinue
    
    if ($ClearCache) {
        # Clear Bun cache
        $bunCache = Join-Path $env:USERPROFILE ".bun"
        if (Test-Path $bunCache) {
            Remove-Item -Recurse -Force (Join-Path $bunCache "install") -ErrorAction SilentlyContinue
        }
        
        # Clear DX cache
        $dxCache = Join-Path $env:USERPROFILE ".dx-cache"
        if (Test-Path $dxCache) {
            Remove-Item -Recurse -Force $dxCache -ErrorAction SilentlyContinue
        }
        
        # Clear npm cache (in case DX uses it)
        $npmCache = Join-Path $env:APPDATA "npm-cache"
        if (Test-Path $npmCache) {
            Remove-Item -Recurse -Force $npmCache -ErrorAction SilentlyContinue
        }
    }
}
