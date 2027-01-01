param(
    [ValidateSet("patch", "minor", "major")]
    [string] $Bump = "patch"
)

$ErrorActionPreference = "Stop"
Set-Location -LiteralPath $PSScriptRoot

function Invoke-Git {
    param([Parameter(Mandatory)][string[]] $GitArgs)

    $previousErrorAction = $ErrorActionPreference
    $ErrorActionPreference = "Continue"
    try {
        $output = & git @GitArgs 2>&1
        $exitCode = $LASTEXITCODE
    }
    finally {
        $ErrorActionPreference = $previousErrorAction
    }
    if ($exitCode -ne 0) {
        throw "git $($GitArgs -join ' ') failed:`n$($output -join "`n")"
    }
    return ($output -join "`n")
}

$branch = (Invoke-Git -GitArgs @("branch", "--show-current")).Trim()
if ($branch -ne "main") {
    throw "Run releases from main. Current branch: $branch"
}

$workingTree = Invoke-Git -GitArgs @("status", "--porcelain")
if (-not [string]::IsNullOrWhiteSpace($workingTree)) {
    throw "Commit or stash your changes before releasing. The working tree must be clean."
}

$null = Invoke-Git -GitArgs @("remote", "get-url", "origin")
$cargoPath = Join-Path $PSScriptRoot "Cargo.toml"
$lockPath = Join-Path $PSScriptRoot "Cargo.lock"
$cargoText = [System.IO.File]::ReadAllText($cargoPath)
$versionMatch = [regex]::Match($cargoText, '(?m)^version = "(\d+)\.(\d+)\.(\d+)"\s*$')
if (-not $versionMatch.Success) {
    throw "Could not read the package version from Cargo.toml."
}

$major = [int] $versionMatch.Groups[1].Value
$minor = [int] $versionMatch.Groups[2].Value
$patch = [int] $versionMatch.Groups[3].Value
$currentVersion = "$major.$minor.$patch"
$currentTag = "v$currentVersion"

$remoteCurrentTag = Invoke-Git -GitArgs @("ls-remote", "--tags", "origin", "refs/tags/$currentTag")
$localCurrentTag = (Invoke-Git -GitArgs @("tag", "--list", $currentTag)).Trim()
if ($localCurrentTag -and -not $remoteCurrentTag.Trim()) {
    $tagCommit = (Invoke-Git -GitArgs @("rev-parse", "$currentTag^{commit}")).Trim()
    $headCommit = (Invoke-Git -GitArgs @("rev-parse", "HEAD")).Trim()
    if ($tagCommit -ne $headCommit) {
        throw "Local tag $currentTag is not on HEAD. Push or resolve that tag manually before releasing."
    }
    Write-Host "Resuming the pending $currentTag release push."
    Invoke-Git -GitArgs @("push", "origin", "main", $currentTag) | Write-Host
    exit 0
}

switch ($Bump) {
    "major" { $major++; $minor = 0; $patch = 0 }
    "minor" { $minor++; $patch = 0 }
    "patch" { $patch++ }
}

$newVersion = "$major.$minor.$patch"
$newTag = "v$newVersion"
$remoteNewTag = Invoke-Git -GitArgs @("ls-remote", "--tags", "origin", "refs/tags/$newTag")
$localNewTag = (Invoke-Git -GitArgs @("tag", "--list", $newTag)).Trim()
if ($remoteNewTag.Trim() -or $localNewTag) {
    throw "Tag $newTag already exists. Choose a different release version or resolve the existing tag."
}

Write-Host "Building SD Tool $newVersion..."
& cargo build --release --locked
if ($LASTEXITCODE -ne 0) {
    throw "Release build failed; no version commit or tag was created."
}

$newCargoText = [regex]::Replace(
    $cargoText,
    '(?m)^version = "\d+\.\d+\.\d+"\s*$',
    "version = `"$newVersion`"",
    1
)
$lockText = [System.IO.File]::ReadAllText($lockPath)
$lockPattern = '(?ms)^\[\[package\]\]\r?\nname = "sdtool"\r?\nversion = "[^\"]+"(?=\r?\n|\z)'
$lockMatch = [regex]::Match($lockText, $lockPattern)
if (-not $lockMatch.Success) {
    throw "Could not find the sdtool package entry in Cargo.lock."
}
$newLockBlock = [regex]::Replace($lockMatch.Value, '(?m)^version = "[^\"]+"$', "version = `"$newVersion`"")
$newLockText = $lockText.Substring(0, $lockMatch.Index) + $newLockBlock + $lockText.Substring($lockMatch.Index + $lockMatch.Length)

$utf8NoBom = [System.Text.UTF8Encoding]::new($false)
[System.IO.File]::WriteAllText($cargoPath, $newCargoText, $utf8NoBom)
[System.IO.File]::WriteAllText($lockPath, $newLockText, $utf8NoBom)

Invoke-Git -GitArgs @("add", "--", "Cargo.toml", "Cargo.lock") | Write-Host
Invoke-Git -GitArgs @("commit", "-m", "Release $newTag") | Write-Host
Invoke-Git -GitArgs @("tag", "-a", $newTag, "-m", "SD Tool $newTag") | Write-Host
Write-Host "Pushing main and $newTag. GitHub Actions will build and publish the release assets."
Invoke-Git -GitArgs @("push", "origin", "main", $newTag) | Write-Host
