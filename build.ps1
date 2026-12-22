$ErrorActionPreference = 'Stop'
Set-Location $PSScriptRoot
cargo test --release --locked
if ($LASTEXITCODE) { throw 'Tests failed' }
cargo build --release --locked --target x86_64-pc-windows-msvc
if ($LASTEXITCODE) { throw 'Build failed' }
New-Item -ItemType Directory -Force dist | Out-Null
Copy-Item target/x86_64-pc-windows-msvc/release/sentinel.exe dist/Sentinel.exe
$sha = (Get-FileHash dist/Sentinel.exe -Algorithm SHA256).Hash.ToLower()
"$sha  dist/Sentinel.exe" | Set-Content -Encoding ASCII dist/SHA256SUMS.txt
