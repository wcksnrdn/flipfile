# One-line installer for flipfile on Windows 10/11 (PowerShell)
# Usage: irm https://raw.githubusercontent.com/wcksnrdn/flipfile/main/scripts/install.ps1 | iex
#
# The installer is checked against the release's SHA256SUMS.txt before it runs.
# A missing or mismatched checksum stops the install.

$ErrorActionPreference = "Stop"
$Repo = "wcksnrdn/flipfile"

Write-Host "=> Fetching latest flipfile release from GitHub ($Repo)..." -ForegroundColor Cyan
$Release = Invoke-RestMethod -Uri "https://api.github.com/repos/$Repo/releases/latest"
$Tag = $Release.tag_name
$Version = $Tag.TrimStart("v")

$BaseUrl = "https://github.com/$Repo/releases/download/$Tag"
$Asset = "flipfile_${Version}_x64-setup.exe"
$OutFile = Join-Path $env:TEMP $Asset

try {
    $Sums = (Invoke-WebRequest -Uri "$BaseUrl/SHA256SUMS.txt" -UseBasicParsing).Content
    if ($Sums -is [byte[]]) { $Sums = [System.Text.Encoding]::UTF8.GetString($Sums) }
    $Expected = $null
    foreach ($Line in $Sums -split "`n") {
        $Parts = $Line.Trim() -split "\s+", 2
        if ($Parts.Count -eq 2 -and $Parts[1].TrimStart("*") -eq $Asset) { $Expected = $Parts[0].ToLower(); break }
    }
    if (-not $Expected) { throw "$Asset is not listed in SHA256SUMS.txt. Nothing was installed." }

    Write-Host "=> Downloading flipfile $Tag installer..." -ForegroundColor Cyan
    Invoke-WebRequest -Uri "$BaseUrl/$Asset" -OutFile $OutFile -UseBasicParsing

    $Actual = (Get-FileHash -Path $OutFile -Algorithm SHA256).Hash.ToLower()
    if ($Actual -ne $Expected) {
        throw "Checksum mismatch for $Asset. Nothing was installed.`n  expected: $Expected`n  got:      $Actual"
    }
    Write-Host "=> Checksum OK (sha256 $Actual)" -ForegroundColor Cyan

    Write-Host "=> Launching flipfile installer..." -ForegroundColor Green
    Start-Process -FilePath $OutFile -Wait
    Write-Host "✓ flipfile $Tag installation finished" -ForegroundColor Green
}
finally {
    Remove-Item -Path $OutFile -ErrorAction SilentlyContinue
}
