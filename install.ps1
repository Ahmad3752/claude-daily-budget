# Installs the Daily budget status line for Claude Code.
# Run from the folder that contains both files:
#   powershell -ExecutionPolicy Bypass -File install.ps1

$ErrorActionPreference = 'Stop'

$claudeDir = Join-Path ([Environment]::GetFolderPath('UserProfile')) '.claude'
if (-not (Test-Path $claudeDir)) { New-Item -ItemType Directory -Path $claudeDir | Out-Null }

# 1. Copy the status line script into %USERPROFILE%\.claude
$src = Join-Path $PSScriptRoot 'daily-budget.ps1'
$dst = Join-Path $claudeDir 'daily-budget.ps1'
if (-not (Test-Path $src)) { throw "daily-budget.ps1 not found next to install.ps1 ($src)" }
Copy-Item $src $dst -Force
try { Unblock-File $dst } catch {}
Write-Host "Copied script to $dst"

# 2. Point Claude Code's statusLine setting at it (forward slashes, quoted for usernames with spaces)
$cmd = 'powershell -NoProfile -ExecutionPolicy Bypass -File "' + ($dst -replace '\\', '/') + '"'
$settingsPath = Join-Path $claudeDir 'settings.json'
$settings = New-Object PSObject
if (Test-Path $settingsPath) {
    $text = [IO.File]::ReadAllText($settingsPath)
    $backup = "$settingsPath.bak-daily-budget"
    Copy-Item $settingsPath $backup -Force
    Write-Host "Backed up your settings to $backup"
    if ($text.Trim()) {
        try { $settings = $text | ConvertFrom-Json }
        catch { throw "Couldn't read $settingsPath as JSON, so nothing was changed. Add the statusLine block by hand (see README)." }
    }
}

$statusLine = [pscustomobject]@{ type = 'command'; command = $cmd }
if ($settings.PSObject.Properties['statusLine']) {
    Write-Host 'Replacing your existing statusLine (the old one is in the backup).'
    $settings.statusLine = $statusLine
} else {
    $settings | Add-Member -NotePropertyName statusLine -NotePropertyValue $statusLine
}
$json = $settings | ConvertTo-Json -Depth 100
[IO.File]::WriteAllText($settingsPath, $json, (New-Object System.Text.UTF8Encoding $false))
Write-Host "Updated $settingsPath"

# 3. Self-test with made-up numbers (uses a temp state file, so your real data isn't touched)
$env:DAILY_BUDGET_STATE = Join-Path $env:TEMP 'daily-budget-selftest.json'
Remove-Item $env:DAILY_BUDGET_STATE -ErrorAction SilentlyContinue
$reset5h = [DateTimeOffset]::UtcNow.AddHours(3).ToUnixTimeSeconds()
$reset7d = [DateTimeOffset]::UtcNow.AddDays(5).ToUnixTimeSeconds()
$sample = '{"rate_limits":{"five_hour":{"used_percentage":22,"resets_at":' + $reset5h + '},"seven_day":{"used_percentage":40,"resets_at":' + $reset7d + '}}}'
Write-Host ''
Write-Host 'Self-test (fake numbers: week 40% used, resets in 5 days):'
# The script prints UTF-8 (like Claude Code expects); read and show it as UTF-8 too,
# otherwise the console's old code page turns the bar into garbage characters.
$prevEnc = [Console]::OutputEncoding
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false } catch {}
$out = $sample | powershell -NoProfile -ExecutionPolicy Bypass -File $dst
Write-Host $out
try { [Console]::OutputEncoding = $prevEnc } catch {}
Remove-Item $env:DAILY_BUDGET_STATE -ErrorAction SilentlyContinue
Remove-Item Env:\DAILY_BUDGET_STATE -ErrorAction SilentlyContinue

Write-Host ''
Write-Host 'Done. Restart Claude Code (or just send a message) and the bar appears at the bottom.'
