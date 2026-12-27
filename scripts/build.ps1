# Builds the plugin into dist\hackbricks\ (the package folder) and dist\hackbricks.zip
# (the file you install and release). The id comes from plugin.json.
$ErrorActionPreference = "Stop"
Set-Location (Join-Path $PSScriptRoot "..")

$id = (Get-Content plugin.json -Raw | ConvertFrom-Json).id
if (-not $id) {
    Write-Error 'plugin.json has no "id"'
    exit 1
}

cargo build --release --target wasm32-unknown-unknown
Remove-Item "dist\$id" -Recurse -Force -ErrorAction SilentlyContinue
Remove-Item "dist\$id.zip" -Force -ErrorAction SilentlyContinue
New-Item -ItemType Directory -Path "dist\$id" | Out-Null

wasm-tools component new target\wasm32-unknown-unknown\release\plugin.wasm -o "dist\$id\$id.wasm"
Copy-Item plugin.json "dist\$id\"
Copy-Item tests "dist\$id\" -Recurse
if (Test-Path assets) { Copy-Item assets "dist\$id\" -Recurse }

# The zip holds the package without its tests.
$zipItems = @("dist\$id\plugin.json", "dist\$id\$id.wasm")
if (Test-Path "dist\$id\assets") { $zipItems += "dist\$id\assets" }
Compress-Archive -Path $zipItems -DestinationPath "dist\$id.zip" -Force
Write-Host "Built dist\$id\ and dist\$id.zip"
