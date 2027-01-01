use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppConfig {
    pub game_host: String,
    pub game_port: u16,
    pub passphrase: String,
    pub minimize_to_tray: bool,
    /// Beim Start still nach einer neuen Version sehen.
    pub update_check: bool,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            game_host: "127.0.0.1".to_string(),
            game_port: 2942,
            passphrase: String::new(),
            minimize_to_tray: true,
            update_check: true,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct DetectionResult {
    pub passphrase: Option<String>,
    pub source: Option<String>,
}

pub const APP_FOLDER: &str = "sc-bordcomputer";
/// Ordner der früheren Bridge, aus dem beim ersten Start übernommen wird.
const OLD_FOLDER: &str = "sc-ha-bridge-tauri";

fn app_data_dir() -> PathBuf {
    std::env::var_os("APPDATA")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("."))
}

pub fn config_file_path() -> PathBuf {
    app_data_dir().join(APP_FOLDER).join("config.json")
}

pub fn log_file_path() -> PathBuf {
    app_data_dir().join(APP_FOLDER).join("sc-bordcomputer.log")
}

/// Kopiert Einstellungen und Warnungen der Bridge, solange es noch keine eigenen gibt.
pub fn take_over_old_files() {
    let new = app_data_dir().join(APP_FOLDER);
    let old = app_data_dir().join(OLD_FOLDER);
    for name in ["config.json", "alerts.json"] {
        let (from, to) = (old.join(name), new.join(name));
        if from.is_file() && !to.exists() && fs::create_dir_all(&new).is_ok() {
            let _ = fs::copy(from, to);
        }
    }
}

pub fn load_config() -> AppConfig {
    if let Ok(raw) = fs::read_to_string(config_file_path()) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
            return cfg;
        }
    }
    let mut cfg = AppConfig::default();
    if let Some(p) = detect_sc_config().passphrase {
        cfg.passphrase = p;
    }
    cfg
}

pub fn save_config(cfg: &AppConfig) -> Result<(), String> {
    let path = config_file_path();
    if let Some(parent) = path.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("Ordner konnte nicht erstellt werden: {e}"))?;
    }
    let json = serde_json::to_string_pretty(cfg)
        .map_err(|e| format!("Konfiguration konnte nicht serialisiert werden: {e}"))?;
    fs::write(&path, json).map_err(|e| format!("Konfiguration konnte nicht gespeichert werden: {e}"))?;
    Ok(())
}

/// Searches standard Star Citizen config files (citizen.json, attributes.xml, user.cfg)
/// as well as an existing SC-HA-Bridge settings.json to auto-detect the telemetry passphrase.
pub fn detect_sc_config() -> DetectionResult {
    let mut res = DetectionResult {
        passphrase: None,
        source: None,
    };

    let local_app_data = std::env::var_os("LOCALAPPDATA").map(PathBuf::from);
    let app_data = std::env::var_os("APPDATA").map(PathBuf::from);

    // 1. Search %LOCALAPPDATA%\Star Citizen for citizen.json or telemetry config files
    if let Some(ref local) = local_app_data {
        let sc_dir = local.join("Star Citizen");
        if sc_dir.is_dir() {
            let mut candidates: Vec<(std::time::SystemTime, PathBuf)> = Vec::new();
            collect_candidate_files(&sc_dir, 0, 5, &mut candidates);
            // Sort newest first, preferring 5.0 directories
            candidates.sort_by(|a, b| {
                let a_5 = a.1.to_string_lossy().contains("5.0");
                let b_5 = b.1.to_string_lossy().contains("5.0");
                b_5.cmp(&a_5).then_with(|| b.0.cmp(&a.0))
            });

            for (_, path) in candidates {
                if let Some(pass) = extract_passphrase_from_file(&path) {
                    res.passphrase = Some(pass);
                    res.source = Some(path.to_string_lossy().to_string());
                    break;
                }
            }
        }
    }

    // 2. Also check common Star Citizen install paths for citizen.json / user.cfg
    if res.passphrase.is_none() {
        let common_roots = [
            r"C:\Program Files\Roberts Space Industries\StarCitizen\LIVE",
            r"C:\Program Files\Roberts Space Industries\StarCitizen\PTU",
            r"D:\Roberts Space Industries\StarCitizen\LIVE",
            r"E:\Roberts Space Industries\StarCitizen\LIVE",
        ];
        for root in common_roots {
            let base = Path::new(root);
            for rel in [
                "citizen.json",
                "USER/Client/0/Profiles/default/citizen.json",
                "USER/Client/0/Profiles/default/attributes.xml",
                "user.cfg",
            ] {
                let p = base.join(rel);
                if p.is_file() {
                    if let Some(pass) = extract_passphrase_from_file(&p) {
                        res.passphrase = Some(pass);
                        res.source = Some(p.to_string_lossy().to_string());
                        break;
                    }
                }
            }
            if res.passphrase.is_some() {
                break;
            }
        }
    }

    // 3. Check existing legacy SC-HA-Bridge settings.json in %APPDATA%\SC-HA-Bridge
    if let Some(ref roaming) = app_data {
        for folder in ["SC-HA-Bridge", "sc-ha-bridge"] {
            let legacy = roaming.join(folder).join("settings.json");
            if legacy.is_file() {
                if let Ok(raw) = fs::read_to_string(&legacy) {
                    if let Ok(val) = serde_json::from_str::<serde_json::Value>(&raw) {
                        if res.passphrase.is_none() {
                            if let Some(p) = find_json_key_ci(&val, &["Passphrase", "passphrase"]) {
                                if !p.is_empty() {
                                    res.passphrase = Some(p);
                                    res.source = Some(legacy.to_string_lossy().to_string());
                                }
                            }
                        }
                    }
                }
            }
        }
    }

    res
}

