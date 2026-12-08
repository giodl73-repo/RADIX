# EXP021 diagnostic: original counters/selection, enriched owned process metadata.
param(
    [Parameter(Mandatory = $true)][int]$RootProcessId,
    [Parameter(Mandatory = $true)][string]$StopFile
)
$ErrorActionPreference = 'Stop'
$rootProcess = Get-Process -Id $RootProcessId
$rootStarted = $rootProcess.StartTime.ToUniversalTime()
$clock = [Diagnostics.Stopwatch]::StartNew()
$tracked = @{}
$lastDiscovery = -1000
$discoverySeq = 0
$discoveryRecords = @()
$discoveryStart = 0
$discoveryEnd = 0
while ($clock.ElapsedMilliseconds -lt 180000 -and !(Test-Path -LiteralPath $StopFile)) {
    $rootProcess.Refresh()
    if ($rootProcess.HasExited) { break }
    if ($clock.ElapsedMilliseconds - $lastDiscovery -ge 500) {
        $discoveryStart = $clock.ElapsedMilliseconds
        $records = @(Get-CimInstance Win32_Process | Select-Object ProcessId, ParentProcessId, CreationDate, Name, CommandLine)
        $discoveryEnd = $clock.ElapsedMilliseconds
        $owned = [Collections.Generic.HashSet[int]]::new()
        [void]$owned.Add($RootProcessId)
        do {
            $added = $false
            foreach ($record in $records) {
                if ($owned.Contains([int]$record.ParentProcessId) -and $record.CreationDate.ToUniversalTime() -ge $rootStarted) {
                    if ($owned.Add([int]$record.ProcessId)) { $added = $true }
                }
            }
        } while ($added)
        $discoverySeq++
        $discoveryRecords = @()
        foreach ($record in $records) {
            if ($owned.Contains([int]$record.ProcessId)) {
                # Only selected descendants are serialized. Do not retain full command lines.
                $chromeType = $null; $utilityType = $null
                if ($record.CommandLine -match '(?:^|\s)--type=([A-Za-z0-9_.-]+)(?:\s|$)') { $chromeType = $Matches[1] }
                if ($record.CommandLine -match '(?:^|\s)--utility-sub-type=([A-Za-z0-9_.-]+)(?:\s|$)') { $utilityType = $Matches[1] }
                $discoveryRecords += @{
                    id = [int]$record.ProcessId; parent_id = [int]$record.ParentProcessId
                    birth_utc_ms = ([DateTimeOffset]$record.CreationDate.ToUniversalTime()).ToUnixTimeMilliseconds()
                    name = $record.Name; chrome_type = $chromeType; utility_type = $utilityType
                    command_line_available = ($null -ne $record.CommandLine)
                }
            }
        }
        $tracked = @{}
        foreach ($processId in $owned) {
            try { $tracked[$processId] = Get-Process -Id $processId -ErrorAction Stop } catch { }
        }
        $lastDiscovery = $clock.ElapsedMilliseconds
    }
    $processes = @()
    foreach ($process in $tracked.Values) {
        try {
            $process.Refresh()
            if (!$process.HasExited -and $process.StartTime.ToUniversalTime() -ge $rootStarted) {
                $processes += @{ name = $process.ProcessName; birth_utc_ms = ([DateTimeOffset]$process.StartTime.ToUniversalTime()).ToUnixTimeMilliseconds(); counter_elapsed_ms = $clock.ElapsedMilliseconds; id = $process.Id; private_bytes = $process.PrivateMemorySize64; working_set_bytes = $process.WorkingSet64; lifetime_peak_working_set_bytes = $process.PeakWorkingSet64 }
            }
        } catch { }
    }
    if ($processes.Count -eq 0) { throw 'No owned browser processes observed.' }
    @{ elapsed_ms = $clock.ElapsedMilliseconds; processes = $processes; discovery_seq = $discoverySeq; discovery_start_ms = $discoveryStart; discovery_end_ms = $discoveryEnd; discovery_records = $discoveryRecords; root_birth_utc_ms = ([DateTimeOffset]$rootStarted).ToUnixTimeMilliseconds() } | ConvertTo-Json -Depth 4 -Compress
    Start-Sleep -Milliseconds 100
}
if ($clock.ElapsedMilliseconds -ge 180000) { throw 'Memory sampler exceeded its 180-second limit.' }
