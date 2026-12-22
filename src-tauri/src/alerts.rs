//! Lokale Sprachwarnungen: Regeln auf Telemetriewerte, vorgelesen von der
//! Windows-Sprachausgabe. Braucht weder Home Assistant noch MQTT.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Mindestabstand, bevor dieselbe Regel erneut spricht (gegen Flattern am Schwellwert).
const REPEAT_PAUSE: Duration = Duration::from_secs(30);

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertRule {
    pub id: String,
    pub enabled: bool,
    pub sensor_key: String,
    /// "below", "above" oder "equals"
    pub condition: String,
    pub value: String,
    /// Bausteine, die nacheinander gesprochen werden
    pub parts: Vec<Part>,
    /// Nur noch zum Übernehmen älterer Regeln in Bausteine
    pub text: String,
    pub say_value: bool,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
pub enum Part {
    Text(String),
    Sensor(String),
}

impl Default for AlertRule {
    fn default() -> Self {
        Self {
            id: String::new(),
            enabled: false,
            sensor_key: String::new(),
            condition: String::new(),
            value: String::new(),
            parts: Vec::new(),
            text: String::new(),
            say_value: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertSettings {
    /// Hauptschalter; die Testknöpfe sprechen auch, wenn er aus ist.
    pub enabled: bool,
    /// Windows-Stimmen-ID, leer = Standardstimme
    pub voice: String,
    /// Leer = Standard-Lautsprecher
    pub output_device: String,
    pub volume: f64,
    pub rate: f64,
    pub rules: Vec<AlertRule>,
    /// Stand der ersten Version mit Standardmeldungen, nur noch für die Übernahme.
    pub defaults_added: bool,
    /// Schon angebotene Standardmeldungen: jede nur einmal, Gelöschtes bleibt gelöscht.
    pub offered_defaults: Vec<String>,
}

impl Default for AlertSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            voice: String::new(),
            output_device: String::new(),
            volume: 1.0,
            rate: 1.0,
            rules: Vec::new(),
            defaults_added: false,
            offered_defaults: Vec::new(),
        }
    }
}

/// (Auslöser, Bedingung, Wert, Text, angehängter Sensor)
const DEFAULT_RULES: &[(&str, &str, &str, &str, &str)] = &[
    ("health", "below", "30", "Achtung, meine Gesundheit ist bei", "health"),
    ("oxygen", "below", "30", "Der Sauerstoff wird knapp, noch", "oxygen"),
    ("thirst", "below", "20", "Achtung, Hydration unter 20 Prozent, du solltest etwas trinken.", ""),
    ("hunger", "below", "20", "Ich habe Hunger, meine Sättigung ist bei", "hunger"),
    ("shields", "below", "25", "Schilde schwach,", "shields"),
    ("hull", "below", "30", "Hülle beschädigt,", "hull"),
    ("quantum_fuel", "below", "20", "Quantumtreibstoff niedrig,", "quantum_fuel"),
    ("warn_missile", "differs", "Ruhig", "Achtung, Rakete!", ""),
    ("warn_hit", "differs", "Ruhig", "Wir werden beschossen.", ""),
    ("event:quantum_start", "", "", "Quantumreise gestartet. Ankunft in", "quantum_eta"),
    ("event:quantum_end", "", "", "Quantumreise beendet.", ""),
    ("event:ingame", "", "", "Willkommen Citizen, du bist auf Shard", "shard_id"),
    ("event:enter_seat", "", "", "Willkommen an Bord.", ""),
    ("event:death", "", "", "Du bist gestorben.", ""),
];

fn default_parts(text: &str, sensor: &str) -> Vec<Part> {
    let mut parts = vec![Part::Text(text.into())];
    if !sensor.is_empty() {
        parts.push(Part::Sensor(sensor.into()));
    }
    parts
}

/// Wandelt "Text + Wert mitsprechen" (auch mit {wert}) in Bausteine um.
fn migrate_rule(rule: &mut AlertRule) -> bool {
    if !rule.parts.is_empty() || rule.text.is_empty() {
        return false;
    }
    let sensor = match rule.sensor_key.as_str() {
        "event:quantum_start" => "quantum_eta",
        key if key.starts_with("event:") => "",
        key => key,
    }
    .to_string();
    if rule.text.contains("{wert}") {
        for (i, piece) in rule.text.split("{wert}").enumerate() {
            if i > 0 && !sensor.is_empty() {
                rule.parts.push(Part::Sensor(sensor.clone()));
            }
            if !piece.trim().is_empty() {
                rule.parts.push(Part::Text(piece.trim().into()));
            }
        }
    } else {
        let append = if rule.say_value { sensor.as_str() } else { "" };
        rule.parts = default_parts(rule.text.trim_end(), append);
    }
    rule.text.clear();
    true
}

/// Übernimmt ältere Regeln und ergänzt neue Standardmeldungen je einmal.
fn upgrade(settings: &mut AlertSettings) -> bool {
    let mut changed = false;
    // Die erste Version merkte sich nur "ergänzt"; damals gab es noch keine Begrüßung.
    if settings.defaults_added && settings.offered_defaults.is_empty() {
        settings.offered_defaults = DEFAULT_RULES
            .iter()
            .map(|d| d.0.to_string())
            .filter(|key| key != "event:ingame")
            .collect();
    }
    // Die unveränderte Begrüßung beim Spawnen wird von der neuen abgelöst.
    let before = settings.rules.len();
    settings
        .rules
        .retain(|r| !(r.id == "default-event:spawn" && r.text == "Willkommen im Verse."));
    changed |= before != settings.rules.len();
    for rule in &mut settings.rules {
        changed |= migrate_rule(rule);
    }
    for &(sensor_key, condition, value, text, append) in DEFAULT_RULES {
        if settings.offered_defaults.iter().any(|k| k == sensor_key) {
            continue;
        }
        settings.offered_defaults.push(sensor_key.to_string());
        changed = true;
        // Eigene Regeln zum selben Auslöser gehen vor.
        if settings.rules.iter().any(|r| r.sensor_key == sensor_key) {
            continue;
        }
        settings.rules.push(AlertRule {
            id: format!("default-{sensor_key}"),
            enabled: true,
            sensor_key: sensor_key.into(),
            condition: condition.into(),
            value: value.into(),
            parts: default_parts(text, append),
            ..AlertRule::default()
        });
    }
    settings.defaults_added = true;
    changed
}

#[derive(Debug, Clone, Serialize)]
pub struct VoiceDto {
    pub id: String,
    pub name: String,
}

fn parse_number(s: &str) -> Option<f64> {
    s.trim().replace(',', ".").parse().ok()
}

fn parse_bool(s: &str) -> Option<bool> {
    match s.trim().to_lowercase().as_str() {
        "an" | "ja" | "ein" | "true" | "1" => Some(true),
        "aus" | "nein" | "false" | "0" => Some(false),
        _ => None,
    }
}

fn condition_met(rule: &AlertRule, current: &Value) -> bool {
    match rule.condition.as_str() {
        "below" | "above" => match (current.as_f64(), parse_number(&rule.value)) {
            (Some(now), Some(limit)) if rule.condition == "below" => now <= limit,
            (Some(now), Some(limit)) => now >= limit,
            _ => false,
        },
        "differs" => match current {
            Value::String(s) => s.to_lowercase() != rule.value.trim().to_lowercase(),
            _ => false,
        },
        "equals" => match current {
            Value::Bool(b) => parse_bool(&rule.value) == Some(*b),
            Value::Number(n) => n.as_f64() == parse_number(&rule.value),
            Value::String(s) => s.to_lowercase() == rule.value.trim().to_lowercase(),
            _ => false,
        },
        _ => false,
    }
}

fn spoken_value(key: &str, values: &HashMap<String, Value>) -> String {
    let unit = crate::sensors::SENSORS
        .iter()
        .find(|s| s.key == key)
        .and_then(|s| s.unit);
    let value = match values.get(key) {
        None | Some(Value::Null) => return "unbekannt".to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => if *b { "an" } else { "aus" }.to_string(),
        Some(other) => match other.as_f64() {
            // Ankunftszeiten ohne Nachkommastellen
            Some(n) if unit == Some("s") => format!("{}", n.round()),
            _ => other.to_string().trim_end_matches(".0").replace('.', ","),
        },
    };
    match unit {
        Some("%") => format!("{value} Prozent"),
        Some("°C") => format!("{value} Grad"),
        Some("s") => format!("{value} Sekunden"),
        Some(other) => format!("{value} {other}"),
        None => value,
    }
}

/// Setzt die Bausteine mit den zuletzt bekannten Werten zu einem Satz zusammen.
fn render(rule: &AlertRule, values: &HashMap<String, Value>) -> String {
    let mut out = String::new();
    for part in &rule.parts {
        let piece = match part {
            Part::Text(t) => t.trim().to_string(),
            Part::Sensor(key) => spoken_value(key, values),
        };
        if piece.is_empty() {
            continue;
        }
        if !out.is_empty() && !piece.starts_with(['.', ',', '!', '?']) {
            out.push(' ');
        }
        out.push_str(&piece);
    }
    out
}

/// Alle Meldungen, deren Auslöser "event:<name>" gerade eingetreten ist.
fn texts_for_events(
    rules: &[AlertRule],
    events: &[&str],
    values: &HashMap<String, Value>,
) -> Vec<String> {
    events
        .iter()
        .flat_map(|event| {
            rules.iter().filter(move |r| {
                r.enabled && r.sensor_key.strip_prefix("event:") == Some(*event)
            })
        })
        .map(|r| render(r, values))
        .filter(|text| !text.is_empty())
        .collect()
}

/// So viele Sekunden vor der Ankunft gilt die Quantumreise als beendet.
const ARRIVAL_SECONDS: f64 = 5.0;

/// Meldet Start und Ende einer Quantumreise je einmal pro Flug.
#[derive(Default)]
struct QuantumTrip {
    started: bool,
    ended: bool,
}

impl QuantumTrip {
    fn update(&mut self, values: &HashMap<String, Value>) -> Option<&'static str> {
        // Ohne Quantumstatus im Paket bleibt der bisherige Zustand.
        let state = values.get("quantum_state")?;
        if state.as_str() != Some("Quantumflug") {
            *self = Self::default();
            return None;
        }
        let eta = values.get("quantum_eta")?.as_f64()?;
        if !self.started && eta > ARRIVAL_SECONDS {
            self.started = true;
            return Some("quantum_start");
        }
        // Ohne gesehenen Start (App mitten im Flug geöffnet) wird auch das Ende gemeldet.
        if !self.ended && eta > 0.0 && eta <= ARRIVAL_SECONDS {
            self.ended = true;
            return Some("quantum_end");
        }
        None
    }
}

