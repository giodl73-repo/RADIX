#requires -Version 7.0
Set-StrictMode -Version Latest
$ErrorActionPreference = 'Stop'
$root = Split-Path $PSScriptRoot -Parent
$tempBase = [IO.Path]::GetFullPath([IO.Path]::GetTempPath())
$scratch = Join-Path $tempBase ("oxigen-foundation-" + [guid]::NewGuid().ToString('N'))
$pwsh = (Get-Process -Id $PID).Path
$cases = 0

function Assert-Check {
    param([bool]$Pass, [string]$Label, [string]$Expected = '')
    $output = & $pwsh -NoProfile -File (Join-Path $scratch 'tools/check-foundation.ps1') -Root $scratch 2>&1
    $code = $LASTEXITCODE
    if (($Pass -and $code -ne 0) -or (-not $Pass -and $code -eq 0) -or
        ($Expected -and ($output -join "`n") -notlike "*$Expected*")) {
        throw "$($Label): unexpected exit $code or diagnostic: $output"
    }
    $script:cases++
}

try {
    $null = New-Item -ItemType Directory -Path $scratch
    $listed = & git -C $root ls-files --cached --others --exclude-standard -z
    if ($LASTEXITCODE -ne 0) { throw 'git ls-files failed' }
    foreach ($file in (($listed -join "`n").Split([char]0, [StringSplitOptions]::RemoveEmptyEntries) | Sort-Object -Unique)) {
        $destination = Join-Path $scratch $file
        $null = New-Item -ItemType Directory -Force -Path (Split-Path $destination -Parent)
        Copy-Item -LiteralPath (Join-Path $root $file) -Destination $destination
    }
    $null = & git -C $scratch init --quiet
    if ($LASTEXITCODE -ne 0) { throw 'fixture git init failed' }
    Assert-Check $true 'valid standalone checkout'

    $license = Join-Path $scratch 'LICENSE'
    Move-Item -LiteralPath $license -Destination "$license.saved"
    Assert-Check $false 'missing required file' 'missing required file: LICENSE'
    Move-Item -LiteralPath "$license.saved" -Destination $license

    $fixture = Join-Path $scratch 'fixture.md'
    $badCases = [ordered]@{
        'inline missing' = '[bad](missing.md)'
        'reference missing' = "[bad][missing]`n`n[missing]: missing.md"
        'unused reference missing' = '[missing]: missing.md'
        'nested missing' = '[bad](missing(dir).md)'
        'escaped root' = '[bad](../outside.md)'
        'encoded escape' = '[bad](%2e%2e/outside.md)'
    }
    foreach ($case in $badCases.GetEnumerator()) {
        [IO.File]::WriteAllText($fixture, $case.Value)
        Assert-Check $false $case.Key
    }
    [IO.File]::WriteAllText((Join-Path $scratch 'space name.md'), '# Test')
    [IO.File]::WriteAllText($fixture, @'
[space](space%20name.md)
[angle](<space name.md>)
[reference][r]
[r]: README.md
[anchor](README.md#ignored)
[external](https://example.invalid/unfetched)
[mail](mailto:example@example.invalid)
`[code](not-a-file.md)`
~~~markdown
[example](not-a-file.md)
~~~
'@)
    Assert-Check $true 'valid links and code exclusions'
    Write-Output "OK foundation self-test: $cases cases"
} finally {
    $resolved = [IO.Path]::GetFullPath($scratch)
    $relative = [IO.Path]::GetRelativePath($tempBase, $resolved)
    if ($relative.StartsWith('oxigen-foundation-') -and
        -not $relative.Contains([IO.Path]::DirectorySeparatorChar) -and
        (Test-Path -LiteralPath $resolved)) {
        Remove-Item -LiteralPath $resolved -Recurse -Force
    } else {
        throw "Refusing cleanup outside the owned temporary directory: $resolved"
    }
}
