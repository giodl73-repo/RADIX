param(
  [string]$SourceRepo = 'C:\src\rmm',
  [string]$SourceCommit = '9f99dc99a1d00cb7eee1b07090154f822b6146ce'
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$prefix = 'research/fluid-regime-comparison/'
$output = Join-Path $repoRoot 'provenance/fluid-method-file-manifest.csv'

function Get-BlobSha256([string]$ObjectId) {
  $start = [Diagnostics.ProcessStartInfo]::new()
  $start.FileName = 'git'
  foreach ($argument in @('-C', $SourceRepo, 'cat-file', 'blob', $ObjectId)) {
    $start.ArgumentList.Add($argument)
  }
  $start.UseShellExecute = $false
  $start.RedirectStandardOutput = $true
  $start.RedirectStandardError = $true
  $process = [Diagnostics.Process]::Start($start)
  $sha = [Security.Cryptography.SHA256]::Create()
  try {
    $hash = $sha.ComputeHash($process.StandardOutput.BaseStream)
    $errorText = $process.StandardError.ReadToEnd()
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) { throw "git cat-file failed: $errorText" }
    [Convert]::ToHexString($hash).ToLowerInvariant()
  }
  finally {
    $sha.Dispose()
    $process.Dispose()
  }
}

if ((git -C $SourceRepo cat-file -t $SourceCommit) -ne 'commit') {
  throw "source commit unavailable: $SourceCommit"
}

$rows = foreach ($line in @(git -C $SourceRepo ls-tree -r -l $SourceCommit -- $prefix)) {
  if ($line -notmatch '^\d+\s+blob\s+(?<oid>[0-9a-f]+)\s+(?<bytes>\d+)\t(?<path>.+)$') {
    throw "unexpected ls-tree record: $line"
  }
  $path = $matches.path
  $objectId = $matches.oid
  $byteLength = [int64]$matches.bytes
  $relative = $path.Substring($prefix.Length)
  $class = if ($relative -match '^analysis/test_.*\.py$') { 'test' }
    elseif ($relative -match '^analysis/.*\.py$') { 'source-code' }
    elseif ($relative -match '^analysis/.*\.json$') { 'analysis-contract' }
    elseif ($relative -match '^inputs/') { 'input-contract' }
    elseif ($relative -match '^outputs/') { 'generated-planning-output' }
    elseif ($relative -match '^publications/') { 'publication-workbench' }
    else { 'source-document' }
  $disposition = if ($class -eq 'generated-planning-output') {
    'preserve-and-replay-before-admission'
  }
  elseif ($class -eq 'publication-workbench') {
    'reference-until-method-core-fixed'
  }
  else {
    'method-core-candidate'
  }
  [pscustomobject][ordered]@{
    source_repository = 'https://github.com/giodl73-repo/RESONANCE.git'
    source_commit = $SourceCommit
    source_path = $path
    source_git_blob = $objectId
    source_bytes = $byteLength
    source_sha256 = Get-BlobSha256 $objectId
    artifact_class = $class
    license_disposition = 'MIT-root-license-at-source-commit'
    custody_status = 'enumerated-not-migrated'
    disposition = $disposition
  }
}

$rows | Export-Csv -LiteralPath $output -NoTypeInformation -Encoding utf8
Write-Output "Fluid method manifest: $($rows.Count) files, $((($rows.source_bytes | Measure-Object -Sum).Sum)) bytes"
Write-Output "Manifest: $output"
