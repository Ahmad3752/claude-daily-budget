//! Reads Claude usage and turns it into today's budget.
//!
//! Usage comes from the same endpoint community tools use for Claude Code's
//! `/usage` numbers (undocumented, so it may change). If that fails, we fall
//! back to the numbers the PowerShell status line last saved.
//!
//! "Start of today" is shared with the status line through
//! `~/.claude/daily-budget-state.json`, so both always show the same budget.

use chrono::{DateTime, Local, TimeZone};
use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::{fs, path::PathBuf, time::Duration};

const USAGE_URL: &str = "https://api.anthropic.com/api/oauth/usage";

#[derive(Serialize, Clone, Default, Debug)]
pub struct Status {
    /// We have numbers to show.
    pub ok: bool,
    /// Numbers come from the status line's last save, not a live read.
    pub stale: bool,
    pub message: String,
    /// Weekly % used (0-100).
    pub week: f64,
    /// Weekly % used at the start of today.
    pub start: f64,
    pub used_today: f64,
    /// Today's budget, in % of the week.
    pub allow: f64,
    /// 1.0 = full, 0.0 = today's budget used up.
    pub energy: f64,
    /// Budget per remaining day if you stop now.
    pub after: f64,
    pub days_left: f64,
    /// Unix seconds when the weekly limit resets.
    pub reset_at: i64,
    /// 5-hour window % used, when known.
    pub five: Option<f64>,
    /// Unix seconds of the numbers' last update.
    pub updated: i64,
    /// "cat" or "plant" (filled in by the app).
    pub pet: String,
}

/// Same shape the PowerShell status line writes.
#[derive(Serialize, Deserialize, Default, Clone, Debug)]
#[serde(rename_all = "camelCase", default)]
pub struct DayState {
    pub date: String,
    pub reset_at: i64,
    pub start_pct: f64,
    pub last_pct: f64,
    pub allow: f64,
    pub updated: i64,
}

pub fn claude_dir() -> PathBuf {
    if let Ok(d) = std::env::var("CLAUDE_CONFIG_DIR") {
        if !d.trim().is_empty() {
            return PathBuf::from(d);
        }
    }
    dirs::home_dir().unwrap_or_default().join(".claude")
}

fn state_path() -> PathBuf {
    if let Ok(p) = std::env::var("DAILY_BUDGET_STATE") {
        if !p.trim().is_empty() {
            return PathBuf::from(p);
        }
    }
    claude_dir().join("daily-budget-state.json")
}

pub fn load_state() -> Option<DayState> {
    let txt = fs::read_to_string(state_path()).ok()?;
    serde_json::from_str(txt.trim_start_matches('\u{feff}')).ok()
}

fn save_state(s: &DayState) {
    if let Ok(json) = serde_json::to_string(s) {
        let path = state_path();
        let tmp = path.with_extension("json.tmp");
        if fs::write(&tmp, json).is_ok() {
            let _ = fs::rename(&tmp, &path);
        }
    }
}

fn now_secs() -> i64 {
    Local::now().timestamp()
}

fn read_token() -> Result<String, String> {
    let path = claude_dir().join(".credentials.json");
    let txt = fs::read_to_string(&path).map_err(|_| {
        "Sign in to Claude Code once (run `claude` in a terminal) so I can read your usage.".to_string()
    })?;
    let v: Value = serde_json::from_str(&txt).map_err(|_| "Couldn't read your Claude login file.".to_string())?;
    let o = &v["claudeAiOauth"];
    let token = o["accessToken"]
        .as_str()
        .ok_or_else(|| "No Claude login found. Run `claude` once and sign in.".to_string())?;
    if let Some(exp_ms) = o["expiresAt"].as_i64() {
        if exp_ms > 0 && exp_ms / 1000 < now_secs() {
            return Err("Your Claude Code login needs a refresh. Open Claude Code once.".to_string());
        }
    }
    Ok(token.to_string())
}

