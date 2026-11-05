$ErrorActionPreference = 'Stop'

$null = [Console]::In.ReadToEnd()
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '../..'))

Push-Location $root
try {
    $status = @(git status --porcelain=v1)
    if ($status.Count -eq 0) {
        exit 0
    }

    & cargo fmt --all --check *> $null
    if ($LASTEXITCODE -ne 0) {
        [Console]::Error.WriteLine("Stop gate blocked: cargo fmt --all --check failed. Run 'cargo fmt --all'.")
        exit 2
    }

    & cargo clippy --workspace --all-targets --all-features --locked -- -D warnings *> $null
    if ($LASTEXITCODE -ne 0) {
        [Console]::Error.WriteLine('Stop gate blocked: cargo clippy failed with warnings/errors.')
        exit 2
    }

    & cargo test --workspace --locked *> $null
    if ($LASTEXITCODE -ne 0) {
        [Console]::Error.WriteLine('Stop gate blocked: cargo test --workspace --locked failed.')
        exit 2
    }

    if (Get-Command rumdl -ErrorAction SilentlyContinue) {
        & rumdl check . .github .ai *> $null
        if ($LASTEXITCODE -ne 0) {
            [Console]::Error.WriteLine('Stop gate blocked: rumdl check . .github .ai failed.')
            exit 2
        }
    }

    exit 0
}
finally {
    Pop-Location
}
