$ErrorActionPreference = 'Stop'

$repoRoot = Split-Path -Parent $PSScriptRoot
$required = @(
  'README.md', 'PRODUCT_PLAN.md', 'CONTEXT.md', 'AGENTS.md', 'CLAUDE.md',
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

$roleFiles = @(Get-ChildItem (Join-Path $repoRoot '.roles') -Recurse -Filter '*.md' -ErrorAction SilentlyContinue)
if ($roleFiles.Count -lt 10) {
  $failures += "expected at least 10 role documents including ROLE.md; found $($roleFiles.Count)"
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