/// Returns (weekly %, weekly reset unix secs, 5-hour %).
pub async fn fetch_live() -> Result<(f64, i64, Option<f64>), String> {
    let token = read_token()?;
    let client = reqwest::Client::builder()
        .timeout(Duration::from_secs(15))
        .build()
        .map_err(|e| e.to_string())?;
    let resp = client
        .get(USAGE_URL)
        .bearer_auth(token)
        .header("anthropic-beta", "oauth-2025-04-20")
        .header("User-Agent", concat!("budget-buddy/", env!("CARGO_PKG_VERSION")))
        .send()
        .await
        .map_err(|_| "Can't reach Claude right now (offline?).".to_string())?;
    let code = resp.status();
    if !code.is_success() {
        return Err(format!("Claude said no to the usage check ({}).", code.as_u16()));
    }
    let v: Value = resp.json().await.map_err(|_| "Unexpected reply from Claude.".to_string())?;
    parse_usage(&v)
}

pub fn parse_usage(v: &Value) -> Result<(f64, i64, Option<f64>), String> {
    let sd = &v["seven_day"];
    let week = sd["utilization"]
        .as_f64()
        .ok_or_else(|| "No weekly usage in Claude's reply.".to_string())?;
    let reset = parse_time(&sd["resets_at"]).ok_or_else(|| "No weekly reset time in Claude's reply.".to_string())?;
    let five = v["five_hour"]["utilization"].as_f64();
    Ok((week, reset, five))
}

fn parse_time(v: &Value) -> Option<i64> {
    if let Some(n) = v.as_i64() {
        return Some(n);
    }
    v.as_str()
        .and_then(|s| DateTime::parse_from_rfc3339(s).ok())
        .map(|d| d.timestamp())
}

fn local_midnight(now: DateTime<Local>) -> i64 {
    now.date_naive()
        .and_hms_opt(0, 0, 0)
        .and_then(|naive| Local.from_local_datetime(&naive).earliest())
        .map(|d| d.timestamp())
        .unwrap_or_else(|| now.timestamp())
}

/// The budget math, identical to daily-budget.ps1.
pub fn compute(
    week: f64,
    reset_at: i64,
    five: Option<f64>,
    prev: Option<&DayState>,
    now: DateTime<Local>,
) -> (Status, DayState) {
    let today = now.format("%Y-%m-%d").to_string();
    let yesterday = (now.date_naive() - chrono::Days::new(1)).format("%Y-%m-%d").to_string();
    let midnight = local_midnight(now);

    // Where did today start? Today's saved start if we have one. Otherwise the
    // last reading from yesterday, so usage before the first check of the day
    // (app closed, PC asleep) still counts toward today instead of vanishing.
    let mut start = week;
    if let Some(p) = prev {
        let same_week = (p.reset_at - reset_at).abs() < 3600;
        if same_week && p.date == today && week >= p.start_pct {
            start = p.start_pct;
        } else if same_week && p.date == yesterday && week >= p.last_pct {
            start = p.last_pct;
        }
    }

    let days_left = ((reset_at - midnight) as f64 / 86400.0).max(1.0);
    let allow = (100.0 - start).max(0.0) / days_left;
    let used = (week - start).max(0.0);
    let energy = if allow > 0.0 { (1.0 - used / allow).clamp(0.0, 1.0) } else { 0.0 };
    let after = (100.0 - week).max(0.0) / (days_left - 1.0).max(1.0);

    let status = Status {
        ok: true,
        week,
        start,
        used_today: used,
        allow,
        energy,
        after,
        days_left,
        reset_at,
        five,
        updated: now.timestamp(),
        ..Default::default()
    };
    let state = DayState {
        date: today,
        reset_at,
        start_pct: start,
        last_pct: week,
        allow: (allow * 100.0).round() / 100.0,
        updated: now.timestamp(),
    };
    (status, state)
}

