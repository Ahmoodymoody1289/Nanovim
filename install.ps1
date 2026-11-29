$ErrorActionPreference = "Stop"

Write-Host "Installing NanoVim..."

# Always build from the directory containing this script.
Set-Location -LiteralPath $PSScriptRoot

if (-not (Get-Command cargo -ErrorAction SilentlyContinue)) {
    throw "Rust and Cargo are required. Install them from https://rustup.rs/ and reopen PowerShell."
}

Write-Host "Building NanoVim in release mode..."
cargo build --release
if ($LASTEXITCODE -ne 0) {
    throw "Cargo build failed."
}

$binary = Join-Path $PSScriptRoot "target\release\nanovim.exe"
if (-not (Test-Path -LiteralPath $binary)) {
    throw "Expected executable was not found at '$binary'. Check the binary name in Cargo.toml."
}

$installDir = Join-Path $env:LOCALAPPDATA "Programs\NanoVim"
New-Item -ItemType Directory -Force -Path $installDir | Out-Null
Copy-Item -LiteralPath $binary -Destination (Join-Path $installDir "navi.exe") -Force

# Add the install directory to the user's PATH if it is not already there.
$userPath = [Environment]::GetEnvironmentVariable("Path", "User")
$pathEntries = @($userPath -split ";" | Where-Object { $_ })
if ($pathEntries -notcontains $installDir) {
    $newPath = (@($pathEntries) + $installDir) -join ";"
    [Environment]::SetEnvironmentVariable("Path", $newPath, "User")
}

# Make it available in this PowerShell session too.
if (($env:Path -split ";") -notcontains $installDir) {
    $env:Path = "$installDir;$env:Path"
}

Write-Host ""
Write-Host "NanoVim installed to: $installDir\navi.exe"
Write-Host "Run it with: navi"
Write-Host "If another terminal was already open, reopen it to refresh PATH."
