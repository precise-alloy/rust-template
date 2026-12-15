param([switch] $Quick)

$ErrorActionPreference = 'Stop'
$python = if (Get-Command python3 -ErrorAction SilentlyContinue) { 'python3' } else { 'python' }
$arguments = @((Join-Path $PSScriptRoot 'check.py'))
if ($Quick) { $arguments += '--quick' }
& $python @arguments
if ($LASTEXITCODE -ne 0) { throw 'Verification failed' }