#[derive(Default)]
struct RuleState {
    active: bool,
    last_fired: Option<Instant>,
}

/// Meldet eine Regel nur beim Eintreten der Bedingung, nicht bei jedem Datenpaket.
#[derive(Default)]
pub struct AlertEngine {
    states: HashMap<String, RuleState>,
    quantum: QuantumTrip,
    welcomed: bool,
    /// Letzter bekannter Stand aller Werte, für die Sensor-Bausteine
    latest: HashMap<String, Value>,
}

impl AlertEngine {
    pub fn evaluate(
        &mut self,
        rules: &[AlertRule],
        values: &HashMap<String, Value>,
        now: Instant,
    ) -> Vec<String> {
        self.remember(values);
        let mut events: Vec<&str> = self.quantum.update(values).into_iter().collect();
        // Im Spiel, sobald die Gesundheit einen Wert liefert; im Menü wird zurückgesetzt.
        if values.get("game_state").and_then(Value::as_str) == Some("Menü") {
            self.welcomed = false;
        } else if !self.welcomed && values.get("health").is_some_and(Value::is_number) {
            self.welcomed = true;
            events.push("ingame");
        }
        let mut out = texts_for_events(rules, &events, &self.latest);
        for rule in rules.iter().filter(|r| r.enabled) {
            // Fehlt der Wert in diesem Paket, bleibt der bisherige Zustand.
            let Some(current) = values.get(&rule.sensor_key) else {
                continue;
            };
            let state = self.states.entry(rule.id.clone()).or_default();
            if !condition_met(rule, current) {
                state.active = false;
                continue;
            }
            let paused = state
                .last_fired
                .is_some_and(|t| now.duration_since(t) < REPEAT_PAUSE);
            if !state.active && !paused {
                state.active = true;
                state.last_fired = Some(now);
                let text = render(rule, &self.latest);
                if !text.is_empty() {
                    out.push(text);
                }
            }
        }
        out
    }

