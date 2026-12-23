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
