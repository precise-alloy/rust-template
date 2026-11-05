param([string] $Output = 'target/package-consumer')

$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))

function Invoke-Checked {
    param([string] $Program, [string[]] $Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program $($Arguments -join ' ') failed with exit code $LASTEXITCODE" }
}

function New-Consumer {
    param([string] $Directory, [string] $Crate)
    $crate = $Crate.Replace('\', '/')
    New-Item -ItemType Directory -Force -Path (Join-Path $Directory 'src') | Out-Null
    Copy-Item -LiteralPath (Join-Path $root 'Cargo.lock') -Destination $Directory
    Set-Content -LiteralPath (Join-Path $Directory 'Cargo.toml') -Value @"
[package]
name = "package-consumer"
version = "0.0.0"
edition = "2024"
publish = false

[workspace]

[dependencies]
rust-template = { path = "$crate" }
"@
    Set-Content -LiteralPath (Join-Path $Directory 'src/main.rs') -Value @'
use rust_template::{Config, Engine, Limit, OutputMode};

fn main() -> rust_template::Result<()> {
    let limit = Limit::try_new(8)?;
    let config = Config::new()
        .output_mode(OutputMode::Detailed)
        .max_items(limit)
        .prefix("verify");
    let engine = Engine::new(config);
    let report = engine.process(["alpha", "beta"])?;
    println!("{}", report.render());
    Ok(())
}
'@
}

function Invoke-Consumer {
    param([string] $Directory)
    $env:CARGO_TARGET_DIR = Join-Path $Output 'target'
    Push-Location $Directory
    try {
        $result = @(cargo run --quiet --release --offline)
        if ($LASTEXITCODE -ne 0) { throw "consumer failed in $Directory" }
        $result -join "`n"
    }
    finally {
        Pop-Location
        Remove-Item Env:CARGO_TARGET_DIR
    }
}

Push-Location $root
try {
    $version = (cargo metadata --format-version 1 --no-deps --locked | ConvertFrom-Json).packages |
        Where-Object name -eq 'rust-template' | Select-Object -ExpandProperty version

    $files = @(cargo package --locked --allow-dirty -p rust-template --list | ForEach-Object { $_.Replace('\', '/') })
    if ($LASTEXITCODE -ne 0) { throw 'package inventory failed' }
    $allowed = '^(\.cargo_vcs_info\.json|Cargo\.lock|Cargo\.toml(\.orig)?|README\.md|LICENSE-(APACHE|MIT)|src/[^/]+\.rs)$'
    $unexpected = @($files | Where-Object { $_ -notmatch $allowed -or $_ -eq 'src/tests.rs' -or $_ -like '*_tests.rs' })
    if ($unexpected.Count -ne 0) { throw "package contains non-consumer files: $($unexpected -join ', ')" }
    foreach ($required in @('README.md', 'LICENSE-APACHE', 'LICENSE-MIT', 'src/lib.rs')) {
        if ($required -notin $files) { throw "package omits $required" }
    }

    Invoke-Checked cargo @('package', '--locked', '--allow-dirty', '-p', 'rust-template')
    $archive = "target/package/rust-template-$version.crate"
    $size = (Get-Item -LiteralPath $archive).Length
    if ($size -gt 10MB) { throw "$archive is $size bytes, above the crates.io limit" }

    $Output = [IO.Path]::GetFullPath($Output)
    if (Test-Path -LiteralPath $Output) { Remove-Item -Recurse -Force -LiteralPath $Output }
    $extracted = Join-Path $Output 'crate'
    New-Item -ItemType Directory -Force -Path $extracted | Out-Null
    Invoke-Checked tar @('-xzf', $archive, '-C', $extracted)
    $packaged = Join-Path $extracted "rust-template-$version"
    New-Consumer (Join-Path $Output 'packaged') $packaged
    New-Consumer (Join-Path $Output 'repository') (Join-Path $root 'crates/rust-template')
    $fromPackage = Invoke-Consumer (Join-Path $Output 'packaged')
    $fromRepository = Invoke-Consumer (Join-Path $Output 'repository')
    if ($fromPackage -ne $fromRepository) { throw 'packaged crate output differs from repository output' }
    Write-Output "rust-template $version package verified: $size bytes"
}
finally {
    Pop-Location
}