    pub fn remember(&mut self, values: &HashMap<String, Value>) {
        self.latest
            .extend(values.iter().map(|(k, v)| (k.clone(), v.clone())));
    }

    pub fn reset(&mut self) {
        self.states.clear();
        self.quantum = QuantumTrip::default();
        self.welcomed = false;
    }
}

struct SpeechJob {
    text: String,
    voice: String,
    output_device: String,
    volume: f64,
    rate: f64,
}

pub struct AlertManager {
    settings: Mutex<AlertSettings>,
    engine: Mutex<AlertEngine>,
    speech_tx: SyncSender<SpeechJob>,
}

fn settings_path() -> PathBuf {
    crate::config::config_file_path().with_file_name("alerts.json")
}

impl AlertManager {
    /// `on_error` bekommt Fehler der Sprachausgabe für das Protokoll.
    pub fn new(on_error: impl Fn(String) + Send + 'static) -> Arc<Self> {
        // Eine unlesbare Datei wird nicht mit Standardwerten überschrieben.
        let stored = std::fs::read_to_string(settings_path()).ok();
        let parsed: Option<AlertSettings> =
            stored.as_deref().and_then(|raw| serde_json::from_str(raw).ok());
        let writable = stored.is_none() || parsed.is_some();
        let mut settings = parsed.unwrap_or_default();
        let upgraded = upgrade(&mut settings);

        // Ein eigener Thread, damit sich Meldungen nicht überlagern.
        let (speech_tx, speech_rx) = sync_channel::<SpeechJob>(8);
        std::thread::spawn(move || {
            for job in speech_rx {
                let result = windows_tts::synthesize(&job.text, &job.voice, job.volume, job.rate)
                    .and_then(|wav| crate::audio::play(wav, &job.output_device));
                if let Err(err) = result {
                    on_error(format!("Sprachwarnung: {err}"));
                }
            }
        });

        let manager = Arc::new(Self {
            settings: Mutex::new(settings),
            engine: Mutex::new(AlertEngine::default()),
            speech_tx,
        });
        if upgraded && writable {
            // Scheitert das Speichern, werden sie beim nächsten Start erneut ergänzt.
            let _ = manager.save(manager.settings());
        }
        manager
    }

