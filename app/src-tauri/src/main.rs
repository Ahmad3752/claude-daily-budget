// Budget Buddy: a desktop pet that shows how much of today's Claude budget is left.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod usage;

use chrono::Local;
use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Mutex, time::{Duration, Instant}};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition, WebviewWindow, Wry,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};
use usage::Front;

const POLL_SECS: u64 = 60;
const FRONT_MS: u64 = 400;
const CLAUDE_CHECK_EVERY: u32 = 10; // x FRONT_MS
const EYES_MS: u64 = 50;
const SHOW_GRACE_SECS: u64 = 8;
const PETS: [&str; 3] = ["cat", "plant", "candle"];
const MODES: [(&str, &str); 3] = [
    ("focus", "Show on Claude windows only"),
    ("running", "Show while Claude is running"),
    ("always", "Always show"),
];

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Settings {
    pet: String,
    /// "focus", "running" or "always".
    mode: String,
    placed: bool,
    /// Date (YYYY-MM-DD) the buddy was hidden with the x. Hidden for the rest of that day.
    hidden_on: String,
    /// Little sound effects when you poke it.
    sound: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { pet: "cat".into(), mode: "focus".into(), placed: false, hidden_on: String::new(), sound: true }
    }
}

#[derive(Default)]
struct AppState {
    settings: Mutex<Settings>,
    status: Mutex<usage::Status>,
    shown: Mutex<bool>,
    claude_running: Mutex<bool>,
    /// After you ask to see the buddy, keep it up for a moment whatever is in front.
    force_until: Mutex<Option<Instant>>,
    pet_items: Mutex<Vec<(String, CheckMenuItem<Wry>)>>,
    mode_items: Mutex<Vec<(String, CheckMenuItem<Wry>)>>,
}

fn today() -> String {
    Local::now().format("%Y-%m-%d").to_string()
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

fn load_settings(app: &AppHandle) -> Settings {
    let mut s: Settings = settings_path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default();
    if !PETS.contains(&s.pet.as_str()) {
        s.pet = "cat".into();
    }
    if !MODES.iter().any(|(m, _)| *m == s.mode) {
        s.mode = "focus".into();
    }
    s
}

fn save_settings(app: &AppHandle, s: &Settings) {
    if let Some(p) = settings_path(app) {
        if let Some(dir) = p.parent() {
            let _ = fs::create_dir_all(dir);
        }
        if let Ok(json) = serde_json::to_string_pretty(s) {
            let _ = fs::write(p, json);
        }
    }
}

fn update_settings(app: &AppHandle, f: impl FnOnce(&mut Settings)) -> Settings {
    let st = app.state::<AppState>();
    let s = {
        let mut s = st.settings.lock().unwrap();
        f(&mut s);
        s.clone()
    };
    save_settings(app, &s);
    s
}

fn current_status(app: &AppHandle) -> usage::Status {
    let st = app.state::<AppState>();
    let mut s = st.status.lock().unwrap().clone();
    let set = st.settings.lock().unwrap();
    s.pet = set.pet.clone();
    s.sound = set.sound;
    s
}

fn push_status(app: &AppHandle) {
    let s = current_status(app);
    if let Some(tray) = app.tray_by_id("tray") {
        let tip = if s.ok {
            format!(
                "Budget Buddy: {}% energy\nToday {:.1} / {:.1}% of week",
                (s.energy * 100.0).round(),
                s.used_today,
                s.allow
            )
        } else {
            "Budget Buddy: no usage yet".to_string()
        };
        let _ = tray.set_tooltip(Some(tip));
    }
    let _ = app.emit("status", s);
}

fn spawn_refresh(app: &AppHandle) {
    let h = app.clone();
    tauri::async_runtime::spawn(async move {
        let s = usage::refresh().await;
        *h.state::<AppState>().status.lock().unwrap() = s;
        push_status(&h);
    });
}

/// Show or hide without taking focus away from the window you're working in.
fn native_show(w: &WebviewWindow, show: bool) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{ShowWindow, SW_HIDE, SW_SHOWNOACTIVATE};
        if let Ok(h) = w.hwnd() {
            unsafe {
                ShowWindow(h.0 as _, if show { SW_SHOWNOACTIVATE } else { SW_HIDE });
            }
            return;
        }
    }
    let _ = if show { w.show() } else { w.hide() };
}

