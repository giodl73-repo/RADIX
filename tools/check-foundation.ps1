#requires -Version 7.0
[CmdletBinding()]
param([string]$Root = (Split-Path $PSScriptRoot -Parent))

Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'

function Test-LocalTarget {
    param([string]$Base, [string]$Document, [string]$Url)
    if (-not $Url -or $Url.StartsWith('#')) { return }
    if ($Url -match '^[A-Za-z][A-Za-z0-9+.-]*:' -or $Url.StartsWith('//')) { return }
    $path = [Uri]::UnescapeDataString(($Url -split '[?#]', 2)[0])
    if (-not $path) { return }
    $target = [IO.Path]::GetFullPath($path, (Split-Path $Document -Parent))
    $relative = [IO.Path]::GetRelativePath($Base, $target)
    if ($relative -eq '..' -or $relative.StartsWith("../") -or
        $relative.StartsWith('..\') -or [IO.Path]::IsPathRooted($relative)) {
        return "target escapes repository: $Url"
    }
    if (-not (Test-Path -LiteralPath $target)) { return "missing target: $Url" }
    $cursor = $target
    while ($cursor -ne $Base) {
        if ((Get-Item -Force -LiteralPath $cursor).Attributes -band [IO.FileAttributes]::ReparsePoint) {
            return "symlink/reparse targets are unsupported: $Url"
        }
        $cursor = Split-Path $cursor -Parent
    }
}

function Invoke-FoundationCheck {
    param([string]$Base)
    $required = @(
        'AGENTS.md', 'CONTEXT.md', 'CLAUDE.md', 'README.md', 'PRODUCT_PLAN.md',
        'LICENSE', 'CONTRIBUTING.md', 'docs/LICENSING.md', 'specs/README.md',
        '.gitignore', '.gitattributes', '.github/workflows/foundation.yml',
        'context/waves/PHASES.md', 'context/waves/2026-09-23-foundation/WAVE.md',
        'context/waves/2026-09-23-foundation/pulses/pulse-01.md',
        '.roles/ROLE.md', '.pitfall/PITFALL.md', '.pitfall/principles.md',
        '.pitfall/invariants.md', '.pitfall/pitfalls.md',
        'docs/research/FOUNDING_DECISIONS.md',
        'tools/check-foundation.ps1', 'tools/test-foundation.ps1'
    )
    $stages = @('README', 'MISSION', 'CONOPS', 'REQUIREMENTS', 'SPECIFICATION_BASELINE',
        'ARCHITECTURE', 'INTERFACES', 'DESIGN', 'CODE_RIGOR', 'IMPLEMENTATION_PLAN',
        'WORK_PACKAGES', 'VERIFICATION', 'VALIDATION', 'TRACE', 'REVIEW',
        'EVIDENCE', 'CHANGE_CONTROL', 'STAGE_EXECUTION')
    $required += $stages | ForEach-Object { "docs/vtrace/$_.md" }
    $roles = @('systems-engineer', 'rust-semantics-reviewer', 'runtime-lifecycle-reviewer',
        'verification-engineer', 'evidence-custodian', 'adoption-skeptic',
        'configuration-steward', 'security-boundary-reviewer')
    $required += $roles | ForEach-Object { ".roles/parliament/$_.md" }
    $required += @('wave', 'pulse', 'research') | ForEach-Object { ".claude/skills/oxigen-$_/SKILL.md" }
    $errors = [Collections.Generic.List[string]]::new()
    foreach ($file in $required) {
        if (-not (Test-Path -LiteralPath (Join-Path $Base $file) -PathType Leaf)) {
            $errors.Add("missing required file: $file")
        }
    }
    $listed = & git -C $Base ls-files --cached --others --exclude-standard -z
    if ($LASTEXITCODE -ne 0) { throw 'git ls-files failed; run inside an initialized checkout' }
    $files = ($listed -join "`n").Split([char]0, [StringSplitOptions]::RemoveEmptyEntries)
    # PowerShell's bundled Markdown parser handles code fences, references and escaped URLs.
    $null = '' | ConvertFrom-Markdown
    $count = 0
    foreach ($file in ($files | Sort-Object -Unique)) {
        if (-not $file.EndsWith('.md', [StringComparison]::OrdinalIgnoreCase)) { continue }
        $full = Join-Path $Base $file
        $failure = Test-LocalTarget $Base (Join-Path $Base 'README.md') $file
        if ($failure) { $errors.Add("$($file): $failure"); continue }
        $document = [Markdig.Markdown]::Parse([IO.File]::ReadAllText($full), $false)
        foreach ($node in [Markdig.Syntax.MarkdownObjectExtensions]::Descendants($document)) {
            if ($node -isnot [Markdig.Syntax.Inlines.LinkInline] -and
                $node -isnot [Markdig.Syntax.LinkReferenceDefinition]) { continue }
            $failure = Test-LocalTarget $Base $full $node.Url
            if ($failure) { $errors.Add("$($file): $failure") }
        }
        $count++
    }
    if ($errors.Count) { $errors | ForEach-Object { Write-Output "ERROR $_" }; return $false }
    Write-Output "OK foundation: $($required.Count) required files; $count Markdown files checked"
    return $true
}

try {
    $base = (Resolve-Path -LiteralPath $Root).Path.TrimEnd([IO.Path]::DirectorySeparatorChar)
    $result = @(Invoke-FoundationCheck $base)
    $result | Where-Object { $_ -isnot [bool] } | Write-Output
    if ($result[-1] -ne $true) { exit 1 }
} catch {
    Write-Output "ERROR $($_.Exception.Message)"
    exit 1
}
