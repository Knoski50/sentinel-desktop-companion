# Disposable Windows runner only
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') {throw 'CI only'}
$dir = "$env:LOCALAPPDATA\Programs\Sentinel"
$prefs = "$env:LOCALAPPDATA\Sentinel"
New-Item -ItemType Directory $prefs -Force | Out-Null
Set-Content "$prefs\emblem.json" '{"profile":2,"width":167}' -Encoding ASCII
$before = (Get-FileHash "$prefs\emblem.json").Hash
$files = @('companion.json','history.json','skins\example\skin.json')
New-Item -ItemType Directory "$prefs\skins\example" -Force | Out-Null
foreach ($name in $files) { Set-Content "$prefs\$name" 'preserve' -Encoding ASCII }
foreach ($i in 1,2) {
    $p = Start-Process dist\Sentinel-Setup-x64.exe -ArgumentList /S -PassThru
    if (!$p.WaitForExit(60000) -or $p.ExitCode -ne 0) {throw 'Install failed'}
    if ((Get-FileHash "$dir\Sentinel.exe").Hash -ne (Get-FileHash dist\Sentinel.exe).Hash) {throw 'Wrong executable'}
    foreach ($name in $files) { if ((Get-Content "$prefs\$name") -ne "preserve") { throw "Lost $name" } }
    if ($before -ne (Get-FileHash "$prefs\emblem.json").Hash) {throw 'Settings overwritten'}
}

# Check each DIB in the icon resource group, independent of resource order.
$ico = [IO.File]::ReadAllBytes("$PSScriptRoot/../assets/Sentinel.ico")
$latin = [Text.Encoding]::Latin1
foreach ($exe in @("$dir/Sentinel.exe","$dir/Uninstall.exe","dist/Sentinel-Setup-x64.exe")) {
    $binary = $latin.GetString([IO.File]::ReadAllBytes((Resolve-Path $exe).Path))
    $offset = 6
    foreach ($size in 16,24,32,48,64,128,256) {
        if ($ico[$offset] -ne ($size % 256)) { throw "Unexpected icon size $size" }
        $length = [BitConverter]::ToInt32($ico, $offset + 8)
        $start = [BitConverter]::ToInt32($ico, $offset + 12)
        $dib = $latin.GetString($ico, $start, $length)
        if (!$binary.Contains($dib, [StringComparison]::Ordinal)) {throw "Missing Sentinel icon $size in $exe"}
        $offset += 16
    }
}