/// Is the window really on screen? Asks Windows, so the answer can't drift
/// from what the user sees.
fn really_visible(w: &WebviewWindow, cached: bool) -> bool {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::IsWindowVisible;
        if let Ok(h) = w.hwnd() {
            return unsafe { IsWindowVisible(h.0 as _) } != 0;
        }
    }
    let _ = w;
    cached
}

fn set_shown(app: &AppHandle, show: bool) {
    let st = app.state::<AppState>();
    let mut shown = st.shown.lock().unwrap();
    if let Some(w) = app.get_webview_window("main") {
        if really_visible(&w, *shown) != show {
            native_show(&w, show);
        }
        *shown = show;
    }
}

/// Let clicks fall through the window (or not). Done straight through Windows:
/// the window library would also re-hide the buddy, because it doesn't know we
/// showed it ourselves.
fn native_click_through(w: &WebviewWindow, on: bool) {
    #[cfg(windows)]
    {
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            GetWindowLongPtrW, SetWindowLongPtrW, GWL_EXSTYLE, WS_EX_LAYERED, WS_EX_TRANSPARENT,
        };
        if let Ok(h) = w.hwnd() {
            unsafe {
                let hwnd = h.0 as _;
                let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
                let bits = (WS_EX_TRANSPARENT | WS_EX_LAYERED) as isize;
                let new = if on { ex | bits } else { ex & !bits };
                if new != ex {
                    SetWindowLongPtrW(hwnd, GWL_EXSTYLE, new);
                }
            }
            return;
        }
    }
    let _ = w.set_ignore_cursor_events(on);
}

fn is_hidden_today(app: &AppHandle) -> bool {
    app.state::<AppState>().settings.lock().unwrap().hidden_on == today()
}

fn decide(app: &AppHandle) {
    if is_hidden_today(app) {
        set_shown(app, false);
        return;
    }
    let st = app.state::<AppState>();
    if let Some(until) = *st.force_until.lock().unwrap() {
        if Instant::now() < until {
            set_shown(app, true);
            return;
        }
    }
    let mode = st.settings.lock().unwrap().mode.clone();
    let running = *st.claude_running.lock().unwrap();
    let show = match mode.as_str() {
        "always" => true,
        "running" => running,
        _ => match usage::classify(usage::foreground_app(), std::process::id()) {
            Front::Claude => true,
            Front::Host => running,
            Front::Own => return, // you're dragging or clicking it: leave it be
            Front::Unknown => {
                if cfg!(windows) {
                    return;
                } else {
                    running
                }
            }
            Front::Other => false,
        },
    };
    set_shown(app, show);
}

/// Bring the buddy back (tray click, Start menu, or opening the .exe again).
fn bring_back(app: &AppHandle) {
    update_settings(app, |s| s.hidden_on.clear());
    *app.state::<AppState>().force_until.lock().unwrap() = Some(Instant::now() + Duration::from_secs(SHOW_GRACE_SECS));
    set_shown(app, true);
}

#[tauri::command]
fn get_status(app: AppHandle) -> usage::Status {
    current_status(&app)
}

#[tauri::command]
fn hide_widget(app: AppHandle) {
    let t = today();
    update_settings(&app, |s| s.hidden_on = t);
    set_shown(&app, false);
}

#[tauri::command]
fn refresh_now(app: AppHandle) {
    spawn_refresh(&app);
}

