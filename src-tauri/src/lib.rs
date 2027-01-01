mod alerts;
mod audio;
mod bridge;
mod config;
mod hotkey;
mod install;
mod phonon;
// Die Sensortabelle enthält auch Angaben, die nur die Bridge brauchte.
#[allow(dead_code)]
mod sensors;
mod single;
mod splash;
#[cfg(windows)]
mod tray_menu;
mod update;

use alerts::{windows_tts, AlertRule, AlertSettings, VoiceDto};
use bridge::{
    all_sensor_dtos, spawn_bridge_runtime, BridgeStatusPayload, LogEntry, SensorDto, SharedState,
};
use config::{detect_sc_config, load_config, save_config, AppConfig, DetectionResult};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::menu::{CheckMenuItem, Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Emitter, Manager, State, WindowEvent};
use tauri_plugin_autostart::{MacosLauncher, ManagerExt};

#[derive(Serialize)]
struct InitialStateDto {
    config: AppConfig,
    status: BridgeStatusPayload,
    sensors: Vec<SensorDto>,
    live_values: HashMap<String, Value>,
    logs: Vec<LogEntry>,
}

#[tauri::command]
async fn get_initial_state(state: State<'_, Arc<SharedState>>) -> Result<InitialStateDto, String> {
    Ok(InitialStateDto {
        config: state.config.read().await.clone(),
        status: state.status.read().await.clone(),
        sensors: all_sensor_dtos(),
        live_values: state.live_values.read().await.clone(),
        logs: state.logs.lock().await.iter().cloned().collect(),
    })
}

#[tauri::command]
fn save_and_connect(state: State<'_, Arc<SharedState>>, config: AppConfig) -> Result<(), String> {
    save_config(&config)?;
    state
        .config_tx
        .send(config)
        .map_err(|e| format!("Interner Kanal-Fehler: {e}"))
}

#[tauri::command]
fn open_log_folder() -> Result<String, String> {
    let path = crate::config::log_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
        #[cfg(windows)]
        {
            std::process::Command::new("explorer")
                .arg(parent)
                .spawn()
                .map_err(|e| format!("Log-Ordner konnte nicht geöffnet werden: {e}"))?;
        }
    }
    Ok(path.to_string_lossy().to_string())
}

#[tauri::command]
fn get_output_devices() -> Vec<String> {
    audio::list_output_devices()
}

#[tauri::command]
fn detect_passphrase() -> DetectionResult {
    detect_sc_config()
}

#[tauri::command]
async fn clear_logs(state: State<'_, Arc<SharedState>>) -> Result<(), String> {
    state.logs.lock().await.clear();
    Ok(())
}

#[derive(Serialize)]
struct AlertStateDto {
    settings: AlertSettings,
    voices: Vec<VoiceDto>,
}

#[tauri::command]
fn get_alerts(state: State<'_, Arc<SharedState>>) -> Result<AlertStateDto, String> {
    Ok(AlertStateDto {
        settings: state.alerts.settings(),
        voices: {
            let mut voices = windows_tts::voices()?;
            voices.extend(phonon::voices());
            voices
        },
    })
}

#[tauri::command]
fn save_alerts(state: State<'_, Arc<SharedState>>, mut settings: AlertSettings) -> Result<(), String> {
    // Ein/Aus ändert nur set_alerts_enabled, sonst überschriebe ein alter Stand das Tastenkürzel.
    settings.enabled = state.alerts.settings().enabled;
    state.alerts.save(settings)
}

#[tauri::command]
fn reset_alert_rules(state: State<'_, Arc<SharedState>>) -> Result<AlertSettings, String> {
    state.alerts.reset_rules()
}

#[tauri::command]
async fn check_update(app: AppHandle, agreed: bool) {
    update::check(app, agreed).await;
}

/// Die stille Prüfung beim Start: nur die Nummer, ohne Meldungsfenster.
#[tauri::command]
async fn find_update(app: AppHandle) -> Result<Option<String>, String> {
    update::newer_version(&app).await
}