    pub fn settings(&self) -> AlertSettings {
        self.settings.lock().unwrap().clone()
    }

    pub fn save(&self, settings: AlertSettings) -> Result<(), String> {
        let path = settings_path();
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).map_err(|e| format!("Ordner fehlt: {e}"))?;
        }
        let json = serde_json::to_string_pretty(&settings).map_err(|e| e.to_string())?;
        std::fs::write(path, json)
            .map_err(|e| format!("Warnungen konnten nicht gespeichert werden: {e}"))?;
        *self.settings.lock().unwrap() = settings;
        Ok(())
    }

    pub fn speak(&self, text: &str) -> Result<(), String> {
        let s = self.settings();
        self.speech_tx
            .try_send(SpeechJob {
                text: text.to_string(),
                voice: s.voice,
                output_device: s.output_device,
                volume: s.volume,
                rate: s.rate,
            })
            .map_err(|_| "Sprachausgabe ist noch beschäftigt.".to_string())
    }

    /// Prüft neue Telemetriewerte und liest fällige Meldungen vor.
    pub fn process(&self, values: &HashMap<String, Value>) -> Vec<String> {
        let settings = self.settings();
        if !settings.enabled {
            let mut engine = self.engine.lock().unwrap();
            engine.remember(values);
            engine.reset();
            return Vec::new();
        }
        let due = self
            .engine
            .lock()
            .unwrap()
            .evaluate(&settings.rules, values, Instant::now());
        for text in &due {
            let _ = self.speak(text);
        }
        due
    }

    /// Liest die Meldungen zu Spielereignissen vor.
    pub fn process_events(&self, events: &[&str]) -> Vec<String> {
        let settings = self.settings();
        if !settings.enabled {
            return Vec::new();
        }
        let due = texts_for_events(&settings.rules, events, &self.engine.lock().unwrap().latest);
        for text in &due {
            let _ = self.speak(text);
        }
        due
    }

    /// Nach einem Verbindungsabbruch darf jede Regel wieder melden.
    pub fn reset(&self) {
        let mut engine = self.engine.lock().unwrap();
        engine.reset();
        engine.latest.clear();
    }

    /// Liest eine Warnung zur Probe vor.
    pub fn preview(&self, rule: &AlertRule) -> Result<(), String> {
        let mut values = self.engine.lock().unwrap().latest.clone();
        // Ohne laufendes Spiel dient der Schwellwert als Beispiel.
        if let Some(limit) = parse_number(&rule.value) {
            values
                .entry(rule.sensor_key.clone())
                .or_insert_with(|| limit.into());
        }
        let text = render(rule, &values);
        if text.is_empty() {
            return Err("Die Warnung hat noch keinen Inhalt.".to_string());
        }
        self.speak(&text)
    }
}

