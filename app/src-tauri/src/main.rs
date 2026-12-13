// Budget Buddy: a desktop cat that shows how much of today's Claude budget is left.
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod usage;

use serde::{Deserialize, Serialize};
use std::{fs, path::PathBuf, sync::Mutex, time::Duration};
use tauri::{
    menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem},
    tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent},
    AppHandle, Emitter, Manager, PhysicalPosition,
};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

const POLL_SECS: u64 = 60;
const WATCH_SECS: u64 = 4;

#[derive(Serialize, Deserialize, Clone)]
#[serde(default)]
struct Settings {
    pet: String,
    only_with_claude: bool,
    placed: bool,
}

impl Default for Settings {
    fn default() -> Self {
        Self { pet: "cat".into(), only_with_claude: true, placed: false }
    }
}

#[derive(Default)]
struct AppState {
    settings: Mutex<Settings>,
    status: Mutex<usage::Status>,
    hidden_by_user: Mutex<bool>,
    claude_was_running: Mutex<bool>,
}

fn settings_path(app: &AppHandle) -> Option<PathBuf> {
    app.path().app_config_dir().ok().map(|d| d.join("settings.json"))
}

fn load_settings(app: &AppHandle) -> Settings {
    settings_path(app)
        .and_then(|p| fs::read_to_string(p).ok())
        .and_then(|t| serde_json::from_str(&t).ok())
        .unwrap_or_default()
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

fn current_status(app: &AppHandle) -> usage::Status {
    let st = app.state::<AppState>();
    let mut s = st.status.lock().unwrap().clone();
    s.pet = st.settings.lock().unwrap().pet.clone();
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

fn set_visible(app: &AppHandle, show: bool) {
    if let Some(w) = app.get_webview_window("main") {
        let vis = w.is_visible().unwrap_or(false);
        if show && !vis {
            let _ = w.show();
        } else if !show && vis {
            let _ = w.hide();
        }
    }
}

fn update_visibility(app: &AppHandle) {
    let st = app.state::<AppState>();
    let only = st.settings.lock().unwrap().only_with_claude;
    let running = if only { usage::claude_running() } else { true };
    {
        let mut was = st.claude_was_running.lock().unwrap();
        if running && !*was {
            // Claude just opened: bring the buddy back even if it was hidden last time.
            *st.hidden_by_user.lock().unwrap() = false;
        }
        *was = running;
    }
    let hidden = *st.hidden_by_user.lock().unwrap();
    set_visible(app, !hidden && running);
}

fn show_now(app: &AppHandle) {
    *app.state::<AppState>().hidden_by_user.lock().unwrap() = false;
    set_visible(app, true);
}

#[tauri::command]
fn get_status(app: AppHandle) -> usage::Status {
    current_status(&app)
}

#[tauri::command]
fn hide_widget(app: AppHandle) {
    *app.state::<AppState>().hidden_by_user.lock().unwrap() = true;
    set_visible(&app, false);
}

#[tauri::command]
fn refresh_now(app: AppHandle) {
    spawn_refresh(&app);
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
        .plugin(tauri_plugin_single_instance::init(|app, _args, _cwd| show_now(app)))
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, None))
        .plugin(
            tauri_plugin_window_state::Builder::default()
                .with_state_flags(tauri_plugin_window_state::StateFlags::POSITION)
                .build(),
        )
        .manage(AppState::default())
        .invoke_handler(tauri::generate_handler![get_status, hide_widget, refresh_now])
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
            let hide_i = MenuItem::with_id(app, "hide", "Hide buddy", true, None::<&str>)?;
            let cat_i = CheckMenuItem::with_id(app, "cat", "Cat", true, settings.pet == "cat", None::<&str>)?;
            let plant_i = CheckMenuItem::with_id(app, "plant", "Plant", true, settings.pet == "plant", None::<&str>)?;
            let only_i = CheckMenuItem::with_id(
                app,
                "only",
                "Only show while Claude is open",
                true,
                settings.only_with_claude,
                None::<&str>,
            )?;
            let auto_on = handle.autolaunch().is_enabled().unwrap_or(false);
            let auto_i = CheckMenuItem::with_id(app, "auto", "Start with Windows", true, auto_on, None::<&str>)?;
            let refresh_i = MenuItem::with_id(app, "refresh", "Refresh now", true, None::<&str>)?;
            let quit_i = MenuItem::with_id(app, "quit", "Quit", true, None::<&str>)?;
            let sep1 = PredefinedMenuItem::separator(app)?;
            let sep2 = PredefinedMenuItem::separator(app)?;
            let sep3 = PredefinedMenuItem::separator(app)?;
            let menu = Menu::with_items(
                app,
                &[&show_i, &hide_i, &sep1, &cat_i, &plant_i, &sep2, &only_i, &auto_i, &sep3, &refresh_i, &quit_i],
            )?;

            let (cat_c, plant_c, only_c, auto_c) = (cat_i.clone(), plant_i.clone(), only_i.clone(), auto_i.clone());
            let mut tray = TrayIconBuilder::with_id("tray")
                .tooltip("Budget Buddy")
                .menu(&menu)
                .show_menu_on_left_click(false)
                .on_menu_event(move |app, event| {
                    let st = app.state::<AppState>();
                    match event.id().as_ref() {
                        "show" => show_now(app),
                        "hide" => hide_widget(app.clone()),
                        "cat" | "plant" => {
                            let pet = event.id().as_ref().to_string();
                            let _ = cat_c.set_checked(pet == "cat");
                            let _ = plant_c.set_checked(pet == "plant");
                            let s = {
                                let mut s = st.settings.lock().unwrap();
                                s.pet = pet;
                                s.clone()
                            };
                            save_settings(app, &s);
                            push_status(app);
                        }
                        "only" => {
                            let on = only_c.is_checked().unwrap_or(true);
                            let s = {
                                let mut s = st.settings.lock().unwrap();
                                s.only_with_claude = on;
                                s.clone()
                            };
                            save_settings(app, &s);
                            update_visibility(app);
                        }
                        "auto" => {
                            let on = auto_c.is_checked().unwrap_or(false);
                            let _ = if on { app.autolaunch().enable() } else { app.autolaunch().disable() };
                        }
                        "refresh" => spawn_refresh(app),
                        "quit" => app.exit(0),
                        _ => {}
                    }
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click { button: MouseButton::Left, button_state: MouseButtonState::Up, .. } = event {
                        let app = tray.app_handle();
                        let visible = app
                            .get_webview_window("main")
                            .and_then(|w| w.is_visible().ok())
                            .unwrap_or(false);
                        if visible {
                            hide_widget(app.clone());
                        } else {
                            show_now(app);
                        }
                    }
                });
            if let Some(icon) = app.default_window_icon() {
                tray = tray.icon(icon.clone());
            }
            tray.build(app)?;

            // Read usage every minute.
            let h = handle.clone();
            tauri::async_runtime::spawn(async move {
                loop {
                    let s = usage::refresh().await;
                    *h.state::<AppState>().status.lock().unwrap() = s;
                    push_status(&h);
                    tokio::time::sleep(Duration::from_secs(POLL_SECS)).await;
                }
            });

            // Show the buddy while a Claude app is open.
            let h2 = handle.clone();
            std::thread::spawn(move || loop {
                update_visibility(&h2);
                std::thread::sleep(Duration::from_secs(WATCH_SECS));
            });

            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("error while running Budget Buddy");
}
