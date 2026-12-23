$ErrorActionPreference = 'Stop'
$ProgressPreference = 'SilentlyContinue'
[Console]::OutputEncoding = [Text.UTF8Encoding]::new($false)
[Net.ServicePointManager]::SecurityProtocol = [Net.SecurityProtocolType]::Tls12
$api = 'https://api.github.com/repos/Knoski50/sentinel-desktop-companion/releases'
$auth = 'Bearer ' + [Console]::ReadLine()
$exe = $env:SENTINEL_PATH
$installed = $exe -eq "$env:LOCALAPPDATA\Programs\Sentinel\Sentinel.exe"
$name = if ($installed) {'Sentinel-Setup-x64.exe'} else {'Sentinel-Portable-x64.zip'}
function Fetch($uri,$limit,$progress) {
    $req = [Net.HttpWebRequest]::Create($uri)
    $req.UserAgent = 'Sentinel/0.3.0'
    $req.Timeout = 20000
    $req.ReadWriteTimeout = 20000
    if ($auth.Length -gt 7) { $req.Headers['Authorization'] = $auth }
    $req.Accept = if ($uri -eq "$api/latest") {'application/vnd.github+json'} else {'application/octet-stream'}
    $r = $req.GetResponse()
    try {
        if ($r.ResponseUri.Scheme -ne 'https' -or $r.ResponseUri.Host -notin @('api.github.com','release-assets.githubusercontent.com','objects.githubusercontent.com')) {throw 'redirect'}
        $stream = $r.GetResponseStream()
        $bytes = [IO.MemoryStream]::new()
        $buffer = [byte[]]::new(65536)
        $last = -1
        while (($n = $stream.Read($buffer,0,$buffer.Length)) -gt 0) {
            if ($bytes.Length + $n -gt $limit) {throw 'size'}
            $bytes.Write($buffer,0,$n)
            $pc = [int](100*$bytes.Length/$limit)
            if ($progress -and $pc -ne $last) { [Console]::WriteLine("Downloading $pc%"); $last=$pc }
        }
        return ,$bytes.ToArray()
    } finally { $r.Dispose() }
}
function Asset($name) {
    $a = @($release.assets | Where-Object { $_.name -ceq $name })
    if ($a.Count -ne 1 -or $a[0].url -cnotmatch ('^'+[Regex]::Escape($api)+'/assets/[0-9]+$')) {throw 'missing'}
    return $a[0]
}
$release = [Text.Encoding]::UTF8.GetString((Fetch "$api/latest" 2097152 $false)) | ConvertFrom-Json
if ($release.draft -or $release.prerelease -or $release.tag_name -cnotmatch '^v(0|[1-9]\d*)\.(0|[1-9]\d*)\.(0|[1-9]\d*)$') {throw 'invalid'}
$a = Asset $name
$hashes = Asset 'SHA256SUMS.txt'
$size = [int]$a.size
if ($size -lt 1 -or $size -gt 33554432) {throw 'size'}
if (!$env:SENTINEL_TAG) {
    $meta = @{tag=$release.tag_name;size=$size;date=([string]$release.published_at).Substring(0,10);notes=[string]$release.body}
    [Console]::WriteLine('META '+($meta | ConvertTo-Json -Compress))
    exit 0
}
if ($env:SENTINEL_TAG -cne $release.tag_name) {throw 'changed'}
$manifest = [Text.Encoding]::ASCII.GetString((Fetch $hashes.url 8192 $false))
$parent = Get-Process -Id $env:SENTINEL_PID
$stage = Join-Path (Split-Path -LiteralPath $exe) ('Sentinel-'+[guid]::NewGuid())
New-Item -ItemType Directory -Path $stage | Out-Null
try {
    $file = Join-Path $stage $name
    [IO.File]::WriteAllBytes($file,(Fetch $a.url $size $true))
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
