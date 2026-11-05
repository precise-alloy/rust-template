$ErrorActionPreference = 'Stop'

function Invoke-Checked {
    param([string] $Program, [string[]] $Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) {
        throw "$Program $($Arguments -join ' ') failed with exit code $LASTEXITCODE"
    }
}

$previousRustdocFlags = $env:RUSTDOCFLAGS
Push-Location (Join-Path $PSScriptRoot '..')
try {
    Invoke-Checked cargo @('fmt', '--all', '--check')
    Invoke-Checked cargo @('build', '--workspace', '--all-targets', '--all-features', '--locked')
    Invoke-Checked cargo @('test', '--workspace', '--all-features', '--locked')
    Invoke-Checked cargo @('clippy', '--workspace', '--all-targets', '--all-features', '--locked', '--', '-D', 'warnings')
    $env:RUSTDOCFLAGS = '-D warnings'
    Invoke-Checked cargo @('doc', '--workspace', '--no-deps', '--locked')
    $pythonCmd = if (Get-Command python3 -ErrorAction SilentlyContinue) { 'python3' } else { 'python' }
    Invoke-Checked $pythonCmd @('.github/skills/codebase-consolidation/survey_test.py')
    Invoke-Checked pwsh @('-NoProfile', '-File', 'scripts/verify-package.ps1')
    if (Get-Command cargo-deny -ErrorAction SilentlyContinue) {
        Invoke-Checked cargo @('deny', 'check', 'licenses', 'bans', 'sources')
    }
    if (Get-Command rumdl -ErrorAction SilentlyContinue) {
        Invoke-Checked rumdl @('check', '.', '.github', '.ai')
    }
}
finally {
    $env:RUSTDOCFLAGS = $previousRustdocFlags
    Pop-Location
}
