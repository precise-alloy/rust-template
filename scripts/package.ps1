param(
    [string] $Package = 'rust-template-cli',
    [string[]] $Features = @(),
    [string] $Output = 'target/artifacts'
)

$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))

function Invoke-Checked {
    param([string] $Program, [string[]] $Arguments)
    & $Program @Arguments
    if ($LASTEXITCODE -ne 0) { throw "$Program failed with exit code $LASTEXITCODE" }
}

function Get-Digest {
    param([string] $Path)
    (Get-FileHash -LiteralPath $Path -Algorithm SHA256).Hash.ToLowerInvariant()
}

function Get-Artifact {
    param([string] $Path, [string] $Directory)
    [ordered]@{
        path = [IO.Path]::GetRelativePath($Directory, $Path).Replace('\', '/')
        bytes = (Get-Item -LiteralPath $Path).Length
        sha256 = Get-Digest $Path
    }
}

Push-Location $root
try {
    $compiler = (Invoke-Checked rustc @('-Vv')) -join "`n"
    $hostTarget = ($compiler -split "`n" | Where-Object { $_ -like 'host: *' }).Substring(6)
    if ($IsWindows -and $hostTarget -notlike '*-msvc') { throw 'Windows packaging requires an MSVC Rust toolchain with PDB support' }
    if (-not ($IsLinux -or $IsMacOS -or $IsWindows)) { throw 'Packaging supports native Linux, macOS, and Windows builds' }
    $sysroot = (Invoke-Checked rustc @('--print', 'sysroot')).Trim()
    $extension = if ($IsWindows) { '.exe' } else { '' }
    $llvm = Join-Path $sysroot "lib/rustlib/$hostTarget/bin"
    $objcopy = Join-Path $llvm "llvm-objcopy$extension"
    if (-not (Test-Path -LiteralPath $objcopy)) { throw 'Install rustup component add llvm-tools-preview for the active toolchain before packaging' }
    $meta = (Invoke-Checked cargo @('metadata', '--format-version', '1', '--no-deps', '--locked')) -join "`n" | ConvertFrom-Json -AsHashtable
    $pkgMeta = @($meta.packages | Where-Object { $_.name -eq $Package })
    if ($pkgMeta.Count -ne 1) { throw "Unknown workspace package: $Package" }
    $binTargets = @($pkgMeta[0].targets | Where-Object { $_.kind -contains 'bin' })
    if ($binTargets.Count -ne 1) { throw "Expected 1 bin target in $Package" }
    $binaryName = [string]$binTargets[0].name
    $arguments = @('build', '--locked', '--profile', 'production', '--package', $Package, '--bin', $binaryName, '--message-format=json-render-diagnostics')
    if ($Features.Count) { $arguments += @('--features', ($Features -join ',')) }
    $messages = @(Invoke-Checked cargo $arguments | ForEach-Object { $_ | ConvertFrom-Json -AsHashtable })
    $artifact = @($messages | Where-Object { $_.reason -eq 'compiler-artifact' -and $_.target.name -eq $binaryName -and $_.executable })
    if ($artifact.Count -ne 1) { throw 'Expected exactly one executable artifact from Cargo' }
    $original = $artifact[0].executable
    $buildId = Get-Digest $original
    $directory = [IO.Path]::GetFullPath((Join-Path $Output "$hostTarget/$Package/$buildId"))
    $delivery = Join-Path $directory 'delivery'
    $diagnostics = Join-Path $directory 'diagnostics'
    [IO.Directory]::CreateDirectory($delivery) | Out-Null
    [IO.Directory]::CreateDirectory($diagnostics) | Out-Null
    $delivered = Join-Path $delivery ([IO.Path]::GetFileName($original))
    $retained = Join-Path $diagnostics ([IO.Path]::GetFileName($original))
    [IO.File]::Copy($original, $retained, $true)
    [IO.File]::Copy($original, $delivered, $true)
    $noticeText = [IO.File]::ReadAllText((Join-Path $root 'THIRD_PARTY_NOTICES.md'))
    $notices = Join-Path $delivery 'THIRD_PARTY_NOTICES.txt'
    [IO.File]::WriteAllText($notices, $noticeText, [Text.UTF8Encoding]::new($false))
    if (-not $IsWindows) {
        [IO.File]::SetUnixFileMode($retained, [IO.File]::GetUnixFileMode($original))
        [IO.File]::SetUnixFileMode($delivered, [IO.File]::GetUnixFileMode($original))
    }
    $checks = [ordered]@{ retainedBinaryMatchesBuild = ((Get-Digest $retained) -eq $buildId) }
    if (-not $checks.retainedBinaryMatchesBuild -or (Get-Digest $delivered) -ne $buildId) { throw 'Artifact copies do not match the original build' }
    if ($IsLinux) {
        $debug = Join-Path $diagnostics "$binaryName.debug"
        Invoke-Checked $objcopy @('--only-keep-debug', $original, $debug)
        Invoke-Checked $objcopy @('--strip-all', $delivered)
        Invoke-Checked $objcopy @("--add-gnu-debuglink=$debug", $delivered)
        $before = [IO.Path]::GetTempFileName()
        $after = [IO.Path]::GetTempFileName()
        try {
            Invoke-Checked $objcopy @('-O', 'binary', $original, $before)
            Invoke-Checked $objcopy @('-O', 'binary', $delivered, $after)
            $checks.loadableImageSha256 = Get-Digest $before
            $checks.loadableImageUnchanged = ((Get-Digest $after) -eq $checks.loadableImageSha256)
            if (-not $checks.loadableImageUnchanged) { throw 'Stripping changed the Linux loadable image' }
        }
        finally {
            [IO.File]::Delete($before)
            [IO.File]::Delete($after)
        }
    } elseif ($IsMacOS) {
        $debug = Join-Path $diagnostics "$binaryName.dSYM"
        Invoke-Checked xcrun @('dsymutil', $original, '-o', $debug)
        Invoke-Checked $objcopy @('--strip-all', $delivered)
        Invoke-Checked codesign @('--force', '--sign', '-', $delivered)
        $originalIds = [regex]::Matches(((Invoke-Checked xcrun @('dwarfdump', '--uuid', $original)) -join "`n"), 'UUID: ([A-Fa-f0-9-]+)') | ForEach-Object { $_.Groups[1].Value }
        $debugIds = [regex]::Matches(((Invoke-Checked xcrun @('dwarfdump', '--uuid', $debug)) -join "`n"), 'UUID: ([A-Fa-f0-9-]+)') | ForEach-Object { $_.Groups[1].Value }
        $deliveryIds = [regex]::Matches(((Invoke-Checked xcrun @('dwarfdump', '--uuid', $delivered)) -join "`n"), 'UUID: ([A-Fa-f0-9-]+)') | ForEach-Object { $_.Groups[1].Value }
        if (-not $originalIds -or ($originalIds -join ',') -ne ($debugIds -join ',') -or ($originalIds -join ',') -ne ($deliveryIds -join ',')) { throw 'Mach-O/dSYM UUID mismatch' }
        $checks.matchingMachOUuids = @($originalIds)
    } else {
        $pdbs = @($artifact[0].filenames | Where-Object { $_ -like '*.pdb' })
        if ($pdbs.Count -ne 1) { throw 'Expected the matching MSVC PDB in Cargo artifact metadata' }
        [IO.File]::Copy($pdbs[0], (Join-Path $diagnostics ([IO.Path]::GetFileName($pdbs[0]))), $true)
        Invoke-Checked $objcopy @('--strip-all', $delivered)
        $checks.pdbFromSameCargoArtifact = $true
    }
    $smokeArgs = @('--mode', 'detailed', '--limit', '4', '--prefix', 'pkg', 'alpha', 'beta')
    $beforeOut = (Invoke-Checked $retained $smokeArgs) -join "`n"
    $afterOut = (Invoke-Checked $delivered $smokeArgs) -join "`n"
    if ($beforeOut -ne $afterOut) { throw 'Stripping changed CLI output' }
    $diagnosticFiles = @(Get-ChildItem -LiteralPath $diagnostics -Recurse -File | Sort-Object FullName | ForEach-Object { Get-Artifact $_.FullName $directory })
    $manifest = [ordered]@{
        schema = 1
        buildId = $buildId
        sourceRevision = (& git rev-parse HEAD)
        sourceWorktreeChanges = @(& git status --porcelain)
        rustc = @($compiler -split "`n")
        hostTarget = $hostTarget
        profile = 'production'
        package = $Package
        binary = $binaryName
        features = $Features
        delivery = [ordered]@{
            executable = Get-Artifact $delivered $directory
            thirdPartyNotices = Get-Artifact $notices $directory
        }
        diagnostics = $diagnosticFiles
        verification = $checks
    }
    $manifestPath = Join-Path $directory 'manifest.json'
    [IO.File]::WriteAllText($manifestPath, (($manifest | ConvertTo-Json -Depth 6) + "`n"), [Text.UTF8Encoding]::new($false))
    Write-Output "Packaged $Package ($hostTarget) -> $directory"
}
finally {
    Pop-Location
}