fn apply_pet(app: &AppHandle, pet: &str) {
    if !PETS.contains(&pet) {
        return;
    }
    update_settings(app, |s| s.pet = pet.to_string());
    for (id, item) in app.state::<AppState>().pet_items.lock().unwrap().iter() {
        let _ = item.set_checked(id == pet);
    }
    push_status(app);
}

#[tauri::command]
fn set_pet(app: AppHandle, pet: String) {
    apply_pet(&app, &pet);
}

/// Let clicks on the window's empty, see-through parts fall through to the app below.
#[tauri::command]
fn set_click_through(app: AppHandle, on: bool) {
    if let Some(w) = app.get_webview_window("main") {
        native_click_through(&w, on);
    }
}

fn apply_mode(app: &AppHandle, mode: &str) {
    update_settings(app, |s| s.mode = mode.to_string());
    for (id, item) in app.state::<AppState>().mode_items.lock().unwrap().iter() {
        let _ = item.set_checked(id == mode);
    }
    decide(app);
}

fn place_bottom_right(app: &AppHandle) {
    if let Some(w) = app.get_webview_window("main") {
        if let (Ok(Some(m)), Ok(size)) = (w.primary_monitor(), w.outer_size()) {
            let (ms, mp) = (m.size(), m.position());
            let x = mp.x + ms.width as i32 - size.width as i32 - 24;
            let y = mp.y + ms.height as i32 - size.height as i32 - 64;
            let _ = w.set_position(PhysicalPosition::new(x, y));
        }
    }
}

