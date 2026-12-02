Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

$root = $PSScriptRoot

$manifest = Join-Path $root 'native/Cargo.toml'
$match = Select-String -Path $manifest -Pattern '^version\s*=\s*"([^"]+)"' | Select-Object -First 1
if (-not $match) { throw "No version found in $manifest" }
$version = $match.Matches[0].Groups[1].Value

$oldFlags = $env:RUSTFLAGS
try {
    $env:RUSTFLAGS = '-C target-feature=+crt-static'
    cargo build --release --manifest-path (Join-Path $root 'native/Cargo.toml') --target-dir (Join-Path $root 'native/target/release-zip')
    if ($LASTEXITCODE -ne 0) { throw "cargo build failed ($LASTEXITCODE)" }
}
finally {
    if ($null -eq $oldFlags) { Remove-Item Env:\RUSTFLAGS -ErrorAction SilentlyContinue } else { $env:RUSTFLAGS = $oldFlags }
}

$dist = Join-Path $root 'dist'
$stage = Join-Path $dist 'outpost-tools'
if (Test-Path $stage) { Remove-Item $stage -Recurse -Force }
New-Item -ItemType Directory -Force $stage | Out-Null

Copy-Item (Join-Path $root 'native/target/release-zip/release/outpost-tools.exe') $stage
$readme = [IO.File]::ReadAllText((Join-Path $root 'docs/release/README.txt')).Replace('{version}', $version)
[IO.File]::WriteAllText((Join-Path $stage 'README.txt'), $readme)
Copy-Item (Join-Path $root 'LICENSE') (Join-Path $stage 'LICENSE.txt')

$zip = Join-Path $dist "outpost-tools-$version-windows-x64.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $stage -DestinationPath $zip

$item = Get-Item $zip
$hash = (Get-FileHash $zip -Algorithm SHA256).Hash
Write-Host "Zip:    $($item.FullName)"
Write-Host ("Size:   {0:N1} MB" -f ($item.Length / 1MB))
Write-Host "SHA-256: $hash"