#[cfg(windows)]
pub mod windows_tts {
    use super::VoiceDto;
    use windows::core::HSTRING;
    use windows::Media::SpeechSynthesis::SpeechSynthesizer;
    use windows::Storage::Streams::DataReader;

    fn err(e: windows::core::Error) -> String {
        format!("Windows-Sprachausgabe: {}", e.message())
    }

    pub fn voices() -> Result<Vec<VoiceDto>, String> {
        let mut out = Vec::new();
        for v in SpeechSynthesizer::AllVoices().map_err(err)? {
            out.push(VoiceDto {
                id: v.Id().map_err(err)?.to_string(),
                name: format!(
                    "{} ({})",
                    v.DisplayName().map_err(err)?,
                    v.Language().map_err(err)?
                ),
            });
        }
        Ok(out)
    }

    /// Liefert den gesprochenen Text als WAV-Datei im Speicher.
    pub fn synthesize(text: &str, voice: &str, volume: f64, rate: f64) -> Result<Vec<u8>, String> {
        let synth = SpeechSynthesizer::new().map_err(err)?;
        if !voice.is_empty() {
            for v in SpeechSynthesizer::AllVoices().map_err(err)? {
                if v.Id().map_err(err)? == voice {
                    synth.SetVoice(&v).map_err(err)?;
                    break;
                }
            }
        }
        let options = synth.Options().map_err(err)?;
        options.SetAudioVolume(volume.clamp(0.0, 1.0)).map_err(err)?;
        options.SetSpeakingRate(rate.clamp(0.5, 2.0)).map_err(err)?;

        let stream = synth
            .SynthesizeTextToStreamAsync(&HSTRING::from(text))
            .map_err(err)?
            .join()
            .map_err(err)?;
        let size = stream.Size().map_err(err)? as u32;
        let reader = DataReader::CreateDataReader(&stream.GetInputStreamAt(0).map_err(err)?)
            .map_err(err)?;
        reader.LoadAsync(size).map_err(err)?.join().map_err(err)?;
        let mut bytes = vec![0u8; size as usize];
        reader.ReadBytes(&mut bytes).map_err(err)?;
        Ok(bytes)
    }
}

#[cfg(not(windows))]
pub mod windows_tts {
    use super::VoiceDto;

    pub fn voices() -> Result<Vec<VoiceDto>, String> {
        Ok(Vec::new())
    }

