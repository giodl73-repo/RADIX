$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$required = @(
  'README.md', 'PRODUCT_PLAN.md', 'PROGRAM.md', 'STORY-TOC.md', 'ASSET-MAP.md',
  'MODULE-REGISTRY.csv', 'GLOSSARY.md', 'GOVERNANCE.md', 'CONTEXT.md',
  'AGENTS.md', 'CLAUDE.md', 'methods/module-contract-template.md',
  'methods/literature-map-template.md',
  'methods/chapter-claim-register-template.csv',
  'provenance/asset-manifest-template.csv',
  'provenance/ocean-atlas-file-manifest.csv',
  'provenance/ocean-atlas-dependencies.csv',
  'provenance/ocean-atlas-local-data-bundle.csv',
  'provenance/bundles/pfa-local-data-2026-08-13.zip',
  'provenance/pfa-local-data-bundle-receipt.md',
  'provenance/fluid-method-file-manifest.csv',
  'provenance/fluid-method-migration-receipt.csv',
  'provenance/fluid-method-parity.md',
  'reviews/2026-08-13-fluid-method-parity.md',
  'provenance/ocean-atlas-custody-report.md',
  'reviews/2026-08-13-ocean-atlas-manifest.md',
  'tools/build-ocean-manifest.ps1',
  'tools/build-fluid-method-manifest.ps1',
  'methods/dimensional-regime-comparison/README.md',
  'methods/dimensional-regime-comparison/MODULE.md',
  'methods/dimensional-regime-comparison/LITERATURE-MAP.md',
  'methods/dimensional-regime-comparison/CLAIM-REGISTER.csv',
  'methods/dimensional-regime-comparison/MIGRATION-RECEIPT.md',
  'methods/dimensional-regime-comparison/CALIBRATION-CONTRACT-v1.md',
  'methods/dimensional-regime-comparison/C01-ADMISSION-RECEIPT.md',
  'methods/dimensional-regime-comparison/analysis/audit_c01_admission.py',
  'methods/dimensional-regime-comparison/upstream/LICENSE',
  'methods/dimensional-regime-comparison/tests/test_audit_event_manifest.py',
  'methods/dimensional-regime-comparison/tests/test_audit_c01_admission.py',
  'provenance/x01-c01-source-manifest.csv',
  'provenance/x01-c01-stage-a-audit.csv',
  'reviews/2026-08-13-x01-module.md',
  '.roles/ROLE.md', 'context/waves/PHASES.md', 'provenance/README.md',
  '.claude/skills/contour-wave/SKILL.md',
  '.claude/skills/contour-pulse/SKILL.md',
  '.claude/skills/contour-research/SKILL.md'
)

$failures = @()
foreach ($relative in $required) {
  if (-not (Test-Path (Join-Path $repoRoot $relative))) {
    $failures += "missing required path: $relative"
  }
}

$csvContracts = @{
  'methods/chapter-claim-register-template.csv' = @(
    'claim_id', 'chapter', 'claim_text', 'evidence_level', 'owning_module',
    'evidence_receipt', 'observation_contract', 'validation_commit', 'status',
    'owner_role'
  )
  'provenance/asset-manifest-template.csv' = @(
    'asset_id', 'source_repository', 'source_commit', 'source_path',
    'destination_path', 'authorship', 'license_disposition', 'artifact_class',
    'source_sha256', 'destination_sha256', 'dependency_ids',
    'replay_or_inspection_command', 'evidence_ceiling', 'custody_status',
    'owner_role'
  )
}
foreach ($contract in $csvContracts.GetEnumerator()) {
  $contractPath = Join-Path $repoRoot $contract.Key
  if (-not (Test-Path $contractPath)) {
    continue
  }
  $headers = @((Import-Csv $contractPath | Select-Object -First 1).PSObject.Properties.Name)
  foreach ($expected in $contract.Value) {
    if ($expected -notin $headers) {
      $failures += "missing CSV contract field in $($contract.Key): $expected"
    }
  }
}

