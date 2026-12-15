param([string] $Output)

$ErrorActionPreference = 'Stop'
$arguments = @((Join-Path $PSScriptRoot 'verify-package.py'))
if ($Output) { $arguments += $Output }
& (Join-Path $PSScriptRoot 'run-python.ps1') @arguments
if ($LASTEXITCODE -ne 0) { throw 'Package verification failed' }