fn main() {
    tauri::Builder::default()
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| bring_back(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(tauri_plugin_window_state::StateFlags::POSITION)
                .build(),
        )
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![get_status, hide_widget, refresh_now, set_pet, set_click_through])
        .setup(|app| {
            let handle = app.handle().clone();
            let mut settings = load_settings(&handle);

            // First run: start with Windows and sit in the bottom-right corner.
            if !settings.placed {
                let _ = handle.autolaunch().enable();
                place_bottom_right(&handle);
                settings.placed = true;
                save_settings(&handle, &settings);
            }
            *app.state::<AppState>().settings.lock().unwrap() = settings.clone();

            // Tray menu
            let show_i = MenuItem::with_id(app, "show", "Show buddy", true, None::<&str>)?;
            let hide_i = MenuItem::with_id(app, "hide", "Hide for today", true, None::<&str>)?;
            let mut pet_items = Vec::new();
            for (id, label) in [("cat", "Cat"), ("plant", "Plant"), ("candle", "Candle")] {
                let item = CheckMenuItem::with_id(app, format!("pet:{id}"), label, true, settings.pet == id, None::<&str>)?;
                pet_items.push((id.to_string(), item));
            }
            let mut mode_items = Vec::new();
            for (id, label) in MODES {
                let item = CheckMenuItem::with_id(app, format!("mode:{id}"), label, true, settings.mode == id, None::<&str>)?;
                mode_items.push((id.to_string(), item));
            }
            let sound_i = CheckMenuItem::with_id(app, "sound", "Sounds when poked", true, settings.sound, None::<&str>)?;
            let auto_on = handle.autolaunch().is_enabled().unwrap_or(false);
            let auto_i = CheckMenuItem::with_id(app, "auto", "Start with Windows", true, auto_on, None::<&str>)?;
            let refresh_i = MenuItem::with_id(app, "refresh", "Refresh now", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let seps = [
                PredefinedMenuItem::separator(app)?,
                PredefinedMenuItem::separator(app)?,
                PredefinedMenuItem::separator(app)?,
            ];

            let menu = Menu::new(app)?;
            menu.append_items(&[&show_i, &hide_i, &seps[0]])?;
            for (_, item) in &pet_items {
                menu.append(item)?;
            }
            menu.append(&seps[1])?;
            for (_, item) in &mode_items {
                menu.append(item)?;
            }
            menu.append_items(&[&sound_i, &auto_i, &seps[2], &refresh_i, &quit_i])?;

            *app.state::<AppState>().pet_items.lock().unwrap() = pet_items;
            *app.state::<AppState>().mode_items.lock().unwrap() = mode_items;

            let auto_c = auto_i.clone();
            let sound_c = sound_i.clone();
            let mut tray = TrayIconBuilder::with_id("tray")
                .tooltip("Budget Buddy")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| {
                    let id = event.id().as_ref().to_string();
                    if let Some(pet) = id.strip_prefix("pet:") {
                        apply_pet(app, pet);
                    } else if let Some(mode) = id.strip_prefix("mode:") {
                        apply_mode(app, mode);
                    } else {
                        match id.as_str() {
                            "show" => bring_back(app),
                            "hide" => hide_widget(app.clone()),
                            "auto" => {
                                let on = auto_c.is_checked().unwrap_or(false);
                                let _ = if on { app.autolaunch().enable() } else { app.autolaunch().disable() };
                            }
                            "sound" => {
                                let on = sound_c.is_checked().unwrap_or(true);
                                update_settings(app, |s| s.sound = on);
                                push_status(app);
                            }
                            "refresh" => spawn_refresh(app),
                            "quit" => app.exit(0),
                            _ => {}
                        }
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        if *app.state::<AppState>().shown.lock().unwrap() {
                            hide_widget(app.clone());
                        } else {
                            bring_back(app);
                        }
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            // Read usage every minute, even while the buddy is hidden.
            let h = handle.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    let s = usage::refresh().await;
                    *h.state::<AppState>().status.lock().unwrap() = s;
                    push_status(&h);
                    tokio::time::sleep(Duration::from_secs(POLL_SECS)).await;
                }
            });

            // Show the buddy only where it belongs.
            let h2 = handle.clone();
            std::thread::spawn(move || {
                let mut tick: u32 = 0;
                loop {
                    if tick % CLAUDE_CHECK_EVERY == 0 {
                        let running = usage::claude_running();
                        *h2.state::<AppState>().claude_running.lock().unwrap() = running;
                    }
                    decide(&h2);
                    tick = tick.wrapping_add(1);
                    std::thread::sleep(Duration::from_millis(FRONT_MS));
                }
            });

            // Tell the pet whether the screen behind it is light or dark, so its bar stays readable.
            let h4 = handle.clone();
            std::thread::spawn(move || {
                let mut last: Option<bool> = None;
                loop {
                    std::thread::sleep(Duration::from_millis(1500));
                    if !*h4.state::<AppState>().shown.lock().unwrap() {
                        continue;
                    }
                    let Some(w) = h4.get_webview_window("main") else { continue };
                    let (Ok(pos), Ok(size)) = (w.outer_position(), w.outer_size()) else { continue };
                    if let Some(lum) = usage::backdrop_brightness(pos.x, pos.y, size.width as i32, size.height as i32) {
                        let light = lum > 0.5;
                        if last != Some(light) {
                            last = Some(light);
                            let _ = w.emit("backdrop", light);
                        }
                    }
                }
            });

            // Tell the pet where the mouse is, so its eyes can follow it.
            let h3 = handle.clone();
            std::thread::spawn(move || {
                let mut last = (f64::NAN, f64::NAN);
                loop {
                    std::thread::sleep(Duration::from_millis(EYES_MS));
                    if !*h3.state::<AppState>().shown.lock().unwrap() {
                        continue;
                    }
                    let (Some(w), Ok(c)) = (h3.get_webview_window("main"), h3.cursor_position()) else { continue };
                    let (Ok(pos), Ok(scale)) = (w.outer_position(), w.scale_factor()) else { continue };
                    let x = (c.x - pos.x as f64) / scale;
                    let y = (c.y - pos.y as f64) / scale;
                    if (x - last.0).abs() > 0.5 || (y - last.1).abs() > 0.5 || last.0.is_nan() {
                        last = (x, y);
                        let _ = w.emit("cursor", (x, y));
                    }
                }
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Budget Buddy");
}
