# Windows equivalent of get-aoc-inputs.rs
# Usage: ./get-aoc-inputs.ps1 -Day day-01 -CurrentWorkingDirectory <repo root>
param(
    # formatted as `day-01` to match all other commands in the repo
    [Parameter(Mandatory = $true)]
    [string]$Day,
    # the justfile directory, so we're always in the root
    [Parameter(Mandatory = $true)]
    [string]$CurrentWorkingDirectory
)

# todo: fetch from web

$filePath = Join-Path (Join-Path $CurrentWorkingDirectory $Day) 'input.txt'
# UTF-8 without BOM, and no added trailing newline
[System.IO.File]::WriteAllText($filePath, "", (New-Object System.Text.UTF8Encoding($false)))
Write-Host "wrote $filePath"
