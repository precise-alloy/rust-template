$ErrorActionPreference = 'Stop'
try {
    & (Join-Path $PSScriptRoot '../run-python.ps1') (Join-Path $PSScriptRoot '../check.py') --stop
    if ($LASTEXITCODE -ne 0) { exit 2 }
}
catch {
    [Console]::Error.WriteLine("Stop gate blocked: $_")
    exit 2
}
