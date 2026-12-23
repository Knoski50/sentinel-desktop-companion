$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
$exe = $env:SENTINEL_PATH
$name = $env:SENTINEL_NAME
$installed = $name -eq 'Sentinel-Setup-x64.exe'
$size = [int]$env:SENTINEL_SIZE
$manifest = $env:SENTINEL_SUMS
$stage = $env:SENTINEL_STAGE
$parent = Get-Process -Id $env:SENTINEL_PID
try {
    $file = Join-Path $stage $name
    $hash = (Get-FileHash -LiteralPath $file -Algorithm SHA256).Hash
    if ((Get-Item -LiteralPath $file).Length -ne $size -or ($manifest -split '\r?\n') -notcontains "$hash  $name") {throw 'checksum'}
    if (!$installed) {
        Add-Type -AssemblyName System.IO.Compression.FileSystem
        $zip = [IO.Compression.ZipFile]::OpenRead($file)
        try {
            $entry = $zip.GetEntry('Sentinel.exe')
            if (!$entry -or $entry.Length -gt 33554432 -or $entry.Length -lt 1024) {throw 'archive'}
            [IO.Compression.ZipFileExtensions]::ExtractToFile($entry,"$stage\Sentinel.exe")
        } finally { $zip.Dispose() }
    }
    [IO.File]::Copy($exe,"$exe.previous",$true)
    [Console]::WriteLine('READY')
    if ([Console]::ReadLine() -ne 'GO' -or !$parent.WaitForExit(15000)) {throw 'cancel'}
    $config = "$env:LOCALAPPDATA\Sentinel\emblem.json"
    if (Test-Path -LiteralPath $config) { [IO.File]::Copy($config,"$config.previous",$true) }
    if ($installed) {
        if ((Get-FileHash -LiteralPath $file).Hash -ne $hash) {throw 'changed'}
        $setup = Start-Process -FilePath $file -Wait -PassThru
        if ($setup.ExitCode -ne 0) {throw 'installer'}
    } else {
        [IO.File]::Replace("$stage\Sentinel.exe",$exe,"$stage\old.exe")
        try { Start-Process -FilePath $exe } catch { [IO.File]::Copy("$exe.previous",$exe,$true); throw }
    }
} finally { Remove-Item -LiteralPath $stage -Recurse -Force }
