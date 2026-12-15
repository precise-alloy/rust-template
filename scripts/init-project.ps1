param(
    [Parameter(Mandatory = $true)][string] $Name,
    [string] $Org,
    [switch] $DryRun
)

$ErrorActionPreference = 'Stop'
$python = if (Get-Command python3 -ErrorAction SilentlyContinue) { 'python3' } else { 'python' }
$arguments = @((Join-Path $PSScriptRoot 'init-project.py'), $Name)
if ($PSBoundParameters.ContainsKey('Org')) { $arguments += "--org=$Org" }
if ($DryRun) { $arguments += '--dry-run' }
& $python @arguments
if ($LASTEXITCODE -ne 0) { throw 'Project initialization failed' }
