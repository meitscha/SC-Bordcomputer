mod alerts;
mod audio;
mod bridge;
mod config;
// Die Sensortabelle enthält auch Angaben, die nur die Bridge brauchte.
#[allow(dead_code)]
mod sensors;

use alerts::{windows_tts, AlertRule, AlertSettings, VoiceDto};
use bridge::{
    all_sensor_dtos, spawn_bridge_runtime, BridgeStatusPayload, LogEntry, SensorDto, SharedState,
};
use config::{detect_sc_config, load_config, save_config, AppConfig, DetectionResult};
use serde::Serialize;
use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;
use tauri::menu::{Menu, MenuItem, PredefinedMenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{AppHandle, Manager, State, WindowEvent};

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
        voices: windows_tts::voices()?,
    })
}

#[tauri::command]
fn save_alerts(state: State<'_, Arc<SharedState>>, settings: AlertSettings) -> Result<(), String> {
    state.alerts.save(settings)
}

#[tauri::command]
fn test_alert(state: State<'_, Arc<SharedState>>, text: String) -> Result<(), String> {
    state.alerts.speak(&text)
}

#[tauri::command]
fn preview_alert(state: State<'_, Arc<SharedState>>, rule: AlertRule) -> Result<(), String> {
    state.alerts.preview(&rule)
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
    config::take_over_old_files();
    let initial_cfg = load_config();

    tauri::Builder::default()
        .setup(move |app| {
            let shared = spawn_bridge_runtime(app.handle().clone(), initial_cfg.clone());
            app.manage(shared);

            // Großes Symbol für die Taskleiste setzen (Tauri setzt unter Windows nur das kleine)
            #[cfg(windows)]
            if let Some(win) = app.get_webview_window("main") {
                if let Ok(hwnd) = win.hwnd() {
                    set_taskbar_icon(hwnd.0 as *mut std::ffi::c_void);
                }
            }

            let open_item = MenuItem::with_id(app, "open", "SC Bordcomputer öffnen", true, None::<&str>)?;
            let sep = PredefinedMenuItem::separator(app)?;
            let quit_item = MenuItem::with_id(app, "quit", "SC Bordcomputer beenden", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&open_item, &sep, &quit_item])?;

            let mut tray_builder = TrayIconBuilder::new()
                .menu(&menu)
                .show_menu_on_left_click(false)
                .tooltip("SC Bordcomputer");
            if let Some(icon) = app.default_window_icon().cloned() {
                tray_builder = tray_builder.icon(icon);
            }
            tray_builder
                .on_menu_event(|app, event| match event.id.as_ref() {
                    "open" => show_main_window(app),
                    "quit" => {
                        app.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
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
            get_initial_state,
            save_and_connect,
            detect_passphrase,
            clear_logs,
            open_log_folder,
            get_output_devices,
            get_alerts,
            save_alerts,
            test_alert,
            preview_alert,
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
