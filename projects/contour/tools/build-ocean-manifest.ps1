param(
  [string]$SourceRepo = 'C:\src\rmm',
  [string]$SourceCommit = '864b7e6e77dde2ddb66a4a09e090bfd6c6d0b762'
)

$ErrorActionPreference = 'Stop'
$repoRoot = Split-Path -Parent $PSScriptRoot
$sourcePrefix = 'research/planetary-fluid-atlas/'
$sourceAtlasRoot = Join-Path $SourceRepo ($sourcePrefix.TrimEnd('/').Replace('/', '\'))
$manifestPath = Join-Path $repoRoot 'provenance/ocean-atlas-file-manifest.csv'
$dependencyPath = Join-Path $repoRoot 'provenance/ocean-atlas-dependencies.csv'
$bundleLedgerPath = Join-Path $repoRoot 'provenance/ocean-atlas-local-data-bundle.csv'
$bundleMembers = @{}
if (Test-Path $bundleLedgerPath) {
  foreach ($row in @(Import-Csv $bundleLedgerPath)) {
    $bundleMembers[$row.source_path] = $row
  }
}

if ((git -C $SourceRepo cat-file -t $SourceCommit) -ne 'commit') {
  throw "source commit is unavailable: $SourceCommit"
}

function Get-BlobSha256([string]$ObjectId) {
  $start = [System.Diagnostics.ProcessStartInfo]::new()
  $start.FileName = 'git'
  $start.ArgumentList.Add('-C')
  $start.ArgumentList.Add($SourceRepo)
  $start.ArgumentList.Add('cat-file')
  $start.ArgumentList.Add('blob')
  $start.ArgumentList.Add($ObjectId)
  $start.UseShellExecute = $false
  $start.RedirectStandardOutput = $true
  $start.RedirectStandardError = $true
  $process = [System.Diagnostics.Process]::Start($start)
  $sha = [System.Security.Cryptography.SHA256]::Create()
  try {
    $hash = $sha.ComputeHash($process.StandardOutput.BaseStream)
    $errorText = $process.StandardError.ReadToEnd()
    $process.WaitForExit()
    if ($process.ExitCode -ne 0) {
      throw "git cat-file failed for ${ObjectId}: $errorText"
    }
    return [Convert]::ToHexString($hash).ToLowerInvariant()
  }
  finally {
    $sha.Dispose()
    $process.Dispose()
  }
}

function Get-ArtifactClass([string]$RelativePath) {
  if ($RelativePath -match '^analysis/__pycache__/') { return 'regenerable-bytecode-cache' }
  if ($RelativePath -match '^data/.*\.schema\.json$') { return 'local-ignored-schema' }
  if ($RelativePath -match '^data/') { return 'local-ignored-data-contract' }
  if ($RelativePath -match '^analysis/test_.*\.py$') { return 'test' }
  if ($RelativePath -match '^analysis/.*\.py$') { return 'source-code' }
  if ($RelativePath -match '^analysis/requirements-.*\.txt$') { return 'environment' }
  if ($RelativePath -match 'schema|blueprint|contract' -and $RelativePath -match '\.(json|md)$') { return 'schema-contract' }
  if ($RelativePath -match '^fixtures/.*/materialized/') { return 'generated-fixture' }
  if ($RelativePath -match '^fixtures/') { return 'fixture-source' }
  if ($RelativePath -match '^results/') { return 'generated-result' }
  if ($RelativePath -match '^inputs/') { return 'input-registration' }
  if ($RelativePath -match '^figures/') { return 'source-figure' }
  if ($RelativePath -match '\.md$') { return 'source-document' }
  return 'source-artifact'
}

function Get-Disposition([string]$ArtifactClass) {
  switch -Wildcard ($ArtifactClass) {
    'regenerable-bytecode-cache' { return 'exclude-regenerate-from-custodied-source' }
    'local-ignored-*' { return 'blocked-until-commit-or-independent-byte-receipt' }
    'generated-*' { return 'preserve-frozen-and-replay-before-admission' }
    'test' { return 'preserve-frozen-for-parity' }
    'source-code' { return 'preserve-frozen-then-adapt-in-pulse-05' }
    'environment' { return 'preserve-frozen-and-resolve-environment' }
    default { return 'preserve-frozen-candidate' }
  }
}

function Get-LicenseDisposition([string]$ArtifactClass) {
  if ($ArtifactClass -in @('generated-result', 'generated-fixture', 'fixture-source', 'input-registration')) {
    return 'review-required-mixed-data-or-derived-artifact'
  }
  return 'MIT-root-license-at-source-commit'
}

$treeLines = @(git -C $SourceRepo ls-tree -r -l $SourceCommit -- $sourcePrefix)
$tree = foreach ($line in $treeLines) {
  if ($line -notmatch '^(?<mode>\d+)\s+blob\s+(?<oid>[0-9a-f]+)\s+(?<bytes>\d+)\t(?<path>.+)$') {
    throw "unexpected ls-tree record: $line"
  }
  [pscustomobject]@{
    mode = $matches.mode
    oid = $matches.oid
    bytes = [int64]$matches.bytes
    path = $matches.path
  }
}

$pathSet = @{}
foreach ($entry in $tree) { $pathSet[$entry.path] = $true }
$localOnlyFiles = @(
  Get-ChildItem (Join-Path $sourceAtlasRoot 'data') -Recurse -File -Force -ErrorAction SilentlyContinue
  Get-ChildItem (Join-Path $sourceAtlasRoot 'analysis\__pycache__') -Recurse -File -Force -ErrorAction SilentlyContinue
)
$localOnlyPathSet = @{}
foreach ($file in $localOnlyFiles) {
  $relative = $file.FullName.Substring($sourceAtlasRoot.Length + 1).Replace('\', '/')
  $fullSourcePath = $sourcePrefix + $relative
  if (-not $pathSet.ContainsKey($fullSourcePath)) {
    $localOnlyPathSet[$fullSourcePath] = $true
  }
}

$manifest = foreach ($entry in $tree) {
  $relative = $entry.path.Substring($sourcePrefix.Length)
  $class = Get-ArtifactClass $relative
  [pscustomobject][ordered]@{
    asset_id = 'PFA-' + $entry.oid.Substring(0, 12)
    source_repository = 'https://github.com/giodl73-repo/RESONANCE.git'
    source_commit = $SourceCommit
    source_path = $entry.path
    destination_path = ''
    authorship = 'Giovanni Della-Libera; verify embedded/external attribution'
    license_disposition = Get-LicenseDisposition $class
    artifact_class = $class
    source_git_blob = $entry.oid
    source_bytes = $entry.bytes
    source_sha256 = Get-BlobSha256 $entry.oid
    destination_sha256 = ''
    dependency_ids = ''
    replay_or_inspection_command = "git -C C:\src\rmm show ${SourceCommit}:$($entry.path)"
    evidence_ceiling = 'upstream-frozen; no ocean-Jupiter empirical transfer result'
    custody_status = 'enumerated-not-migrated'
    disposition = Get-Disposition $class
    owner_role = 'source-provenance-custodian'
  }
}

$localManifest = foreach ($file in $localOnlyFiles) {
  $relative = $file.FullName.Substring($sourceAtlasRoot.Length + 1).Replace('\', '/')
  $fullSourcePath = $sourcePrefix + $relative
  if ($pathSet.ContainsKey($fullSourcePath)) { continue }
  $class = Get-ArtifactClass $relative
  $sha256 = (Get-FileHash -LiteralPath $file.FullName -Algorithm SHA256).Hash.ToLowerInvariant()
  $bundled = $bundleMembers.ContainsKey($fullSourcePath) -and
    $bundleMembers[$fullSourcePath].sha256 -eq $sha256
  [pscustomobject][ordered]@{
    asset_id = 'PFA-LOCAL-' + $sha256.Substring(0, 12)
    source_repository = 'local-only:C:\src\rmm'
    source_commit = ''
    source_path = $fullSourcePath
    destination_path = if ($bundled) { 'provenance/bundles/pfa-local-data-2026-08-13.zip#' + $file.Name } else { '' }
    authorship = 'unresolved-local-only'
    license_disposition = 'review-required-not-in-source-commit'
    artifact_class = $class
    source_git_blob = ''
    source_bytes = $file.Length
    source_sha256 = $sha256
    destination_sha256 = ''
    dependency_ids = ''
    replay_or_inspection_command = "Get-FileHash -Algorithm SHA256 -LiteralPath '$($file.FullName)'"
    evidence_ceiling = 'local-only; not commit-custodied'
    custody_status = if ($bundled) { 'independently-bundled-not-admitted' } else { 'blocked-local-ignored' }
    disposition = Get-Disposition $class
    owner_role = 'source-provenance-custodian'
  }
}
$manifest = @($manifest) + @($localManifest)

$dependencies = [System.Collections.Generic.List[object]]::new()
function Add-Dependency(
  [string]$SourcePath,
  [string]$Kind,
  [string]$Locator,
  [string]$Resolution,
  [string]$ResolvedTarget
) {
  $dependencies.Add([pscustomobject][ordered]@{
    source_path = $SourcePath
    dependency_kind = $Kind
    locator = $Locator
    resolution = $Resolution
    resolved_target = $ResolvedTarget
    source_commit = $SourceCommit
  })
}

foreach ($entry in $tree) {
  $extension = [IO.Path]::GetExtension($entry.path).ToLowerInvariant()
  if ($extension -notin @('.md', '.py', '.json', '.txt')) { continue }
  $content = @(git -C $SourceRepo show "${SourceCommit}:$($entry.path)") -join "`n"

  if ($extension -eq '.md') {
    foreach ($match in [regex]::Matches($content, '!?' + '\[[^\]]*\]\((?<target>[^)]+)\)')) {
      $target = $match.Groups['target'].Value.Trim().Trim('<', '>')
      if (-not $target) { continue }
      if ($target -match '^(https?://|doi:|mailto:)') {
        Add-Dependency $entry.path 'external-link' $target 'external-not-byte-custodied' ''
        continue
      }
      if ($target.StartsWith('#')) { continue }
      $pathOnly = ($target -split '#', 2)[0] -split '\?', 2 | Select-Object -First 1
      $base = [IO.Path]::GetDirectoryName($entry.path).Replace('\', '/')
      $combined = if ($base) { "$base/$pathOnly" } else { $pathOnly }
      $segments = [System.Collections.Generic.List[string]]::new()
      foreach ($segment in $combined.Split('/')) {
        if ($segment -eq '..') { if ($segments.Count) { $segments.RemoveAt($segments.Count - 1) } }
        elseif ($segment -ne '.' -and $segment) { $segments.Add($segment) }
      }
      $resolved = $segments -join '/'
      if ($pathSet.ContainsKey($resolved)) {
        Add-Dependency $entry.path 'relative-link' $target 'internal-at-frozen-commit' $resolved
      }
      elseif ($localOnlyPathSet.ContainsKey($resolved)) {
        Add-Dependency $entry.path 'relative-link' $target 'local-ignored-not-commit-custodied' $resolved
      }
      elseif ((git -C $SourceRepo cat-file -e "${SourceCommit}:$resolved" 2>$null) -eq $null -and $LASTEXITCODE -eq 0) {
        Add-Dependency $entry.path 'relative-link' $target 'repository-external-to-atlas' $resolved
      }
      else {
        Add-Dependency $entry.path 'relative-link' $target 'unresolved' $resolved
      }
    }
  }

  if ($extension -eq '.py') {
    foreach ($match in [regex]::Matches($content, '(?m)^(?:from\s+(?<from>[A-Za-z0-9_\.]+)\s+import|import\s+(?<import>[A-Za-z0-9_\.]+))')) {
      $module = if ($match.Groups['from'].Success) { $match.Groups['from'].Value } else { $match.Groups['import'].Value }
      $leaf = ($module -split '\.')[0]
      $localTarget = "$sourcePrefix" + "analysis/$leaf.py"
      if ($pathSet.ContainsKey($localTarget)) {
        Add-Dependency $entry.path 'python-import' $module 'internal-at-frozen-commit' $localTarget
      }
      else {
        Add-Dependency $entry.path 'python-import' $module 'python-runtime-or-package' ''
      }
    }
  }

  if ($entry.path -match 'requirements-.*\.txt$') {
    foreach ($line in $content -split "`n") {
      $requirement = $line.Trim()
      if ($requirement -and -not $requirement.StartsWith('#')) {
        Add-Dependency $entry.path 'python-requirement' $requirement 'external-package-declared' ''
      }
    }
  }
}

$licenseOid = (git -C $SourceRepo rev-parse "${SourceCommit}:LICENSE").Trim()
Add-Dependency $sourcePrefix.TrimEnd('/') 'license' 'LICENSE' 'repository-external-to-atlas' "LICENSE@$licenseOid"

$manifest | Export-Csv -LiteralPath $manifestPath -NoTypeInformation -Encoding utf8
$uniqueDependencies = @($dependencies | Sort-Object source_path, dependency_kind, locator -Unique)
$uniqueDependencies | Export-Csv -LiteralPath $dependencyPath -NoTypeInformation -Encoding utf8

Write-Output "Ocean manifest: $($manifest.Count) files, $((($manifest.source_bytes | Measure-Object -Sum).Sum)) bytes"
Write-Output "Tracked at commit: $($tree.Count); local ignored: $($localManifest.Count)"
Write-Output "Dependency edges: $($uniqueDependencies.Count)"
Write-Output "Manifest: $manifestPath"
Write-Output "Dependencies: $dependencyPath"