$oceanManifestPath = Join-Path $repoRoot 'provenance/ocean-atlas-file-manifest.csv'
if (Test-Path $oceanManifestPath) {
  $oceanManifest = @(Import-Csv $oceanManifestPath)
  if ($oceanManifest.Count -ne 227) {
    $failures += "expected 227 ocean inventory rows; found $($oceanManifest.Count)"
  }
  $duplicateOceanPaths = @($oceanManifest | Group-Object source_path | Where-Object Count -gt 1)
  if ($duplicateOceanPaths.Count) {
    $failures += "duplicate ocean inventory paths: $(($duplicateOceanPaths.Name) -join ', ')"
  }
  $trackedOcean = @($oceanManifest | Where-Object source_commit -eq '864b7e6e77dde2ddb66a4a09e090bfd6c6d0b762')
  if ($trackedOcean.Count -ne 158) {
    $failures += "expected 158 commit-custodied ocean files; found $($trackedOcean.Count)"
  }
  foreach ($row in $oceanManifest) {
    if ($row.source_sha256 -notmatch '^[0-9a-f]{64}$') {
      $failures += "invalid ocean SHA-256: $($row.source_path)"
    }
    if (-not $row.disposition) {
      $failures += "missing ocean disposition: $($row.source_path)"
    }
  }
}

$oceanDependencyPath = Join-Path $repoRoot 'provenance/ocean-atlas-dependencies.csv'
if (Test-Path $oceanDependencyPath) {
  $oceanDependencies = @(Import-Csv $oceanDependencyPath)
  if ($oceanDependencies.Count -ne 533) {
    $failures += "expected 533 ocean dependency edges; found $($oceanDependencies.Count)"
  }
  $unresolvedOcean = @($oceanDependencies | Where-Object resolution -eq 'unresolved')
  if ($unresolvedOcean.Count) {
    $failures += "unresolved ocean dependencies: $($unresolvedOcean.Count)"
  }
}

