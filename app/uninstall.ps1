# Removes Budget Buddy without its uninstaller.
# Use this when Windows (Smart App Control) blocks the normal uninstall with
# "Error launching installer".
#
# Run in PowerShell:
#   irm https://raw.githubusercontent.com/Ahmad3752/claude-daily-budget/main/app/uninstall.ps1 | iex
#
# Your status line and its saved numbers in %USERPROFILE%\.claude are left alone.

$ErrorActionPreference = 'SilentlyContinue'
Write-Host 'Removing Budget Buddy...'

# 1. Stop the app if it's running
Get-Process | Where-Object { $_.ProcessName -in @('Budget Buddy', 'budget-buddy') } | Stop-Process -Force
Start-Sleep -Milliseconds 800

# 2. Find where it was installed (from its entry in Settings > Apps)
$uninstallRoot = 'HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall'
$entry = Get-ChildItem $uninstallRoot | Where-Object { (Get-ItemProperty $_.PSPath).DisplayName -eq 'Budget Buddy' } | Select-Object -First 1
$installDir = Join-Path $env:LOCALAPPDATA 'Budget Buddy'
if ($entry) {
    $props = Get-ItemProperty $entry.PSPath
    if ($props.InstallLocation) {
        $installDir = $props.InstallLocation.Trim('"')
    } elseif ($props.UninstallString) {
        $installDir = Split-Path ($props.UninstallString.Trim('"').Split('"')[0])
    }
}

# 3. Delete the app's files
if (Test-Path $installDir) {
    Remove-Item $installDir -Recurse -Force
    Write-Host "  Deleted $installDir"
}

# 4. Remove it from Settings > Apps
if ($entry) {
    Remove-Item $entry.PSPath -Recurse -Force
    Write-Host '  Removed it from the Apps list'
}

# 5. Stop it starting with Windows
foreach ($key in @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Run',
                   'HKCU:\Software\Microsoft\Windows\CurrentVersion\Explorer\StartupApproved\Run')) {
    $item = Get-ItemProperty $key
    if ($item) {
        foreach ($p in $item.PSObject.Properties) {
            if ($p.Name -like '*Budget Buddy*' -or $p.Name -like '*budget-buddy*' -or "$($p.Value)" -like '*Budget Buddy*') {
                Remove-ItemProperty $key -Name $p.Name
                Write-Host "  Removed start-with-Windows entry '$($p.Name)'"
            }
        }
    }
}

# 6. Shortcuts
foreach ($lnk in @("$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Budget Buddy.lnk",
                   "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Budget Buddy\Budget Buddy.lnk",
                   "$([Environment]::GetFolderPath('Desktop'))\Budget Buddy.lnk")) {
    if (Test-Path $lnk) { Remove-Item $lnk -Force; Write-Host "  Deleted shortcut $lnk" }
}
Remove-Item "$env:APPDATA\Microsoft\Windows\Start Menu\Programs\Budget Buddy" -Force

# 7. Its settings (pet choice, position)
foreach ($dir in @("$env:APPDATA\com.ahmad3752.budgetbuddy", "$env:LOCALAPPDATA\com.ahmad3752.budgetbuddy")) {
    if (Test-Path $dir) { Remove-Item $dir -Recurse -Force; Write-Host "  Deleted settings in $dir" }
}

Write-Host 'Done. Budget Buddy is removed.'
