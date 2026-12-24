# Disposable Windows runner only
$ErrorActionPreference = 'Stop'
if ($env:GITHUB_ACTIONS -ne 'true') {throw 'CI only'}
$dir = "$env:LOCALAPPDATA\Programs\Sentinel"
$prefs = "$env:LOCALAPPDATA\Sentinel"
$prior = Join-Path $env:RUNNER_TEMP 'Sentinel-033.exe'
Invoke-WebRequest 'https://github.com/Knoski50/sentinel-desktop-companion/releases/download/v0.3.3/Sentinel-Setup-x64.exe' -OutFile $prior -MaximumRetryCount 2
if ((Get-FileHash $prior).Hash -ne '121c15ea3810d2dfb8692e35a6c76dc5915b63c750032c61b100541c83692ab7') { throw 'Unexpected baseline installer' }
$old = Start-Process $prior -ArgumentList /S -PassThru
if (!$old.WaitForExit(60000) -or $old.ExitCode -ne 0 -or !(Test-Path "$dir\Sentinel.exe")) {throw '0.3.3 baseline install failed'}
New-Item -ItemType Directory $prefs -Force | Out-Null
Set-Content "$prefs\emblem.json" '{"profile":2,"width":167}' -Encoding ASCII
$before = (Get-FileHash "$prefs\emblem.json").Hash
$files = @('companion.json','history.json','skins\example\skin.json')
New-Item -ItemType Directory "$prefs\skins\example" -Force | Out-Null
Set-Content "$prefs\companion.json" '{"toggle":1,"rules":[{"id":14,"name":"AC","trigger":"plug"}],"reminders":[{"name":"Review"}],"packs":[{"name":"Flight"}]}' -Encoding ASCII
Set-Content "$prefs\history.json" '[[1,"Event","plug"]]' -Encoding ASCII
Copy-Item examples\Midnight\skin.json "$prefs\skins\example\skin.json"
$hashes = @{}
foreach ($name in $files) { $hashes[$name] = (Get-FileHash "$prefs\$name").Hash }
foreach ($i in 1,2) {
    $p = Start-Process dist\Sentinel-Setup-x64.exe -ArgumentList /S -PassThru
    if (!$p.WaitForExit(60000) -or $p.ExitCode -ne 0) {throw 'Install failed'}
    if ((Get-FileHash "$dir\Sentinel.exe").Hash -ne (Get-FileHash dist\Sentinel.exe).Hash) {throw 'Wrong executable'}
    foreach ($name in $files) { if ((Get-FileHash "$prefs\$name").Hash -ne $hashes[$name]) { throw "Lost $name" } }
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