/// Eigener Weg, damit der Schalter die Verbindung zum Spiel nicht neu aufbaut.
#[tauri::command]
async fn set_update_check(state: State<'_, Arc<SharedState>>, enabled: bool) -> Result<(), String> {
    let mut config = state.config.write().await;
    let changed = AppConfig { update_check: enabled, ..config.clone() };
    save_config(&changed)?;
    *config = changed;
    Ok(())
}

/// Das Häkchen im Menü neben der Uhr.
struct TrayToggle(CheckMenuItem<tauri::Wry>);

/// Gemeinsamer Weg für Einstellungen, Tastenkürzel und Menü neben der Uhr.
fn switch_alerts(app: &AppHandle, enabled: bool) -> Result<(), String> {
    let state = app.state::<Arc<SharedState>>();
    let result = state.alerts.set_enabled(enabled);
    let now = state.alerts.settings().enabled;
    if let Some(toggle) = app.try_state::<TrayToggle>() {
        let _ = toggle.0.set_checked(now);
    }
    let _ = app.emit("alerts://enabled", now);
    result
}

fn toggle_alerts(app: &AppHandle) {
    let enabled = app.state::<Arc<SharedState>>().alerts.settings().enabled;
    // Fehler der Sprachausgabe stehen schon im Protokoll.
    let _ = switch_alerts(app, !enabled);
}

#[tauri::command]
fn set_alerts_enabled(app: AppHandle, enabled: bool) -> Result<(), String> {
    switch_alerts(&app, enabled)
}

#[tauri::command]
fn test_alert(state: State<'_, Arc<SharedState>>, text: String) -> Result<(), String> {
    state.alerts.speak(&text)
}

#[tauri::command]
fn preview_alert(state: State<'_, Arc<SharedState>>, rule: AlertRule) -> Result<(), String> {
    state.alerts.preview(&rule)
}

#[tauri::command]
fn get_autostart(app: AppHandle) -> Result<bool, String> {
    app.autolaunch().is_enabled().map_err(|e| e.to_string())
}

#[tauri::command]
fn set_autostart(app: AppHandle, enabled: bool) -> Result<(), String> {
    let launcher = app.autolaunch();
    let result = if enabled { launcher.enable() } else { launcher.disable() };
    result.map_err(|e| format!("Autostart konnte nicht geändert werden: {e}"))
}

/// Steht nur im Autostart-Eintrag: Windows hat die App gestartet.
const AUTOSTART: &str = "--autostart";

fn started_by_windows() -> bool {
    std::env::args().any(|a| a == AUTOSTART)
}

/// Die Oberfläche ist geladen: Startbild weg, Fenster zeigen.
/// Beim Start mit Windows bleibt es beim Symbol neben der Uhr.
#[tauri::command]
fn app_ready(app: AppHandle) {
    splash::close();
    if !started_by_windows() {
        show_main_window(&app);
    }
}

