param([switch] $Quick)

$ErrorActionPreference = 'Stop'
$arguments = @((Join-Path $PSScriptRoot 'check.py'))
if ($Quick) { $arguments += '--quick' }
& (Join-Path $PSScriptRoot 'run-python.ps1') @arguments
if ($LASTEXITCODE -ne 0) { throw 'Verification failed' }