/// Live read if possible, otherwise the status line's last numbers.
pub async fn refresh() -> Status {
    let prev = load_state();
    let now = Local::now();
    match fetch_live().await {
        Ok((week, reset, five)) => {
            let (status, state) = compute(week, reset, five, prev.as_ref(), now);
            save_state(&state);
            status
        }
        Err(err) => match prev {
            Some(p) if p.reset_at > now.timestamp() => {
                let (mut status, _) = compute(p.last_pct, p.reset_at, None, Some(&p), now);
                status.stale = true;
                status.updated = p.updated;
                status.message = err;
                status
            }
            _ => Status { ok: false, message: err, ..Default::default() },
        },
    }
}

/// Is any Claude app running? The Claude desktop app, the `claude` terminal
/// app and Claude in VS Code all run a process named claude.exe on Windows.
pub fn claude_running() -> bool {
    #[cfg(windows)]
    {
        use std::os::windows::process::CommandExt;
        const CREATE_NO_WINDOW: u32 = 0x0800_0000;
        match std::process::Command::new("tasklist")
            .args(["/FI", "IMAGENAME eq claude.exe", "/FO", "CSV", "/NH"])
            .creation_flags(CREATE_NO_WINDOW)
            .output()
        {
            Ok(out) => String::from_utf8_lossy(&out.stdout).to_lowercase().contains("claude.exe"),
            Err(_) => true,
        }
    }
    #[cfg(not(windows))]
    {
        std::process::Command::new("pgrep")
            .args(["-x", "-i", "claude"])
            .output()
            .map(|o| o.status.success())
            .unwrap_or(true)
    }
}

/// Process name (lowercase, like "claude.exe") and id of the window in front.
#[cfg(windows)]
pub fn foreground_app() -> Option<(u32, String)> {
    use windows_sys::Win32::{
        Foundation::CloseHandle,
        System::Threading::{OpenProcess, QueryFullProcessImageNameW, PROCESS_QUERY_LIMITED_INFORMATION},
        UI::WindowsAndMessaging::{GetForegroundWindow, GetWindowThreadProcessId},
    };
    unsafe {
        let hwnd = GetForegroundWindow();
        if hwnd.is_null() {
            return None;
        }
        let mut pid: u32 = 0;
        GetWindowThreadProcessId(hwnd, &mut pid);
        if pid == 0 {
            return None;
        }
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if handle.is_null() {
            return Some((pid, String::new()));
        }
        let mut buf = [0u16; 1024];
        let mut len = buf.len() as u32;
        let ok = QueryFullProcessImageNameW(handle, 0, buf.as_mut_ptr(), &mut len);
        CloseHandle(handle);
        if ok == 0 {
            return Some((pid, String::new()));
        }
        let path = String::from_utf16_lossy(&buf[..len as usize]);
        let name = path.rsplit(['\\', '/']).next().unwrap_or("").to_lowercase();
        Some((pid, name))
    }
}

#[cfg(not(windows))]
pub fn foreground_app() -> Option<(u32, String)> {
    None
}

const TERMINALS: &[&str] = &[
    "windowsterminal.exe", "cmd.exe", "powershell.exe", "pwsh.exe", "conhost.exe", "openconsole.exe",
    "wezterm-gui.exe", "alacritty.exe", "mintty.exe", "hyper.exe", "tabby.exe", "warp.exe", "bash.exe",
];
const EDITORS: &[&str] = &["code.exe", "code - insiders.exe", "cursor.exe", "windsurf.exe"];

/// What's in front, as far as the buddy cares.
#[derive(Debug, PartialEq)]
pub enum Front {
    /// The buddy itself (being dragged or clicked).
    Own,
    /// The Claude desktop app.
    Claude,
    /// A terminal or VS Code, which may be running Claude Code.
    Host,
    Other,
    Unknown,
}