    pub fn synthesize(_: &str, _: &str, _: f64, _: f64) -> Result<Vec<u8>, String> {
        Err("Die Sprachausgabe gibt es nur unter Windows.".to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    fn rule(sensor: &str, condition: &str, value: &str, text: &str) -> AlertRule {
        AlertRule {
            id: "r1".into(),
            enabled: true,
            sensor_key: sensor.into(),
            condition: condition.into(),
            value: value.into(),
            parts: vec![Part::Text(text.into())],
            ..AlertRule::default()
        }
    }

    fn values(key: &str, v: Value) -> HashMap<String, Value> {
        HashMap::from([(key.to_string(), v)])
    }

    #[test]
    fn speaks_once_when_value_drops_to_limit() {
        let rules = [rule("thirst", "below", "20", "Ich habe Durst.")];
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        assert!(engine.evaluate(&rules, &values("thirst", json!(21.0)), t).is_empty());
        assert_eq!(
            engine.evaluate(&rules, &values("thirst", json!(20.0)), t),
            vec!["Ich habe Durst."]
        );
        assert!(engine.evaluate(&rules, &values("thirst", json!(19.0)), t).is_empty());
    }

    #[test]
    fn speaks_again_after_recovery_and_pause() {
        let rules = [rule("thirst", "below", "20", "Durst")];
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        let low = values("thirst", json!(10.0));
        let high = values("thirst", json!(90.0));
        assert_eq!(engine.evaluate(&rules, &low, t).len(), 1);
        engine.evaluate(&rules, &high, t);
        assert!(engine.evaluate(&rules, &low, t + Duration::from_secs(5)).is_empty());
        assert_eq!(engine.evaluate(&rules, &low, t + Duration::from_secs(31)).len(), 1);
    }

    #[test]
    fn handles_above_and_equals() {
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        assert_eq!(
            engine.evaluate(&[rule("g", "above", "4,5", "G")], &values("g", json!(6.0)), t),
            vec!["G"]
        );
        engine.reset();
        assert_eq!(
            engine.evaluate(&[rule("m", "equals", "an", "Menü")], &values("m", json!(true)), t),
            vec!["Menü"]
        );
    }

    #[test]
    fn renders_text_and_sensor_blocks() {
        let mut r = rule("thirst", "below", "20", "Du bist auf");
        r.parts.push(Part::Sensor("shard".into()));
        r.parts.push(Part::Text(", Durst bei".into()));
        r.parts.push(Part::Sensor("thirst".into()));
        r.parts.push(Part::Sensor("health".into()));
        let v = HashMap::from([
            ("shard".to_string(), json!("eu-west-01")),
            ("thirst".to_string(), json!(17.5)),
        ]);
        assert_eq!(
            render(&r, &v),
            "Du bist auf eu-west-01, Durst bei 17,5 Prozent unbekannt"
        );
    }

    #[test]
    fn speaks_for_matching_events_only() {
        let rules = [rule("event:death", "", "", "Autsch")];
        let none = HashMap::new();
        assert_eq!(texts_for_events(&rules, &["spawn", "death"], &none), vec!["Autsch"]);
        assert!(texts_for_events(&rules, &["spawn"], &none).is_empty());
    }

    #[test]
    fn adds_default_rules_only_once_and_keeps_own_rules() {
        let mut s = AlertSettings::default();
        s.rules.push(rule("thirst", "below", "50", "Meine Regel"));
        assert!(upgrade(&mut s));
        assert_eq!(s.rules.len(), DEFAULT_RULES.len());
        assert_eq!(s.rules.iter().filter(|r| r.sensor_key == "thirst").count(), 1);
        s.rules.clear();
        assert!(!upgrade(&mut s));
        assert!(s.rules.is_empty());
    }

    #[test]
    fn upgrade_replaces_spawn_welcome_and_converts_old_rules() {
        let old = |id: &str, key: &str, text: &str, say_value: bool| AlertRule {
            id: id.into(),
            sensor_key: key.into(),
            text: text.into(),
            say_value,
            ..AlertRule::default()
        };
        let mut s = AlertSettings {
            defaults_added: true,
            rules: vec![
                old("default-event:spawn", "event:spawn", "Willkommen im Verse.", false),
                old("a", "hunger", "nahrung bei ", true),
                old("b", "thirst", "Durst {wert} jetzt", false),
            ],
            ..AlertSettings::default()
        };
        assert!(upgrade(&mut s));
        let keys: Vec<_> = s.rules.iter().map(|r| r.sensor_key.as_str()).collect();
        assert_eq!(keys, ["hunger", "thirst", "event:ingame"]);
        assert_eq!(s.rules[0].parts, default_parts("nahrung bei", "hunger"));
        assert_eq!(
            s.rules[1].parts,
            [
                Part::Text("Durst".into()),
                Part::Sensor("thirst".into()),
                Part::Text("jetzt".into())
            ]
        );
        assert!(!upgrade(&mut s));
    }

    #[test]
    fn welcomes_once_until_back_in_menu() {
        let rules = [rule("event:ingame", "", "", "Willkommen")];
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        let alive = values("health", json!(100.0));
        assert_eq!(engine.evaluate(&rules, &alive, t), vec!["Willkommen"]);
        assert!(engine.evaluate(&rules, &alive, t).is_empty());
        engine.evaluate(&rules, &values("game_state", json!("Menü")), t);
        assert_eq!(engine.evaluate(&rules, &alive, t), vec!["Willkommen"]);
    }

    #[test]
    fn default_rules_use_known_sensors() {
        for (key, ..) in DEFAULT_RULES {
            assert!(
                key.starts_with("event:") || crate::sensors::SENSORS.iter().any(|s| s.key == *key),
                "unbekannt: {key}"
            );
        }
    }

    #[test]
    fn differs_matches_any_other_text_state() {
        let r = rule("warn_hit", "differs", "Ruhig", "x");
        assert!(!condition_met(&r, &json!("Ruhig")));
        assert!(condition_met(&r, &json!("Alarm")));
        assert!(!condition_met(&r, &Value::Null));
    }

    #[test]
    fn announces_quantum_start_and_arrival_once_per_trip() {
        let mut start = rule("event:quantum_start", "", "", "Ankunft in");
        start.parts.push(Part::Sensor("quantum_eta".into()));
        let mut end = rule("event:quantum_end", "", "", "Quantumreise beendet.");
        end.id = "r2".into();
        let rules = [start, end];
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        let mut frame = |state: &str, eta: f64| {
            let v = HashMap::from([
                ("quantum_state".to_string(), json!(state)),
                ("quantum_eta".to_string(), json!(eta)),
            ]);
            engine.evaluate(&rules, &v, t)
        };
        assert!(frame("Spoolt auf", 40.0).is_empty());
        assert_eq!(frame("Quantumflug", 41.6), vec!["Ankunft in 42 Sekunden"]);
        assert!(frame("Quantumflug", 20.0).is_empty());
        assert_eq!(frame("Quantumflug", 4.9), vec!["Quantumreise beendet."]);
        assert!(frame("Quantumflug", 2.0).is_empty());
        frame("Abkühlen", 0.0);
        assert_eq!(frame("Quantumflug", 10.0), vec!["Ankunft in 10 Sekunden"]);
    }

    #[test]
    fn ignores_disabled_rules_and_missing_values() {
        let mut disabled = rule("thirst", "below", "20", "Durst");
        disabled.enabled = false;
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        assert!(engine.evaluate(&[disabled], &values("thirst", json!(1.0)), t).is_empty());
        let rules = [rule("thirst", "below", "20", "Durst")];
        assert!(engine.evaluate(&rules, &values("health", json!(1.0)), t).is_empty());
    }

    /// Echter Aufruf der Windows-Stimmen, ohne Ton abzuspielen.
    #[cfg(windows)]
    #[test]
    fn windows_voice_produces_wav() {
        let voices = windows_tts::voices().unwrap();
        for v in &voices {
            println!("Stimme: {}", v.name);
        }
        let wav = windows_tts::synthesize("Ich habe Durst.", &voices[0].id, 1.0, 1.0).unwrap();
        assert!(wav.starts_with(b"RIFF") && wav.len() > 1000);
    }
}
