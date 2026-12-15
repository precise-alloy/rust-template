param([string] $Output)

$ErrorActionPreference = 'Stop'
$python = if (Get-Command python3 -ErrorAction SilentlyContinue) { 'python3' } else { 'python' }
$arguments = @((Join-Path $PSScriptRoot 'verify-package.py'))
if ($Output) { $arguments += $Output }
& $python @arguments
if ($LASTEXITCODE -ne 0) { throw 'Package verification failed' }