fn collect_candidate_files(
    dir: &Path,
    depth: usize,
    max_depth: usize,
    out: &mut Vec<(std::time::SystemTime, PathBuf)>,
) {
    if depth > max_depth {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        let path = entry.path();
        let name = entry.file_name().to_string_lossy().to_lowercase();
        if path.is_dir() {
            // Skip massive shader / cache folders
            if matches!(name.as_str(), "shaders" | "shadercache" | "crashlogs" | "crashes" | "logs") {
                continue;
            }
            collect_candidate_files(&path, depth + 1, max_depth, out);
        } else if name == "citizen.json"
            || name == "attributes.xml"
            || name == "user.cfg"
            || (name.contains("telemetry") && (name.ends_with(".json") || name.ends_with(".cfg")))
        {
            let mtime = entry
                .metadata()
                .and_then(|m| m.modified())
                .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
            out.push((mtime, path));
        }
    }
}

fn extract_passphrase_from_file(path: &Path) -> Option<String> {
    let raw = fs::read_to_string(path).ok()?;
    let ext = path.extension().and_then(|s| s.to_str()).unwrap_or("").to_lowercase();

    if ext == "json" {
        let val: serde_json::Value = serde_json::from_str(&raw).ok()?;
        return find_json_key_ci(
            &val,
            &[
                "passphrase",
                "telemetryPassphrase",
                "telemetry_passphrase",
                "gameTelemetryPassphrase",
                "game_telemetry_passphrase",
                "Passphrase",
            ],
        )
        .filter(|s| !s.trim().is_empty());
    }

    // XML (attributes.xml) or CFG (user.cfg)
    for line in raw.lines() {
        let lower = line.to_lowercase();
        if lower.contains("telemetry") && lower.contains("passphrase") {
            if let Some(val) = extract_attr_or_kv(line) {
                if !val.is_empty() {
                    return Some(val);
                }
            }
        }
    }
    None
}

fn extract_attr_or_kv(line: &str) -> Option<String> {
    // e.g. value="word-word-word" or = word-word-word
    if let Some(idx) = line.to_lowercase().find("value=") {
        let rest = &line[idx + 6..];
        let trimmed = rest.trim_start_matches(['"', '\'']);
        if let Some(end) = trimmed.find(['"', '\'']) {
            return Some(trimmed[..end].trim().to_string());
        }
    }
    if let Some((_, rhs)) = line.split_once('=') {
        let cleaned = rhs.trim().trim_matches(['"', '\'']).trim();
        if !cleaned.is_empty() {
            return Some(cleaned.to_string());
        }
    }
    None
}

fn find_json_key_ci(val: &serde_json::Value, keys: &[&str]) -> Option<String> {
    match val {
        serde_json::Value::Object(map) => {
            for (k, v) in map {
                if keys.iter().any(|target| k.eq_ignore_ascii_case(target)) {
                    if let Some(s) = v.as_str() {
                        if !s.trim().is_empty() {
                            return Some(s.trim().to_string());
                        }
                    }
                }
            }
            for v in map.values() {
                if let Some(found) = find_json_key_ci(v, keys) {
                    return Some(found);
                }
            }
            None
        }
        serde_json::Value::Array(arr) => {
            for item in arr {
                if let Some(found) = find_json_key_ci(item, keys) {
                    return Some(found);
                }
            }
            None
        }
        _ => None,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn finds_nested_passphrase_in_json() {
        let json: serde_json::Value = serde_json::json!({
            "telemetry": {
                "enabled": true,
                "passphrase": "alpha-bravo-charlie"
            }
        });
        assert_eq!(
            find_json_key_ci(&json, &["passphrase"]),
            Some("alpha-bravo-charlie".to_string())
        );
    }

    #[test]
    fn extracts_kv_from_cfg() {
        assert_eq!(
            extract_attr_or_kv("server.game.telemetry.passphrase = \"one-two-three\""),
            Some("one-two-three".to_string())
        );
    }
}
