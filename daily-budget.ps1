# Daily budget status line for Claude Code (Windows PowerShell 5.1+)
#
# Claude gives you a 5-hour limit and a weekly limit. This adds a third one:
# a DAILY budget = (weekly % still left at the start of today) / (days left until the weekly reset).
# Use a lot on Monday and the remaining days' budgets shrink; use little and they grow.
#
# Shows:  Today ######---- 5.1/8.3%  |  Week 56% resets 5d 3h  |  5h 22%
#
# State is kept in %USERPROFILE%\.claude\daily-budget-state.json
# (override with the DAILY_BUDGET_STATE environment variable).

$ErrorActionPreference = 'SilentlyContinue'
try { [Console]::OutputEncoding = New-Object System.Text.UTF8Encoding $false } catch {}

$E   = [char]27
$GRN = $E + '[32m'
$YEL = $E + '[33m'
$RED = $E + '[31m'
$DIM = $E + '[2m'
$RST = $E + '[0m'
$SEP = '  ' + [char]0x00B7 + '  '
$inv = [Globalization.CultureInfo]::InvariantCulture

function Out-Line([string]$text) { [Console]::Out.WriteLine($text) }
function F1($v) { return ([double]$v).ToString('0.0', $inv) }
function F0($v) { return ([double]$v).ToString('0', $inv) }

function Get-Bar([double]$ratio, [int]$width) {
    $r = [Math]::Min([Math]::Max($ratio, 0.0), 1.0)
    $filled = [int][Math]::Round($r * $width)
    $full  = [string][char]0x2588
    $empty = [string][char]0x2591
    return ($full * $filled) + ($empty * ($width - $filled))
}

function Format-Left([double]$secs) {
    if ($secs -le 0) { return 'now' }
    $d = [Math]::Floor($secs / 86400)
    $h = [Math]::Floor(($secs % 86400) / 3600)
    $m = [Math]::Floor(($secs % 3600) / 60)
    if ($d -ge 1) { return "${d}d ${h}h" }
    if ($h -ge 1) { return "${h}h ${m}m" }
    return "${m}m"
}

try {
    # ---- read Claude Code's JSON from stdin ----
    $raw = ($input | Out-String)
    if (-not $raw -or -not $raw.Trim()) { $raw = [Console]::In.ReadToEnd() }
    $data = $null
    try { $data = $raw | ConvertFrom-Json } catch {}

    $statePath = $env:DAILY_BUDGET_STATE
    if (-not $statePath) {
        $statePath = Join-Path ([Environment]::GetFolderPath('UserProfile')) '.claude\daily-budget-state.json'
    }

    $now      = [DateTimeOffset]::UtcNow.ToUnixTimeSeconds()
    $midnight = ([DateTimeOffset]::new([DateTime]::Today)).ToUnixTimeSeconds()
    $today    = (Get-Date).ToString('yyyy-MM-dd', $inv)

    $week = $null; $resetAt = $null; $five = $null; $fiveReset = $null
    if ($data -and $data.rate_limits) {
        $rl = $data.rate_limits
        if ($rl.seven_day -and ($null -ne $rl.seven_day.used_percentage)) {
            $week    = [double]$rl.seven_day.used_percentage
            $resetAt = [long]$rl.seven_day.resets_at
        }
        if ($rl.five_hour -and ($null -ne $rl.five_hour.used_percentage)) {
            $five      = [double]$rl.five_hour.used_percentage
            $fiveReset = [long]$rl.five_hour.resets_at
        }
    }

    $state = $null
    if (Test-Path $statePath) {
        try { $state = [IO.File]::ReadAllText($statePath) | ConvertFrom-Json } catch { $state = $null }
    }

    # ---- no usage data yet (start of a session, before the first reply) ----
    if ($null -eq $week -or -not $resetAt) {
        if ($state -and $state.date -eq $today -and ($null -ne $state.lastPct)) {
            $allowS = [double]$state.allow
            $usedS  = [double]$state.lastPct - [double]$state.startPct
            Out-Line ($DIM + 'Today ' + (F1 $usedS) + '/' + (F1 $allowS) + '% (last seen)  ' + [char]0x00B7 + '  send a message to refresh' + $RST)
        } else {
            Out-Line ($DIM + 'Daily budget: send a message to load your usage' + $RST)
        }
        exit 0
    }

    # ---- decide where "today" started ----
    # Today's saved start if we have one; otherwise yesterday's last reading, so
    # usage before the first check of the day still counts toward today.
    $start = $week
    $yesterday = (Get-Date).AddDays(-1).ToString('yyyy-MM-dd', $inv)
    if ($state -and ($null -ne $state.startPct)) {
        $sameWeek = [Math]::Abs([long]$state.resetAt - $resetAt) -lt 3600
        if ($sameWeek -and $state.date -eq $today -and $week -ge [double]$state.startPct) {
            $start = [double]$state.startPct
        } elseif ($sameWeek -and $state.date -eq $yesterday -and ($null -ne $state.lastPct) -and $week -ge [double]$state.lastPct) {
            $start = [double]$state.lastPct
        }
    }

    # ---- the math ----
    $daysLeft  = [Math]::Max(1.0, ($resetAt - $midnight) / 86400.0)   # days left incl. today (fractional)
    $allow     = [Math]::Max(0.0, 100.0 - $start) / $daysLeft         # today's budget, in % of the week
    $usedToday = [Math]::Max(0.0, $week - $start)
    if ($allow -gt 0) { $ratio = $usedToday / $allow } else { $ratio = 1.0 }
    $afterToday = [Math]::Max(0.0, 100.0 - $week) / [Math]::Max(1.0, $daysLeft - 1.0)

    # ---- save state ----
    $newState = [ordered]@{
        date     = $today
        resetAt  = $resetAt
        startPct = $start
        lastPct  = $week
        allow    = [Math]::Round($allow, 2)
        updated  = $now
    }
    try { [IO.File]::WriteAllText($statePath, ($newState | ConvertTo-Json -Compress)) } catch {}

    # ---- draw ----
    if ($ratio -ge 1.0)      { $col = $RED }
    elseif ($ratio -ge 0.75) { $col = $YEL }
    else                     { $col = $GRN }

    $line = 'Today ' + $col + (Get-Bar $ratio 10) + ' ' + (F1 $usedToday) + '/' + (F1 $allow) + '%' + $RST
    if ($ratio -ge 1.0) { $line += ' ' + $RED + 'OVER' + $RST }
    if ($ratio -ge 0.75 -and $daysLeft -gt 1.0) {
        $line += ' ' + $DIM + '(then ' + (F1 $afterToday) + '%/day)' + $RST
    }
    $line += $SEP + 'Week ' + (F0 $week) + '% ' + $DIM + 'resets ' + (Format-Left ($resetAt - $now)) + $RST
    if ($null -ne $five) {
        $fcol = $RST
        if ($five -ge 90) { $fcol = $RED } elseif ($five -ge 70) { $fcol = $YEL }
        $line += $SEP + '5h ' + $fcol + (F0 $five) + '%' + $RST
    }
    Out-Line $line
    exit 0
}
catch {
    Out-Line 'Daily budget: error'
    exit 0
}
