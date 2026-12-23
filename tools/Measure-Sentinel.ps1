# Run inside Windows PowerShell 5.1 or PowerShell 7 on the test machine.
[CmdletBinding()]
param(
    [ValidateSet('Desktop','Dialogue','Borderless','Static','Hidden','Full','Balanced','Eco','Silent','Settings')]
    [string]$Scenario = 'Desktop',
    [ValidateRange(1,86400)][int]$DurationSeconds = 120,
    [ValidateRange(1,3600)][int]$IntervalSeconds = 1,
    [string]$OutputPath = ".\Sentinel-$Scenario-$(Get-Date -Format yyyyMMdd-HHmmss).csv"
)
$ErrorActionPreference = 'Stop'
$matchesFound = @(Get-Process -Name Sentinel -ErrorAction SilentlyContinue)
if ($matchesFound.Count -ne 1) { throw 'Start exactly one Sentinel.exe before measuring.' }
$process = $matchesFound[0]
$cores = [int](Get-CimInstance -ClassName Win32_ComputerSystem).NumberOfLogicalProcessors
if ($cores -lt 1) { throw 'Logical CPU count unavailable.' }
Write-Host "Measuring PID $($process.Id) on $cores logical processors. Set $Scenario manually. Starting in five seconds."
Start-Sleep -Seconds 5
try {
    $process.Refresh()
    $initial = $previous = $process.TotalProcessorTime.TotalSeconds
    $timer = [Diagnostics.Stopwatch]::StartNew()
    $last = 0.0
    $sum = $peak = 0.0
    $count = 0
    $rows = while ($last -lt $DurationSeconds) {
        $until = [Math]::Min([double]$DurationSeconds, ($last + $IntervalSeconds))
        $delay = [Math]::Ceiling(1000 * ($until - $timer.Elapsed.TotalSeconds))
        if ($delay -gt 0) { Start-Sleep -Milliseconds ([int]$delay) }
        $process.Refresh()
        if ($process.HasExited) { throw 'Sentinel exited during measurement.' }
        $cpu = $process.TotalProcessorTime.TotalSeconds
        $elapsed = $timer.Elapsed.TotalSeconds
        $memory = $process.WorkingSet64 / 1MB
        $peak = [Math]::Max($peak, $memory)
        $sum += $memory
        $count++
        [pscustomobject]@{
            UTC = [DateTime]::UtcNow.ToString('o')
            Scenario = $Scenario
            ProcessId = $process.Id
            LogicalProcessors = $cores
            ElapsedSeconds = [Math]::Round($elapsed,3)
            CpuPercent = [Math]::Round(100 * ($cpu - $previous) / (($elapsed - $last) * $cores),5)
            WorkingSetMiB = [Math]::Round($memory,3)
        }
        $previous = $cpu
        $last = $elapsed
    }
} finally {
    $process.Dispose()
}
$rows | Export-Csv -LiteralPath $OutputPath -NoTypeInformation -Encoding UTF8 -NoClobber
[pscustomobject]@{
    Scenario = $Scenario
    Seconds = [Math]::Round($last,3)
    CpuPercent = [Math]::Round(100 * ($previous - $initial) / ($last * $cores),5)
    MeanWorkingSetMiB = [Math]::Round($sum / $count,3)
    PeakWorkingSetMiB = [Math]::Round($peak,3)
    CSV = $OutputPath
}