pub fn classify(front: Option<(u32, String)>, own_pid: u32) -> Front {
    match front {
        None => Front::Unknown,
        Some((pid, _)) if pid == own_pid => Front::Own,
        Some((_, name)) if name.is_empty() => Front::Unknown,
        Some((_, name)) if name == "claude.exe" => Front::Claude,
        Some((_, name)) if TERMINALS.contains(&name.as_str()) || EDITORS.contains(&name.as_str()) => Front::Host,
        Some(_) => Front::Other,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn at(day: u32, hour: u32) -> DateTime<Local> {
        Local.with_ymd_and_hms(2026, 12, 14 + day, hour, 0, 0).unwrap() // Monday 14 Dec 2026
    }

    #[test]
    fn heavy_monday_shrinks_later_days() {
        let reset = at(7, 9).timestamp(); // next Monday 09:00
        let (s0, st0) = compute(0.0, reset, None, None, at(0, 9));
        assert!((s0.allow - 100.0 / 7.375).abs() < 0.01);
        let (s1, st1) = compute(50.0, reset, None, Some(&st0), at(0, 22));
        assert_eq!(s1.start, 0.0);
        assert!(s1.energy == 0.0, "50% on day one is over budget");
        let (tue, _) = compute(50.0, reset, None, Some(&st1), at(1, 9));
        assert_eq!(tue.start, 50.0, "new day starts from yesterday's total");
        assert!(tue.allow < 100.0 / 7.0);
        assert!((tue.energy - 1.0).abs() < 1e-9);
    }

    #[test]
    fn usage_before_first_check_still_counts() {
        let reset = at(7, 9).timestamp();
        // Last reading Monday evening: 40% of the week used.
        let (_, mon) = compute(40.0, reset, None, None, at(0, 18));
        // App wasn't running Tuesday morning; first check at 18:00 sees 52%.
        let (tue, _) = compute(52.0, reset, None, Some(&mon), at(1, 18));
        assert_eq!(tue.start, 40.0, "Tuesday starts from Monday's last reading");
        assert_eq!(tue.used_today, 12.0, "the day's usage is not reset to zero");
        // Days-old state is not used as today's start.
        let (fri, _) = compute(60.0, reset, None, Some(&mon), at(4, 18));
        assert_eq!(fri.start, 60.0);
    }

    #[test]
    fn classifies_front_window() {
        let f = |n: &str| classify(Some((10, n.to_string())), 99);
        assert_eq!(f("claude.exe"), Front::Claude);
        assert_eq!(f("windowsterminal.exe"), Front::Host);
        assert_eq!(f("code.exe"), Front::Host);
        assert_eq!(f("explorer.exe"), Front::Other);
        assert_eq!(classify(Some((99, "budget-buddy.exe".into())), 99), Front::Own);
        assert_eq!(classify(None, 99), Front::Unknown);
    }

    #[test]
    fn new_week_resets_start() {
        let old_reset = at(0, 9).timestamp();
        let (_, st) = compute(80.0, old_reset, None, None, at(0, 8));
        let new_reset = at(7, 9).timestamp();
        let (s, _) = compute(2.0, new_reset, None, Some(&st), at(0, 10));
        assert_eq!(s.start, 2.0);
    }

    #[test]
    fn reads_powershell_state_and_api_reply() {
        let ps = r#"{"date":"2026-12-14","resetAt":1797840000,"startPct":24,"lastPct":30.5,"allow":15.2,"updated":1797129280}"#;
        let st: DayState = serde_json::from_str(ps).unwrap();
        assert_eq!(st.start_pct, 24.0);
        assert_eq!(st.reset_at, 1797840000);
        let reply = json!({"five_hour":{"utilization":22.0,"resets_at":"2026-12-14T12:00:00+00:00"},
                           "seven_day":{"utilization":41.5,"resets_at":"2026-12-21T04:00:00.123456+00:00"}});
        let (w, r, f) = parse_usage(&reply).unwrap();
        assert_eq!(w, 41.5);
        assert_eq!(f, Some(22.0));
        assert_eq!(r, 1797825600);
    }
}
