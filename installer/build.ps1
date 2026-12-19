$ErrorActionPreference = "Stop"

$repoRoot = (Resolve-Path (Join-Path $PSScriptRoot "..")).Path
$manifestPath = Join-Path $repoRoot "Cargo.toml"
$licensePath = Join-Path $repoRoot "LICENSE"
$installerScript = Join-Path $PSScriptRoot "forkforge.nsi"
$outputDirectory = Join-Path $repoRoot "dist"

if (-not [Environment]::Is64BitOperatingSystem) {
    throw "The Forkforge installer currently supports 64-bit Windows only."
}

$cargo = Get-Command cargo -ErrorAction Stop
$makensis = Get-Command makensis -ErrorAction Stop

$metadataOutput = & $cargo.Source metadata --manifest-path $manifestPath --no-deps --format-version 1
if ($LASTEXITCODE -ne 0) {
    throw "cargo metadata failed with exit code $LASTEXITCODE."
}

$metadata = ($metadataOutput -join "`n") | ConvertFrom-Json
$package = $metadata.packages | Where-Object { $_.name -eq "forkforge" } | Select-Object -First 1
if (-not $package) {
    throw "Could not find the forkforge package in cargo metadata."
}

Push-Location $repoRoot
try {
    & $cargo.Source build --release --locked
    if ($LASTEXITCODE -ne 0) {
        throw "cargo build failed with exit code $LASTEXITCODE."
    }

    $application = Join-Path $repoRoot "target\release\forkforge.exe"
    if (-not (Test-Path $application)) {
        throw "The Windows executable was not produced: $application"
    }

    New-Item -ItemType Directory -Force -Path $outputDirectory | Out-Null
    $installer = Join-Path $outputDirectory "Forkforge-Setup-$($package.version).exe"

    & $makensis.Source `
        "/DAPP_VERSION=$($package.version)" `
        "/DAPP_EXE=$application" `
        "/DAPP_LICENSE=$licensePath" `
        "/DOUTPUT_FILE=$installer" `
        $installerScript
    if ($LASTEXITCODE -ne 0) {
        throw "makensis failed with exit code $LASTEXITCODE."
    }

    Write-Host "Created installer: $installer"
}
finally {
    Pop-Location
}
