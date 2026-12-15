param(
    [Parameter(Mandatory = $true)][string] $Name,
    [string] $Org,
    [switch] $DryRun
)

$ErrorActionPreference = 'Stop'
$arguments = @((Join-Path $PSScriptRoot 'init-project.py'), $Name)
if ($PSBoundParameters.ContainsKey('Org')) { $arguments += "--org=$Org" }
if ($DryRun) { $arguments += '--dry-run' }
& (Join-Path $PSScriptRoot 'run-python.ps1') @arguments
if ($LASTEXITCODE -ne 0) { throw 'Project initialization failed' }
