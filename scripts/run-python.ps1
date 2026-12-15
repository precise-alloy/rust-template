# Probe real interpreters: Windows may expose Store aliases even without Python.
$ErrorActionPreference = 'Stop'
$PSNativeCommandUseErrorActionPreference = $false
$names = if ($IsWindows) { 'py', 'python', 'python3' } else { 'python3', 'python' }
foreach ($name in $names) {
    $options = @()
    if ($name -eq 'py') { $options = @('-3') }
    foreach ($python in Get-Command $name -CommandType Application -All -ErrorAction SilentlyContinue) {
        try {
            & $python.Source @options -c 'import sys; sys.exit(sys.version_info < (3, 9))' *> $null
        }
        catch [System.Management.Automation.ApplicationFailedException] {
            continue
        }
        if ($LASTEXITCODE -eq 0) {
            & $python.Source @options @args
            exit $LASTEXITCODE
        }
    }
}
throw 'Install Python 3.9 or newer and make it available on PATH.'