$bundlePath = Join-Path $repoRoot 'provenance/bundles/pfa-local-data-2026-08-13.zip'
$bundleLedgerPath = Join-Path $repoRoot 'provenance/ocean-atlas-local-data-bundle.csv'
if ((Test-Path $bundlePath) -and (Test-Path $bundleLedgerPath)) {
  $bundleHash = (Get-FileHash -LiteralPath $bundlePath -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($bundleHash -ne '968c70d046d1dbcb58929f9c4d8f89212805455bae78d986fdb5527e5d144cfc') {
    $failures += "ocean local-data bundle digest mismatch: $bundleHash"
  }
  $bundleLedger = @(Import-Csv $bundleLedgerPath)
  if ($bundleLedger.Count -ne 34) {
    $failures += "expected 34 ocean local-data bundle rows; found $($bundleLedger.Count)"
  }
  Add-Type -AssemblyName System.IO.Compression.FileSystem
  $archive = [IO.Compression.ZipFile]::OpenRead($bundlePath)
  try {
    $entries = @($archive.Entries | Where-Object { -not $_.FullName.EndsWith('/') })
    if ($entries.Count -ne 34) {
      $failures += "expected 34 ocean local-data ZIP members; found $($entries.Count)"
    }
    foreach ($row in $bundleLedger) {
      $entry = @($entries | Where-Object FullName -eq $row.member_path)
      if ($entry.Count -ne 1) {
        $failures += "missing or duplicate ocean bundle member: $($row.member_path)"
        continue
      }
      $sha = [Security.Cryptography.SHA256]::Create()
      $stream = $entry[0].Open()
      try {
        $entryHash = [Convert]::ToHexString($sha.ComputeHash($stream)).ToLowerInvariant()
      }
      finally {
        $stream.Dispose()
        $sha.Dispose()
      }
      if ($entryHash -ne $row.sha256) {
        $failures += "ocean bundle member digest mismatch: $($row.member_path)"
      }
    }
  }
  finally {
    $archive.Dispose()
  }
}

$fluidManifestPath = Join-Path $repoRoot 'provenance/fluid-method-file-manifest.csv'
if (Test-Path $fluidManifestPath) {
  $fluidManifest = @(Import-Csv $fluidManifestPath)
  if ($fluidManifest.Count -ne 39) {
    $failures += "expected 39 fluid-method rows; found $($fluidManifest.Count)"
  }
  $duplicateFluidPaths = @($fluidManifest | Group-Object source_path | Where-Object Count -gt 1)
  if ($duplicateFluidPaths.Count) {
    $failures += "duplicate fluid-method paths: $(($duplicateFluidPaths.Name) -join ', ')"
  }
  foreach ($row in $fluidManifest) {
    if ($row.source_commit -ne '9f99dc99a1d00cb7eee1b07090154f822b6146ce') {
      $failures += "unexpected fluid-method commit: $($row.source_path)"
    }
    if ($row.source_sha256 -notmatch '^[0-9a-f]{64}$') {
      $failures += "invalid fluid-method SHA-256: $($row.source_path)"
    }
  }
}

$fluidMigrationPath = Join-Path $repoRoot 'provenance/fluid-method-migration-receipt.csv'
if (Test-Path $fluidMigrationPath) {
  $fluidMigration = @(Import-Csv $fluidMigrationPath)
  if ($fluidMigration.Count -ne 24) {
    $failures += "expected 24 migrated fluid-method rows; found $($fluidMigration.Count)"
  }
  foreach ($row in $fluidMigration) {
    $destination = Join-Path $repoRoot $row.destination_path
    if (-not (Test-Path $destination)) {
      $failures += "missing migrated fluid-method file: $($row.destination_path)"
      continue
    }
    $actualHash = (Get-FileHash -LiteralPath $destination -Algorithm SHA256).Hash.ToLowerInvariant()
    if ($actualHash -ne $row.source_sha256 -or $actualHash -ne $row.destination_sha256) {
      $failures += "migrated fluid-method digest mismatch: $($row.destination_path)"
    }
  }
}

$fluidLicensePath = Join-Path $repoRoot 'methods/dimensional-regime-comparison/upstream/LICENSE'
if (Test-Path $fluidLicensePath) {
  $fluidLicenseHash = (Get-FileHash -LiteralPath $fluidLicensePath -Algorithm SHA256).Hash.ToLowerInvariant()
  if ($fluidLicenseHash -ne '97e03521352700ad0f659e2e615fa2f6ea9e0314a6bcb1439bc4de794058adbe') {
    $failures += "migrated fluid-method license digest mismatch: $fluidLicenseHash"
  }
}

$c01SourcePath = Join-Path $repoRoot 'provenance/x01-c01-source-manifest.csv'
$c01AuditPath = Join-Path $repoRoot 'provenance/x01-c01-stage-a-audit.csv'
if ((Test-Path $c01SourcePath) -and (Test-Path $c01AuditPath)) {
  $c01Source = @(Import-Csv $c01SourcePath)
  $c01Audit = @(Import-Csv $c01AuditPath)
  if ($c01Source.Count -ne 16 -or $c01Audit.Count -ne 16) {
    $failures += "expected 16 C01 source and audit rows; found $($c01Source.Count) and $($c01Audit.Count)"
  }
  $sourceNames = @($c01Source | ForEach-Object file | Sort-Object)
  $auditNames = @($c01Audit | ForEach-Object file | Sort-Object)
  if (Compare-Object $sourceNames $auditNames) {
    $failures += 'C01 source and audit filenames differ'
  }
  foreach ($row in $c01Source) {
    if ($row.sha256 -notmatch '^[0-9a-f]{64}$' -or [int64]$row.bytes -le 0) {
      $failures += "invalid C01 source identity: $($row.file)"
    }
  }
  $c01Candidates = @($c01Audit | Where-Object stage_a_status -eq 'operator_candidate')
  if ($c01Candidates.Count -ne 11) {
    $failures += "expected 11 C01 Stage A operator candidates; found $($c01Candidates.Count)"
  }
  $allowedC01States = @(
    'operator_candidate', 'exclude_no_100m_kernel',
    'exclude_insufficient_qc_support', 'exclude_operator'
  )
  foreach ($row in $c01Audit) {
    if ($row.stage_a_status -notin $allowedC01States) {
      $failures += "invalid C01 Stage A status: $($row.stage_a_status)"
    }
  }
}

$roleFiles = @(Get-ChildItem (Join-Path $repoRoot '.roles') -Recurse -Filter '*.md' -ErrorAction SilentlyContinue)
if ($roleFiles.Count -lt 10) {
  $failures += "expected at least 10 role documents including ROLE.md; found $($roleFiles.Count)"
}

$registryPath = Join-Path $repoRoot 'MODULE-REGISTRY.csv'
if (Test-Path $registryPath) {
  $registry = @(Import-Csv $registryPath)
  $ids = @($registry | ForEach-Object { $_.id })
  $duplicateIds = @($ids | Group-Object | Where-Object { $_.Count -gt 1 })
  foreach ($duplicate in $duplicateIds) {
    $failures += "duplicate module id: $($duplicate.Name)"
  }
  foreach ($row in $registry) {
    if ($row.state -notin @(
      'planned',
      'survey-ready',
      'concept-ready',
      'asset-intake',
      'foundation-ready',
      'research-ready',
      'analysis',
      'review',
      'complete-positive',
      'complete-partial',
      'complete-incompatible',
      'complete-negative',
      'complete-unresolved'
    )) {
      $failures += "invalid module state for $($row.id): $($row.state)"
    }
    foreach ($dependency in @($row.depends_on -split ';' | Where-Object { $_ })) {
      if ($dependency -notin $ids) {
        $failures += "unknown dependency for $($row.id): $dependency"
      }
    }
  }
  $pending = @($ids)
  while ($pending.Count -gt 0) {
    $ready = @($pending | Where-Object {
      $candidate = $_
      $candidateRow = $registry | Where-Object { $_.id -eq $candidate }
      $blocking = @($candidateRow.depends_on -split ';' | Where-Object {
        $_ -and $_ -in $pending
      })
      $blocking.Count -eq 0
    })
    if ($ready.Count -eq 0) {
      $failures += "module dependency cycle among: $($pending -join ', ')"
      break
    }
    $pending = @($pending | Where-Object { $_ -notin $ready })
  }
}

$markdown = @(Get-ChildItem $repoRoot -Recurse -Filter '*.md' | Where-Object {
  $_.FullName -notmatch '[\\/]\.git[\\/]'
})
foreach ($file in $markdown) {
  $text = Get-Content $file.FullName -Raw
  if ($text -match '(?m)[ \t]+$') {
    $failures += "trailing whitespace: $($file.FullName.Substring($repoRoot.Length + 1))"
  }

  $links = [regex]::Matches($text, '!?' + '\[[^\]]*\]\(([^)]+)\)')
  foreach ($match in $links) {
    $target = $match.Groups[1].Value.Trim()
    if ($target -match '^(https?://|mailto:|#)' -or $target -eq '') {
      continue
    }
    $pathOnly = ($target -split '#', 2)[0]
    $resolved = Join-Path $file.DirectoryName $pathOnly
    if (-not (Test-Path $resolved)) {
      $relativeFile = $file.FullName.Substring($repoRoot.Length + 1)
      $failures += "broken relative link in ${relativeFile}: $target"
    }
  }
}

if ($failures.Count -gt 0) {
  $failures | ForEach-Object { Write-Error $_ }
  exit 1
}

Write-Output "CONTOUR validation passed: $($required.Count) required paths, $($roleFiles.Count) role docs, $($markdown.Count) markdown files."
