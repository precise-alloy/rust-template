param(
    [Parameter(Mandatory = $true)][string] $Name,
    [string] $Org = 'tuyen-foundation',
    [switch] $DryRun
)

$ErrorActionPreference = 'Stop'
$root = [IO.Path]::GetFullPath((Join-Path $PSScriptRoot '..'))

if ($Name -notmatch '^[a-z][a-z0-9-]*$') {
    throw "Project name '$Name' must be kebab-case (^[a-z][a-z0-9-]*$)"
}
if ($Org -notmatch '^[a-zA-Z0-9][a-zA-Z0-9._-]*$') {
    throw "Organization '$Org' must match ^[a-zA-Z0-9][a-zA-Z0-9._-]*$"
}

$newKebab = $Name
$newSnake = $Name.Replace('-', '_')
$skipDirs = @('.git', '.istari', 'target', '.rumdl_cache', '__pycache__')
$utf8Strict = [Text.UTF8Encoding]::new($false, $true)
$utf8NoBom = [Text.UTF8Encoding]::new($false)

$cargoToml = [IO.File]::ReadAllText((Join-Path $root 'Cargo.toml'), $utf8Strict)
$repoMatch = [regex]::Match($cargoToml, '(?m)^repository\s*=\s*"https://github\.com/([^/\s"]+)/([^/\s"]+)"')
if (-not $repoMatch.Success) {
    throw 'Could not parse repository = "https://github.com/<org>/<name>" from root Cargo.toml'
}
$oldOrg = $repoMatch.Groups[1].Value
$oldKebab = $repoMatch.Groups[2].Value
$oldSnake = $oldKebab.Replace('-', '_')

Push-Location $root
try {
    $changedFiles = [Collections.Generic.List[string]]::new()
    $allFiles = Get-ChildItem -LiteralPath $root -Recurse -File -Force | Where-Object {
        $rel = [IO.Path]::GetRelativePath($root, $_.FullName).Replace('\', '/')
        $parts = $rel -split '/'
        ($parts | Where-Object { $_ -in $skipDirs }).Count -eq 0 -and $rel -ne 'Cargo.lock'
    }

    foreach ($file in $allFiles) {
        try {
            $bytes = [IO.File]::ReadAllBytes($file.FullName)
            $text = $utf8Strict.GetString($bytes)
        }
        catch [Text.DecoderFallbackException] {
            continue
        }
        $updated = $text.Replace("$oldOrg/$oldKebab", "$Org/$newKebab").Replace($oldKebab, $newKebab).Replace($oldSnake, $newSnake)
        if ($updated -cne $text) {
            $rel = [IO.Path]::GetRelativePath($root, $file.FullName).Replace('\', '/')
            $changedFiles.Add($rel)
            if (-not $DryRun) {
                [IO.File]::WriteAllText($file.FullName, $updated, $utf8NoBom)
            }
        }
    }

    $dirMoves = [Collections.Generic.List[string]]::new()
    foreach ($suffix in @('', '-cli')) {
        $src = Join-Path $root "crates/$oldKebab$suffix"
        $dst = Join-Path $root "crates/$newKebab$suffix"
        if ((Test-Path -LiteralPath $src) -and ($src -ne $dst)) {
            $dirMoves.Add("crates/$oldKebab$suffix -> crates/$newKebab$suffix")
            if (-not $DryRun) {
                Move-Item -LiteralPath $src -Destination $dst
            }
        }
    }

    $mode = if ($DryRun) { 'DRY RUN' } else { 'APPLIED' }
    Write-Output "[$mode] Project rename: $oldKebab ($oldSnake) -> $newKebab ($newSnake), org: $Org"
    foreach ($move in $dirMoves) {
        Write-Output "  move $move"
    }
    Write-Output "  updated $($changedFiles.Count) file(s)"

    if (-not $DryRun) {
        & cargo generate-lockfile --offline
        if ($LASTEXITCODE -ne 0) { throw 'cargo generate-lockfile --offline failed' }
        if (Get-Command rumdl -ErrorAction SilentlyContinue) {
            & rumdl fmt . .github .ai
            if ($LASTEXITCODE -ne 0) { throw 'rumdl fmt failed' }
        }
    }
}
finally {
    Pop-Location
}
