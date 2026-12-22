use crate::alerts::AlertManager;
use crate::config::AppConfig;
use crate::sensors::pb::game_telemetry_service_client::GameTelemetryServiceClient;
use crate::sensors::pb::TelemetryStreamRequest;
use crate::sensors::{extract_events, extract_telemetry, ContractCache, SENSORS};
use chrono::Local;
use serde::Serialize;
use serde_json::Value;
use std::collections::{HashMap, VecDeque};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tauri::{AppHandle, Emitter};
use tokio::sync::{mpsc, Mutex, RwLock};
use tonic::metadata::MetadataValue;
use tonic::transport::Channel;
use tonic::{Code, Request};

#[derive(Debug, Clone, Serialize)]
pub struct BridgeStatusPayload {
    pub game_connected: bool,
    pub game_text: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct LogEntry {
    pub timestamp: String,
    pub level: String,
    pub message: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct SensorDto {
    pub key: String,
    pub category_de: String,
    pub name_de: String,
    pub description_de: String,
    pub proto_path: String,
    pub unit: Option<String>,
}

pub struct SharedState {
    pub config: RwLock<AppConfig>,
    pub status: RwLock<BridgeStatusPayload>,
    pub live_values: RwLock<HashMap<String, Value>>,
    pub logs: Mutex<VecDeque<LogEntry>>,
    /// Neue Einstellungen für die Spielverbindung
    pub config_tx: mpsc::UnboundedSender<AppConfig>,
    pub alerts: Arc<AlertManager>,
}

pub fn all_sensor_dtos() -> Vec<SensorDto> {
    SENSORS
        .iter()
        .map(|s| SensorDto {
            key: s.key.to_string(),
            category_de: s.category_de.to_string(),
            name_de: s.name_de.to_string(),
            description_de: s.description_de.to_string(),
            proto_path: s.proto_path.to_string(),
            unit: s.unit.map(|u| u.to_string()),
        })
        .collect()
}

pub async fn push_log(app: &AppHandle, state: &Arc<SharedState>, level: &str, message: impl Into<String>) {
    let msg = message.into();
    let now = Local::now();
    let entry = LogEntry {
        timestamp: now.format("%H:%M:%S%.3f").to_string(),
        level: level.to_string(),
        message: msg.clone(),
    };
    {
        let mut logs = state.logs.lock().await;
        if logs.len() >= 1000 {
            logs.pop_front();
        }
        logs.push_back(entry.clone());
    }
    append_log_file(&now.format("%Y-%m-%d %H:%M:%S%.3f").to_string(), level, &msg);
    let _ = app.emit("bridge://log", entry);
}

fn append_log_file(timestamp: &str, level: &str, message: &str) {
    use std::io::Write;
    let path = crate::config::log_file_path();
    if let Some(parent) = path.parent() {
        let _ = std::fs::create_dir_all(parent);
    }
    // Rotate simple log file when it exceeds 5 MB
    if let Ok(meta) = std::fs::metadata(&path) {
        if meta.len() > 5 * 1024 * 1024 {
            let backup = path.with_extension("log.old");
            let _ = std::fs::rename(&path, backup);
        }
    }
    if let Ok(mut file) = std::fs::OpenOptions::new()
        .create(true)
        .append(true)
        .open(&path)
    {
        let _ = writeln!(file, "{timestamp} [{}] {message}", level.to_uppercase());
    }
}

async fn set_game_status(app: &AppHandle, state: &Arc<SharedState>, connected: bool, text: &str) {
    let payload = {
        let mut st = state.status.write().await;
        st.game_connected = connected;
        st.game_text = text.to_string();
        st.clone()
    };
    let _ = app.emit("bridge://status", payload);
}

pub fn spawn_bridge_runtime(app: AppHandle, initial_cfg: AppConfig) -> Arc<SharedState> {
    let (config_tx, config_rx) = mpsc::unbounded_channel();
    let (speech_err_tx, mut speech_err_rx) = mpsc::unbounded_channel::<String>();
    let shared = Arc::new(SharedState {
        config: RwLock::new(initial_cfg.clone()),
        status: RwLock::new(BridgeStatusPayload {
            game_connected: false,
            game_text: "Warte auf das Spiel".to_string(),
        }),
        live_values: RwLock::new(HashMap::new()),
        logs: Mutex::new(VecDeque::with_capacity(500)),
        config_tx,
        alerts: AlertManager::new(move |err| {
            let _ = speech_err_tx.send(err);
        }),
    });

    let log_app = app.clone();
    let log_state = shared.clone();
    tauri::async_runtime::spawn(async move {
        while let Some(err) = speech_err_rx.recv().await {
            push_log(&log_app, &log_state, "error", err).await;
        }
    });

    let state_clone = shared.clone();
    tauri::async_runtime::spawn(async move {
        run_supervisor(app, state_clone, initial_cfg, config_rx).await;
    });

    shared
}

enum InternalEvent {
    GameDisconnected,
    GameTelemetry(Box<crate::sensors::pb::TelemetryStreamResponse>),
    GameLog(String, String),
    GameStatus(bool, String),
}

async fn run_supervisor(
    app: AppHandle,
    state: Arc<SharedState>,
    mut cfg: AppConfig,
    mut config_rx: mpsc::UnboundedReceiver<AppConfig>,
) {
    let (int_tx, mut int_rx) = mpsc::unbounded_channel::<InternalEvent>();
    let mut game_task: Option<tokio::task::JoinHandle<()>> = None;
    let mut contract_cache = ContractCache::default();
    let mut last_ui_emit = Instant::now() - Duration::from_secs(10);

    start_game(&app, &state, &cfg, &int_tx, &mut game_task).await;

    loop {
        tokio::select! {
            Some(new_cfg) = config_rx.recv() => {
                let changed = new_cfg.game_host != cfg.game_host
                    || new_cfg.game_port != cfg.game_port
                    || new_cfg.passphrase != cfg.passphrase;
                cfg = new_cfg;
                *state.config.write().await = cfg.clone();

                // Auch eine beendete Verbindung (falsche Passphrase) neu versuchen.
                if changed || game_task.as_ref().is_none_or(|h| h.is_finished()) {
                    if let Some(h) = game_task.take() {
                        h.abort();
                    }
                    state.alerts.reset();
                    set_game_status(&app, &state, false, "Warte auf das Spiel").await;
                    start_game(&app, &state, &cfg, &int_tx, &mut game_task).await;
                }
            }

            Some(event) = int_rx.recv() => {
                match event {
                    InternalEvent::GameDisconnected => {
                        state.alerts.reset();
                        set_game_status(&app, &state, false, "Verbindung verloren").await;
                    }
                    InternalEvent::GameStatus(connected, text) => {
                        set_game_status(&app, &state, connected, &text).await;
                    }
                    InternalEvent::GameLog(level, message) => {
                        push_log(&app, &state, &level, message).await;
                    }
                    InternalEvent::GameTelemetry(resp) => {
                        let events = extract_events(&resp);
                        let mut values = extract_telemetry(&resp);
                        contract_cache.apply(&resp, &mut values);

                        state
                            .live_values
                            .write()
                            .await
                            .extend(values.iter().map(|(k, v)| (k.clone(), v.clone())));

                        let mut spoken = state.alerts.process(&values);
                        spoken.extend(state.alerts.process_events(&events));
                        for text in spoken {
                            push_log(&app, &state, "info", format!("Sprachwarnung: {text}")).await;
                        }

                        if last_ui_emit.elapsed() >= Duration::from_millis(250) {
                            last_ui_emit = Instant::now();
                            let snapshot = state.live_values.read().await.clone();
                            let _ = app.emit("bridge://telemetry", snapshot);
                        }
                    }
                }
            }
        }
    }
}

async fn start_game(
    app: &AppHandle,
    state: &Arc<SharedState>,
    cfg: &AppConfig,
    int_tx: &mpsc::UnboundedSender<InternalEvent>,
    game_task: &mut Option<tokio::task::JoinHandle<()>>,
) {
    let host = cfg.game_host.trim().to_string();
    let port = cfg.game_port;
    let passphrase = cfg.passphrase.trim().to_string();

    if host.is_empty() {
        set_game_status(app, state, false, "Adresse des Spiels fehlt.").await;
        return;
    }
    if port == 0 {
        set_game_status(app, state, false, "Port des Spiels ist ungültig.").await;
        return;
    }
    if passphrase.is_empty() {
        set_game_status(app, state, false, "Passphrase fehlt.").await;
        push_log(
            app,
            state,
            "warn",
            "Passphrase fehlt. Bitte aus Star Citizen erkennen lassen oder manuell eingeben.",
        )
        .await;
        return;
    }

    let tx = int_tx.clone();
    let handle = tokio::spawn(async move {
        let uri = format!("http://{host}:{port}");
        let mut last_error_msg: Option<String> = None;

        loop {
            let endpoint = match Channel::from_shared(uri.clone()) {
                Ok(ep) => ep.connect_timeout(Duration::from_secs(4)),
                Err(e) => {
                    let _ = tx.send(InternalEvent::GameStatus(false, format!("Ungültige Adresse: {e}")));
                    return;
                }
            };

            let channel = match endpoint.connect().await {
                Ok(ch) => ch,
                Err(_) => {
                    let msg = "Spiel nicht erreichbar (läuft es, ist Game Telemetry an?)".to_string();
                    let _ = tx.send(InternalEvent::GameStatus(false, msg.clone()));
                    if last_error_msg.as_ref() != Some(&msg) {
                        let _ = tx.send(InternalEvent::GameLog("warn".into(), format!("Spiel: {msg}")));
                        last_error_msg = Some(msg);
                    }
                    tokio::time::sleep(Duration::from_secs(3)).await;
                    continue;
                }
            };

            let mut client = GameTelemetryServiceClient::new(channel);

            // TelemetryStream öffnen
            let mut stream_req = Request::new(TelemetryStreamRequest {});
            if attach_auth(&mut stream_req, &passphrase).is_err() {
                let _ = tx.send(InternalEvent::GameStatus(false, "Passphrase enthält ungültige Zeichen.".into()));
                return;
            }
            match client.telemetry_stream(stream_req).await {
                Ok(resp) => {
                    last_error_msg = None;
                    let _ = tx.send(InternalEvent::GameStatus(true, "Verbunden".into()));
                    let _ = tx.send(InternalEvent::GameLog("info".into(), "Mit dem Spiel verbunden.".into()));

                    let mut stream = resp.into_inner();
                    loop {
                        match tokio::time::timeout(Duration::from_secs(12), stream.message()).await {
                            Ok(Ok(Some(frame))) => {
                                let _ = tx.send(InternalEvent::GameTelemetry(Box::new(frame)));
                            }
                            Ok(Ok(None)) => {
                                let _ = tx.send(InternalEvent::GameLog("warn".into(), "Spiel: Stream beendet".into()));
                                break;
                            }
                            Ok(Err(status)) => {
                                if matches!(status.code(), Code::Unauthenticated | Code::PermissionDenied) {
                                    let msg = "Passphrase falsch oder neu erzeugt. Bitte neu eintragen und speichern.".to_string();
                                    let _ = tx.send(InternalEvent::GameStatus(false, msg.clone()));
                                    let _ = tx.send(InternalEvent::GameLog("error".into(), msg));
                                    let _ = tx.send(InternalEvent::GameDisconnected);
                                    return;
                                }
                                let _ = tx.send(InternalEvent::GameLog(
                                    "warn".into(),
                                    format!("Spiel: {}", status.message()),
                                ));
                                break;
                            }
                            Err(_) => {
                                let _ = tx.send(InternalEvent::GameLog("warn".into(), "Spiel: Keine neuen Daten vom Spiel".into()));
                                break;
                            }
                        }
                    }
                    let _ = tx.send(InternalEvent::GameDisconnected);
                }
                Err(status) => {
                    if matches!(status.code(), Code::Unauthenticated | Code::PermissionDenied) {
                        let msg = "Passphrase falsch oder neu erzeugt. Bitte neu eintragen und speichern.".to_string();
                        let _ = tx.send(InternalEvent::GameStatus(false, msg.clone()));
                        let _ = tx.send(InternalEvent::GameLog("error".into(), msg));
                        return;
                    }
                    let msg = format!("Spiel: {}", status.message());
                    let _ = tx.send(InternalEvent::GameStatus(false, msg.clone()));
                    if last_error_msg.as_ref() != Some(&msg) {
                        let _ = tx.send(InternalEvent::GameLog("warn".into(), msg.clone()));
                        last_error_msg = Some(msg);
                    }
                }
            }

            tokio::time::sleep(Duration::from_secs(3)).await;
        }
    });

    *game_task = Some(handle);
}

fn attach_auth<T>(req: &mut Request<T>, passphrase: &str) -> Result<(), ()> {
    let val: MetadataValue<tonic::metadata::Ascii> = format!("Bearer {passphrase}")
        .parse()
        .map_err(|_| ())?;
    req.metadata_mut().insert("authorization", val);
    Ok(())
}