fn show_main_window(app: &AppHandle) {
    if let Some(win) = app.get_webview_window("main") {
        let _ = win.show();
        let _ = win.unminimize();
        let _ = win.set_focus();
    }
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    // Zuerst: Ein zweiter Start darf weder Startbild noch Installationsfrage zeigen.
    if !single::first(std::env::args().any(|a| a == single::RESTART)) {
        return;
    }
    if install::offer() {
        return;
    }
    if !started_by_windows() {
        splash::show(20);
    }
    update::cleanup();
    config::take_over_old_files();
    let initial_cfg = load_config();

    tauri::Builder::default()
        .plugin(tauri_plugin_autostart::init(MacosLauncher::LaunchAgent, Some(vec![AUTOSTART])))
        .setup(move |app| {
            let shared = spawn_bridge_runtime(app.handle().clone(), initial_cfg.clone());
            let alerts = shared.alerts.clone();
            app.manage(shared);
            let window = app.handle().clone();
            single::on_second_start(move || show_main_window(&window));
            let enabled = alerts.settings().enabled;
            let handle = app.handle().clone();
            hotkey::watch(alerts, move || toggle_alerts(&handle));

            // Nach der Installation soll der Autostart auf den neuen Ort zeigen.
            // Alte Einträge bekommen dabei auch das Autostart-Kennzeichen.
            if install::is_installed() && app.autolaunch().is_enabled().unwrap_or(false) {
                let _ = app.autolaunch().enable();
            }

            // Großes Symbol für die Taskleiste setzen (Tauri setzt unter Windows nur das kleine)
            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(hwnd) = win.hwnd() {
                    set_taskbar_icon(hwnd.0 as *mut std::ffi::c_void);
                }
            }

            let open_item = MenuItem::with_id(app, "open", "SC Bordcomputer öffnen", true, None::<&str>)?;
            let toggle_item = CheckMenuItem::with_id(app, "toggle", "Sprachansage aktiviert", true, enabled, None::<&str>)?;
            let update_item = MenuItem::with_id(app, "update", "Auf neue Version prüfen", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "SC Bordcomputer beenden", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &toggle_item, &update_item, &sep, &quit_item])?;
            app.manage(TrayToggle(toggle_item));

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                // Windows: Das Menü öffnet `tray_menu`, sonst verdeckt es die Taskleiste.
                .show_menu_on_right_click(cfg!(not(windows)))
                .tooltip("SC Bordcomputer");
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "toggle" => toggle_alerts(app),
                    "update" => {
                        tauri::async_runtime::spawn(update::check(app.clone(), false));
                    }
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(move |tray, event| {
                    #[cfg(windows)]
                    if let TrayIconEvent::Click {
                        button: MouseButton::Right,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        tray_menu::show(tray, &menu);
                        return;
                    }
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        show_main_window(tray.app_handle());
                    }
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(|window, event| {
            // Minimieren: Fenster ganz ausblenden, es bleibt nur das Symbol neben der Uhr.
            if matches!(event, WindowEvent::Resized(_)) && window.is_minimized().unwrap_or(false) {
                let _ = window.hide();
            }
            if let WindowEvent::CloseRequested { api, .. } = event {
                let state = window.state::<Arc<SharedState>>();
                let minimize = tauri::async_runtime::block_on(async {
                    state.config.read().await.minimize_to_tray
                });
                if minimize {
                    api.prevent_close();
                    let _ = window.hide();
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            app_ready,
            get_initial_state,
            save_and_connect,
            detect_passphrase,
            clear_logs,
            open_log_folder,
            get_output_devices,
            get_alerts,
            save_alerts,
            reset_alert_rules,
            check_update,
            find_update,
            set_update_check,
            set_alerts_enabled,
            test_alert,
            preview_alert,
            get_autostart,
            set_autostart,
        ])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}

/// Lädt das in die .exe eingebettete Symbol und setzt es als großes Fenstersymbol.
#[cfg(windows)]
fn set_taskbar_icon(hwnd: *mut std::ffi::c_void) {
    use std::ffi::c_void;

    #[link(name = "user32")]
    extern "system" {
        fn LoadImageW(inst: *mut c_void, name: usize, kind: u32, cx: i32, cy: i32, flags: u32) -> *mut c_void;
        fn SendMessageW(hwnd: *mut c_void, msg: u32, wparam: usize, lparam: isize) -> isize;
        fn GetSystemMetrics(index: i32) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> *mut c_void;
    }

    const APP_ICON_ID: usize = 32512; // Ressourcen-ID, die tauri-build vergibt
    const IMAGE_ICON: u32 = 1;
    const WM_SETICON: u32 = 0x0080;
    const ICON_BIG: usize = 1;
    const SM_CXICON: i32 = 11;
    const SM_CYICON: i32 = 12;

    // SAFETY: reine Win32-Aufrufe mit gültigem Fenster-Handle; das Symbol bleibt
    // für die gesamte Laufzeit geladen.
    unsafe {
        let icon = LoadImageW(
            GetModuleHandleW(std::ptr::null()),
            APP_ICON_ID,
            IMAGE_ICON,
            GetSystemMetrics(SM_CXICON),
            GetSystemMetrics(SM_CYICON),
            0,
        );
        if !icon.is_null() {
            SendMessageW(hwnd, WM_SETICON, ICON_BIG, icon as isize);
        }
    }
}
