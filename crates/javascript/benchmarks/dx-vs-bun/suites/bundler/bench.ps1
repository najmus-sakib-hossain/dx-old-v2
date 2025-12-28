# Bundler Benchmark Suite
# Compares DX bundler vs Bun bundler performance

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
    Clean up bundle output and caches.
.PARAMETER ProjectPath
    Path to the project directory.
.PARAMETER ClearCache
    Whether to clear bundler caches.
#>
function Clear-BundleArtifacts {
    param(
        [string]$ProjectPath,
        [bool]$ClearCache = $false
    )
    
    # Remove output directories
    $distDir = Join-Path $ProjectPath "dist"
    if (Test-Path $distDir) {
        Remove-Item -Recurse -Force $distDir -ErrorAction SilentlyContinue
    }
    
    $outDir = Join-Path $ProjectPath "out"
    if (Test-Path $outDir) {
        Remove-Item -Recurse -Force $outDir -ErrorAction SilentlyContinue
    }
    
    # Remove bundle files
    Get-ChildItem -Path $ProjectPath -Filter "*.bundle.js" -ErrorAction SilentlyContinue | Remove-Item -Force
    
    if ($ClearCache) {
        # Clear Bun cache
        $bunCache = Join-Path $env:USERPROFILE ".bun"
        if (Test-Path (Join-Path $bunCache "cache")) {
            Remove-Item -Recurse -Force (Join-Path $bunCache "cache") -ErrorAction SilentlyContinue
        }
        
        # Clear DX bundler cache
        $dxCache = Join-Path $ProjectPath ".dx-cache"
        if (Test-Path $dxCache) {
            Remove-Item -Recurse -Force $dxCache -ErrorAction SilentlyContinue
        }
    }
}
