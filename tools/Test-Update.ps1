$ErrorActionPreference = 'Stop'
$scriptText = Get-Content -Raw "$PSScriptRoot/update.ps1"
[void][scriptblock]::Create($scriptText)
$verify = [scriptblock]::Create(($scriptText -split '\r?\n' | Where-Object { $_ -match 'throw .checksum' }))
$swap = [scriptblock]::Create(($scriptText -split '\r?\n' | Where-Object { $_ -match 'File\]::Replace' }))
$stage = Join-Path ([IO.Path]::GetTempPath()) ([guid]::NewGuid())
New-Item -Type Directory $stage | Out-Null
try {
    $file = $exe = Join-Path $stage 'current.exe'
    $name = 'Sentinel-Portable-x64.zip'
    [IO.File]::WriteAllText($file,'original')
    $size = 8
    $hash = (Get-FileHash -LiteralPath $file).Hash
    $manifest = "$hash  $name"
    & $verify
    [IO.File]::WriteAllText($file,'tampered')
    $hash = (Get-FileHash -LiteralPath $file).Hash
    $failed = $false
    try { & $verify } catch { $failed = $_.Exception.Message -eq 'checksum' }
    if (!$failed) { throw 'Tampering accepted' }
    [IO.File]::WriteAllText($file,'original')
    $failed = $false
    try { & $swap } catch { $failed = $true }
    if (!$failed -or [IO.File]::ReadAllText($exe) -ne 'original') {throw 'Missing staged file damaged current version'}
} finally { Remove-Item -Recurse -Force -LiteralPath $stage }
