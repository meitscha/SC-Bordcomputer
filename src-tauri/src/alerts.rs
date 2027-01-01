//! Lokale Sprachwarnungen: Regeln auf Telemetriewerte, vorgelesen von der
//! Windows-Sprachausgabe. Braucht weder Home Assistant noch MQTT.

use serde::{Deserialize, Serialize};
use serde_json::Value;
use std::collections::HashMap;
use std::path::PathBuf;
use std::sync::mpsc::{sync_channel, SyncSender};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

/// Übliche Sperrzeit in Sekunden, bevor dieselbe Sensorwarnung erneut spricht
/// (gegen Flattern am Schwellwert). Ereignisse haben ohne Angabe keine.
const REPEAT_PAUSE: u32 = 30;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertRule {
    pub id: String,
    /// Eigene Überschrift; leer = aus Auslöser und Bedingung gebildet
    pub name: String,
    pub enabled: bool,
    pub sensor_key: String,
    /// "below", "above", "equals", "differs", "greater", "less", "not_greater" oder
    /// "not_less"; bei Ereignissen auch leer
    pub condition: String,
    pub value: String,
    /// Weitere Bedingungen, alle müssen zutreffen.
    pub also: Vec<Condition>,
    /// Sekunden Wartezeit vor der Ansage, 0 = sofort.
    pub delay: u32,
    /// Sekunden, bis dieselbe Regel wieder sprechen darf; ohne Angabe gilt der Standard.
    pub pause: Option<u32>,
    /// Nur bei Ereignissen: dieser Sensor wird mit der Bedingung verglichen.
    pub check_key: String,
    /// Bausteine, die nacheinander gesprochen werden
    pub parts: Vec<Part>,
    /// Tastenkürzel, das diese Warnung ansagt (Windows-Tastencodes), leer = keins
    pub hotkey: Vec<u16>,
    /// Nur noch zum Übernehmen älterer Regeln in Bausteine
    pub text: String,
    pub say_value: bool,
}

/// Eine "und"-Zeile
#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Condition {
    /// Anderer Sensor als beim Auslöser, leer = derselbe Wert
    pub sensor_key: String,
    /// Wie bei der Regel
    pub condition: String,
    pub value: String,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(tag = "kind", content = "value", rename_all = "lowercase")]
pub enum Part {
    Text(String),
    Sensor(String),
    /// Wie `Sensor`, Sekunden werden aber als Minuten und Sekunden gesprochen.
    Minutes(String),
    /// Wie `Sensor`, Zahlen werden aber ohne Nachkommastellen gesprochen.
    Whole(String),
    /// Spricht die eingestellte Grenze der Regel.
    Limit(String),
}

impl Default for AlertRule {
    fn default() -> Self {
        Self {
            id: String::new(),
            name: String::new(),
            enabled: false,
            sensor_key: String::new(),
            condition: String::new(),
            value: String::new(),
            also: Vec::new(),
            delay: 0,
            pause: None,
            check_key: String::new(),
            parts: Vec::new(),
            hotkey: Vec::new(),
            text: String::new(),
            say_value: true,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AlertSettings {
    /// Hauptschalter: Ist er aus, sagt die App gar nichts, auch nicht per Taste oder Testknopf.
    pub enabled: bool,
    /// Tastenkürzel zum Ein- und Ausschalten (Windows-Tastencodes), leer = keins
    pub hotkey: Vec<u16>,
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
    /// Die Standardstimme wird nur einmal gesetzt, eine spätere Wahl bleibt.
    pub default_voice_set: bool,
}

impl Default for AlertSettings {
    fn default() -> Self {
        Self {
            enabled: true,
            hotkey: Vec::new(),
            voice: String::new(),
            output_device: String::new(),
            volume: 1.0,
            rate: 1.0,
            rules: Vec::new(),
            defaults_added: false,
            offered_defaults: Vec::new(),
            default_voice_set: false,
        }
    }
}

/// „Josefine, weiblich“ von Phonon
const DEFAULT_VOICE: &str = "phonon:yadpmqsHVrYC0NJp";

// „Wörs“, damit die Sprachausgabe „Verse“ richtig ausspricht.
const WELCOME: &str = "O Seven Citizen, du bist auf einem Shard in";

/// Die Begrüßung nennt Region und Aufenthaltsort.
fn welcome_parts() -> Vec<Part> {
    let mut parts = default_parts(WELCOME, "shard_region");
    parts.extend(default_parts("und befindest dich auf", "location"));
    parts
}

/// (Auslöser, Bedingung, Wert, Text, angehängter Sensor)
const DEFAULT_RULES: &[(&str, &str, &str, &str, &str)] = &[
    ("event:ingame", "", "", WELCOME, "shard_region"),
    ("health", "below", "20", "Leben bei {wert} Prozent", "health"),
    ("thirst", "below", "20", "Achtung, Hydration bei {wert} Prozent, du solltest etwas trinken.", "thirst"),
    ("warn_missile", "differs", "Ruhig", "Achtung, Rakete!", ""),
    ("warn_hit", "differs", "Ruhig", "Wir werden beschossen.", ""),
    ("event:quantum_start", "", "", "Ankunft in", "quantum_eta"),
    ("event:quantum_end", "", "", "Quantumreise beendet.", ""),
];

fn default_parts(text: &str, sensor: &str) -> Vec<Part> {
    // {wert} steht für den aktuellen Sensorwert mitten im Satz.
    if let Some((before, after)) = text.split_once("{wert}") {
        let mut parts = vec![Part::Text(before.trim().into()), Part::Sensor(sensor.into())];
        if !after.trim().is_empty() {
            parts.push(Part::Text(after.trim().into()));
        }
        return parts;
    }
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

/// Früher stand die Grenze in der Ansage, jetzt wird dort der aktuelle Wert gesprochen.
fn speak_current_value(rule: &mut AlertRule) -> bool {
    let Some(at) = rule.parts.iter().position(|p| matches!(p, Part::Limit(_))) else {
        return false;
    };
    let Part::Limit(key) = rule.parts.remove(at) else {
        return false;
    };
    let sensor = Part::Sensor(key);
    if !rule.parts.contains(&sensor) {
        rule.parts.insert(at, sensor);
    }
    true
}

fn reset(settings: &mut AlertSettings) {
    settings.rules.clear();
    settings.offered_defaults.clear();
    settings.defaults_added = false;
    upgrade(settings);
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
    // Früher mitgelieferte Meldungen, die es nicht mehr gibt, verschwinden; eigene bleiben.
    let before = settings.rules.len();
    settings.rules.retain(|r| {
        r.id
            .strip_prefix("default-")
            // „Willkommen an Bord“ ist kein Standard mehr, bleibt aber, wo es schon ist.
            .is_none_or(|key| key == "event:enter_seat" || DEFAULT_RULES.iter().any(|d| d.0 == key))
    });
    changed |= before != settings.rules.len();
    for rule in &mut settings.rules {
        changed |= migrate_rule(rule);
        changed |= speak_current_value(rule);
        // Die unveränderte Begrüßung nennt jetzt die Region statt der ganzen Shard-ID.
        let old_welcome = default_parts("Willkommen Citizen, du bist auf Shard", "shard_id");
        if rule.id == "default-event:ingame" && rule.parts == old_welcome {
            rule.parts = welcome_parts();
            changed = true;
        }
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
            parts: match sensor_key {
                "event:ingame" => welcome_parts(),
                // Die Flugzeit wird in Minuten und Sekunden angesagt.
                "event:quantum_start" => vec![Part::Text(text.into()), Part::Minutes(append.into())],
                // "4 Prozent" statt "4,1 Prozent"
                _ => default_parts(text, append)
                    .into_iter()
                    .map(|p| match p {
                        Part::Sensor(key) => Part::Whole(key),
                        other => other,
                    })
                    .collect(),
            },
            // Beim Tod fällt das Leben auf 0, das ist keine Warnung mehr.
            also: if sensor_key == "health" {
                vec![Condition { condition: "differs".into(), value: "0".into(), ..Condition::default() }]
            } else {
                Vec::new()
            },
            // Die Begrüßung wartet, bis das Spiel wirklich da ist.
            delay: if sensor_key == "event:ingame" { 3 } else { 0 },
            ..AlertRule::default()
        });
    }
    settings.defaults_added = true;
    // "Fast beendet" zeigt seine Sekunden jetzt an und lässt sie ändern.
    for rule in &mut settings.rules {
        if rule.sensor_key == QUANTUM_END && rule.condition.is_empty() {
            rule.check_key = "quantum_eta".into();
            rule.condition = "below".into();
            rule.value = ARRIVAL_SECONDS.to_string();
            changed = true;
        }
    }
    if cfg!(phonon_bundled) && !settings.default_voice_set {
        settings.voice = DEFAULT_VOICE.into();
        settings.default_voice_set = true;
        changed = true;
    }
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

/// `latest` sind die letzten Werte aller Sensoren, für "und"-Zeilen mit eigenem Sensor.
fn condition_met(rule: &AlertRule, current: &Value, latest: &HashMap<String, Value>) -> bool {
    // Halb ausgefüllte Zeilen zählen nicht.
    rule.also
        .iter()
        .filter(|c| !c.condition.is_empty() && !c.value.trim().is_empty())
        .all(|c| {
            // Ein noch unbekannter Wert passt nie, dann bleibt die Warnung still.
            let value = if c.sensor_key.is_empty() { Some(current) } else { latest.get(&c.sensor_key) };
            value.is_some_and(|v| compare(&c.condition, &c.value, v))
        })
        && compare(&rule.condition, &rule.value, current)
}

fn compare(condition: &str, value: &str, current: &Value) -> bool {
    match condition {
        "below" | "above" | "greater" | "less" | "not_greater" | "not_less" => match (current.as_f64(), parse_number(value)) {
            (Some(now), Some(limit)) => match condition {
                "below" | "not_greater" => now <= limit,
                "above" | "not_less" => now >= limit,
                "greater" => now > limit,
                _ => now < limit,
            },
            _ => false,
        },
        "differs" => match current {
            Value::Bool(b) => parse_bool(value).is_some_and(|v| v != *b),
            Value::Number(n) => parse_number(value).is_some_and(|v| n.as_f64() != Some(v)),
            Value::String(s) => s.to_lowercase() != value.trim().to_lowercase(),
            _ => false,
        },
        "equals" => match current {
            Value::Bool(b) => parse_bool(value) == Some(*b),
            Value::Number(n) => n.as_f64() == parse_number(value),
            Value::String(s) => s.to_lowercase() == value.trim().to_lowercase(),
            _ => false,
        },
        _ => false,
    }
}

const NOT_AVAILABLE: &str = "nicht verfügbar";

/// Erst wenn sich ein Zahlenwert deutlich erholt hat (10 % der Grenze), darf die
/// Warnung wieder melden. So bleibt ein pendelnder Wert still.
fn recovered(rule: &AlertRule, current: &Value) -> bool {
    let (Some(now), Some(limit)) = (current.as_f64(), parse_number(&rule.value)) else {
        return true;
    };
    let margin = limit.abs() * 0.1;
    // Prozentwerte enden bei 100.
    let percent = crate::sensors::SENSORS
        .iter()
        .any(|s| s.key == rule.sensor_key && s.unit == Some("%"));
    match rule.condition.as_str() {
        "below" | "less" | "not_greater" if percent => now >= (limit + margin).min(100.0),
        "below" | "less" | "not_greater" => now >= limit + margin,
        "above" | "greater" | "not_less" => now <= limit - margin,
        _ => true,
    }
}

/// "sinkt auf / unter" und "steigt auf / über" melden ein Überschreiten: Liegt der
/// Wert gerade auf der anderen Seite der Grenze, kann es danach passieren.
fn beyond_limit(rule: &AlertRule, current: &Value) -> bool {
    match (current.as_f64(), parse_number(&rule.value)) {
        (Some(now), Some(limit)) => match rule.condition.as_str() {
            "below" => now > limit,
            "above" => now < limit,
            _ => false,
        },
        _ => false,
    }
}

/// Durst und Gesundheit warnen auch, wenn sie beim Einloggen schon zu niedrig sind.
fn needs_crossing(rule: &AlertRule) -> bool {
    matches!(rule.condition.as_str(), "below" | "above")
        && !matches!(rule.sensor_key.as_str(), "health" | "thirst")
}

fn spoken_value(key: &str, values: &HashMap<String, Value>) -> String {
    let unit = crate::sensors::SENSORS
        .iter()
        .find(|s| s.key == key)
        .and_then(|s| s.unit);
    let value = match values.get(key) {
        None | Some(Value::Null) => return NOT_AVAILABLE.to_string(),
        Some(Value::String(s)) => s.clone(),
        Some(Value::Bool(b)) => if *b { "an" } else { "aus" }.to_string(),
        Some(other) => match other.as_f64() {
            // Ankunftszeiten ohne Nachkommastellen
            Some(n) if unit == Some("s") => format!("{}", n.round()),
            _ => other.to_string().trim_end_matches(".0").replace('.', ","),
        },
    };
    // Nur Zeiten werden mit Einheit gesprochen; andere schreibt man als Text dazu.
    match unit {
        Some("s") => format!("{value} Sekunden"),
        _ => value,
    }
}

/// 4.1 → "4"; ein Rest über 0 wird nicht zu "0" gerundet.
fn spoken_whole(n: f64) -> String {
    if n > 0.0 && n < 0.5 {
        return "unter 1".to_string();
    }
    format!("{}", n.round() as i64)
}

/// 266 → "4 Minuten und 26 Sekunden"
fn spoken_minutes(seconds: f64) -> String {
    let total = seconds.round().max(0.0) as u64;
    let count = |n: u64, one: &str, many: &str| format!("{n} {}", if n == 1 { one } else { many });
    let (min, sec) = (total / 60, total % 60);
    let seconds = count(sec, "Sekunde", "Sekunden");
    match (min, sec) {
        (0, _) => seconds,
        (_, 0) => count(min, "Minute", "Minuten"),
        _ => format!("{} und {seconds}", count(min, "Minute", "Minuten")),
    }
}

/// Setzt die Bausteine mit den zuletzt bekannten Werten zu einem Satz zusammen.
fn render(rule: &AlertRule, values: &HashMap<String, Value>) -> String {
    let mut out = String::new();
    for part in &rule.parts {
        let piece = match part {
            Part::Text(t) => t.trim().to_string(),
            // Noch nicht ausgewählte Bausteine bleiben stumm.
            Part::Sensor(key) | Part::Minutes(key) | Part::Whole(key) if key.is_empty() => String::new(),
            Part::Sensor(key) | Part::Limit(key) => spoken_value(key, values),
            Part::Minutes(key) => values
                .get(key)
                .and_then(Value::as_f64)
                .map_or_else(|| spoken_value(key, values), spoken_minutes),
            Part::Whole(key) => values
                .get(key)
                .and_then(Value::as_f64)
                .map_or_else(|| spoken_value(key, values), spoken_whole),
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
fn rules_for_events<'a>(
    rules: &'a [AlertRule],
    events: &[&str],
    values: &HashMap<String, Value>,
) -> Vec<&'a AlertRule> {
    events
        .iter()
        .flat_map(|event| {
            rules.iter().filter(move |r| {
                r.enabled && r.sensor_key.strip_prefix("event:") == Some(*event)
            })
        })
        // Mit Bedingung zählt das Ereignis nur, wenn der gewählte Wert gerade passt.
        .filter(|r| {
            r.condition.is_empty()
                || r.check_key.is_empty()
                || values.get(&r.check_key).is_some_and(|v| condition_met(r, v, values))
        })
        .collect()
}

#[cfg(test)]
fn texts_for_events(
    rules: &[AlertRule],
    events: &[&str],
    values: &HashMap<String, Value>,
) -> Vec<String> {
    let mut engine = AlertEngine::default();
    engine.remember(values);
    engine.events(rules, events, Instant::now())
}

/// Vorgabe, wie viele Sekunden vor der Ankunft "fast beendet" gemeldet wird.
const ARRIVAL_SECONDS: f64 = 3.0;
/// Dieses Ereignis hat keinen festen Zeitpunkt, es folgt der Bedingung der Regel.
const QUANTUM_END: &str = "event:quantum_end";

/// Meldet den Start einer Quantumreise einmal pro Flug.
#[derive(Default)]
struct QuantumTrip {
    /// Vor dem Flug gesehen; beim Verbinden mitten im Flug ist es kein Start.
    ready: bool,
    started: bool,
}

impl QuantumTrip {
    fn update(&mut self, values: &HashMap<String, Value>) -> Option<&'static str> {
        // Ohne Quantumstatus im Paket bleibt der bisherige Zustand.
        let state = values.get("quantum_state")?;
        if state.as_str() != Some("Quantumflug") {
            *self = Self { ready: true, started: false };
            return None;
        }
        let eta = values.get("quantum_eta")?.as_f64()?;
        if self.ready && !self.started && eta > ARRIVAL_SECONDS {
            self.started = true;
            return Some("quantum_start");
        }
        None
    }
}

#[derive(Default)]
struct RuleState {
    active: bool,
    /// Lag der Wert schon auf der anderen Seite der Grenze? Nur dann kann er sie überschreiten.
    was_beyond: bool,
    last_fired: Option<Instant>,
}

impl RuleState {
    /// Läuft die Sperrzeit der Regel noch?
    fn paused(&self, rule: &AlertRule, now: Instant) -> bool {
        let usual = if rule.sensor_key.starts_with("event:") { 0 } else { REPEAT_PAUSE };
        let pause = Duration::from_secs(u64::from(rule.pause.unwrap_or(usual)));
        self.last_fired.is_some_and(|t| now.duration_since(t) < pause)
    }
}

/// Meldet eine Regel nur beim Eintreten der Bedingung, nicht bei jedem Datenpaket.
#[derive(Default)]
pub struct AlertEngine {
    states: HashMap<String, RuleState>,
    quantum: QuantumTrip,
    welcomed: bool,
    /// Letzter bekannter Stand aller Werte, für die Sensor-Bausteine
    latest: HashMap<String, Value>,
    /// Verzögerte Ansagen: Kennung der Regel und Zeitpunkt
    pending: Vec<(String, Instant)>,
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
        if self.latest.get("game_state").and_then(Value::as_str) == Some("Menü") {
            self.pending.clear();
        }
        let mut out = self.events(rules, &events, now);
        out.extend(self.quantum_end(rules, values, now));
        for rule in rules.iter().filter(|r| r.enabled) {
            // Fehlt der Wert in diesem Paket, bleibt der bisherige Zustand.
            let Some(current) = values.get(&rule.sensor_key) else {
                continue;
            };
            let state = self.states.entry(rule.id.clone()).or_default();
            if !condition_met(rule, current, &self.latest) {
                // Erholt sich der Wert in der Wartezeit, entfällt die Ansage.
                if let Some(at) = self.pending.iter().position(|(id, _)| *id == rule.id) {
                    self.pending.remove(at);
                    *state = RuleState::default();
                }
                if recovered(rule, current) {
                    state.active = false;
                }
                // Springt der Wert an der Bedingung vorbei (1000 m, dann neues Schiff am
                // Boden), ist das Überschreiten vorbei und zählt beim Abheben nicht mehr.
                if current.is_number() {
                    state.was_beyond = beyond_limit(rule, current);
                }
                continue;
            }
            // Beim Abheben liegt die Höhe auch unter 200 m, gesunken ist sie aber nicht.
            if needs_crossing(rule) && !state.was_beyond {
                continue;
            }
            if !state.active && !state.paused(rule, now) {
                state.active = true;
                state.last_fired = Some(now);
                self.emit(rule, now, &mut out);
            }
        }
        out
    }

    /// "Fast beendet": einmal je Flug, sobald die Bedingung der Regel erfüllt ist.
    fn quantum_end(
        &mut self,
        rules: &[AlertRule],
        values: &HashMap<String, Value>,
        now: Instant,
    ) -> Vec<String> {
        let mut out = Vec::new();
        let Some(flight) = values.get("quantum_state").map(|s| s.as_str() == Some("Quantumflug"))
        else {
            return out;
        };
        for rule in rules.iter().filter(|r| r.enabled && r.sensor_key == QUANTUM_END) {
            let state = self.states.entry(rule.id.clone()).or_default();
            if !flight {
                state.active = false;
                state.was_beyond = false;
                continue;
            }
            // Eine Restzeit von 0 heißt "noch nicht berechnet" und zählt nicht.
            let met = values.get(&rule.check_key).is_some_and(|v| {
                (rule.check_key != "quantum_eta" || v.as_f64().is_some_and(|n| n > 0.0))
                    && condition_met(rule, v, &self.latest)
            });
            // Die Restzeit muss in diesem Flug schon über der Grenze gelegen haben.
            if let Some(v) = values.get(&rule.check_key) {
                state.was_beyond |= beyond_limit(rule, v);
            }
            if met && !state.active && (state.was_beyond || !needs_crossing(rule)) {
                // Auch in der Sperrzeit gilt der Flug als gemeldet, sonst käme die Ansage zu spät.
                state.active = true;
                if !state.paused(rule, now) {
                    state.last_fired = Some(now);
                    self.emit(rule, now, &mut out);
                }
            }
        }
        out
    }

    /// Sagt die Regel sofort an oder merkt sie für später vor.
    fn emit(&mut self, rule: &AlertRule, now: Instant, out: &mut Vec<String>) {
        if rule.delay > 0 {
            if !self.pending.iter().any(|(id, _)| *id == rule.id) {
                let at = now + Duration::from_secs(u64::from(rule.delay));
                self.pending.push((rule.id.clone(), at));
            }
            return;
        }
        let text = render(rule, &self.latest);
        if !text.is_empty() {
            out.push(text);
        }
    }

    pub fn events(&mut self, rules: &[AlertRule], events: &[&str], now: Instant) -> Vec<String> {
        let mut out = Vec::new();
        for rule in rules_for_events(rules, events, &self.latest) {
            let state = self.states.entry(rule.id.clone()).or_default();
            if rule.sensor_key != QUANTUM_END {
                if state.paused(rule, now) {
                    continue;
                }
                state.last_fired = Some(now);
            }
            self.emit(rule, now, &mut out);
        }
        out
    }

    /// Verzögerte Ansagen, deren Zeit gekommen ist, mit den Werten von jetzt.
    pub fn delayed(&mut self, rules: &[AlertRule], now: Instant) -> Vec<String> {
        let (ready, waiting): (Vec<_>, Vec<_>) =
            std::mem::take(&mut self.pending).into_iter().partition(|(_, at)| *at <= now);
        self.pending = waiting;
        let flying = self.latest.get("quantum_state").and_then(Value::as_str) == Some("Quantumflug");
        ready
            .iter()
            // Inzwischen gelöschte oder abgehakte Regeln bleiben still.
            .filter_map(|(id, _)| rules.iter().find(|r| r.id == *id && r.enabled))
            // Eine abgebrochene Quantumreise braucht keine Ankunftszeit mehr.
            .filter(|r| r.sensor_key != "event:quantum_start" || flying)
            .map(|r| render(r, &self.latest))
            .filter(|text| !text.is_empty())
            .collect()
    }

    pub fn remember(&mut self, values: &HashMap<String, Value>) {
        self.latest
            .extend(values.iter().map(|(k, v)| (k.clone(), v.clone())));
    }

    pub fn reset(&mut self) {
        self.states.clear();
        self.quantum = QuantumTrip::default();
        self.welcomed = false;
        self.pending.clear();
    }
}

struct SpeechJob {
    text: String,
    voice: String,
    output_device: String,
    volume: f64,
    rate: f64,
}

/// Im Menü gelten die zuletzt gesehenen Werte nicht mehr.
fn preview_values(latest: &HashMap<String, Value>) -> HashMap<String, Value> {
    if latest.get("game_state").and_then(Value::as_str) == Some("Menü") {
        return HashMap::new();
    }
    latest.clone()
}

pub struct AlertManager {
    settings: Mutex<AlertSettings>,
    engine: Mutex<AlertEngine>,
    speech_tx: SyncSender<SpeechJob>,
    log: Logger,
}

/// Nimmt Stufe und Text für das Protokoll entgegen.
type Logger = Arc<dyn Fn(&'static str, String) + Send + Sync>;

fn settings_path() -> PathBuf {
    crate::config::config_file_path().with_file_name("alerts.json")
}

impl AlertManager {
    /// `log` bekommt jede Ansage und jeden Fehler der Sprachausgabe.
    pub fn new(log: impl Fn(&'static str, String) + Send + Sync + 'static) -> Arc<Self> {
        let log: Logger = Arc::new(log);
        let thread_log = log.clone();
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
                // Windows rechnet die Lautstärke selbst ein, bei Phonon macht es die Ausgabe.
                let result = if let Some(voice) = job.voice.strip_prefix(crate::phonon::PREFIX) {
                    crate::phonon::synthesize(&job.text, voice)
                        .and_then(|wav| crate::audio::play(wav, &job.output_device, job.volume))
                } else {
                    windows_tts::synthesize(&job.text, &job.voice, job.volume, job.rate)
                        .and_then(|wav| crate::audio::play(wav, &job.output_device, 1.0))
                };
                if let Err(err) = result {
                    thread_log("error", format!("Sprachausgabe: {err}"));
                }
            }
        });

        let manager = Arc::new(Self {
            settings: Mutex::new(settings),
            engine: Mutex::new(AlertEngine::default()),
            speech_tx,
            log,
        });
        if upgraded && writable {
            // Scheitert das Speichern, werden sie beim nächsten Start erneut ergänzt.
            let _ = manager.save(manager.settings());
        }
        // Ohne neue Werte vom Spiel müssen verzögerte Ansagen trotzdem kommen.
        let timer = Arc::downgrade(&manager);
        std::thread::spawn(move || {
            while let Some(manager) = timer.upgrade() {
                manager.speak_delayed();
                drop(manager);
                std::thread::sleep(Duration::from_millis(200));
            }
        });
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

    /// Ersetzt alle Warnungen durch die Standardmeldungen dieser Version.
    /// Stimme, Lautsprecher und Ein/Aus-Taste bleiben.
    pub fn reset_rules(&self) -> Result<AlertSettings, String> {
        let mut settings = self.settings();
        reset(&mut settings);
        self.save(settings.clone())?;
        Ok(settings)
    }

    /// Alle belegten Tastenkürzel: leere Kennung = Ein/Aus, sonst die der Warnung.
    pub fn hotkeys(&self) -> Vec<(String, Vec<u16>)> {
        let settings = self.settings.lock().unwrap();
        std::iter::once((String::new(), &settings.hotkey))
            .chain(settings.rules.iter().map(|r| (r.id.clone(), &r.hotkey)))
            .filter(|(_, keys)| !keys.is_empty())
            .map(|(id, keys)| (id, keys.clone()))
            .collect()
    }

    /// Tastenkürzel einer Warnung: sagt sie mit den aktuellen Werten an.
    /// Ist ihr Haken aus, bleibt die Taste stumm.
    pub fn speak_rule(&self, id: &str) {
        let rule = self.settings().rules.into_iter().find(|r| r.id == id && r.enabled);
        if let Some(rule) = rule {
            // Fehler der Sprachausgabe stehen schon im Protokoll.
            let _ = self.preview(&rule);
        }
    }

    /// Schaltet die Sprachansage und sagt den neuen Stand an.
    pub fn set_enabled(&self, enabled: bool) -> Result<(), String> {
        let mut settings = self.settings();
        settings.enabled = enabled;
        self.save(settings)?;
        // Die Bestätigung des Schalters ist auch beim Ausschalten zu hören.
        self.say(if enabled {
            "Sprachansage aktiviert"
        } else {
            "Sprachansage deaktiviert"
        })
    }

    pub fn speak(&self, text: &str) -> Result<(), String> {
        if !self.settings().enabled {
            return Err("Die Sprachansage ist ausgeschaltet.".to_string());
        }
        self.say(text)
    }

    fn say(&self, text: &str) -> Result<(), String> {
        let s = self.settings();
        self.speech_tx
            .try_send(SpeechJob {
                text: text.to_string(),
                voice: s.voice,
                output_device: s.output_device,
                volume: s.volume,
                rate: s.rate,
            })
            .map_err(|_| {
                (self.log)("warn", format!("Nicht gesprochen, Sprachausgabe beschäftigt: {text}"));
                "Sprachausgabe ist noch beschäftigt.".to_string()
            })?;
        (self.log)("info", format!("Sprachausgabe: {text}"));
        Ok(())
    }

    /// Prüft neue Telemetriewerte und liest fällige Meldungen vor.
    pub fn process(&self, values: &HashMap<String, Value>) -> Vec<String> {
        let settings = self.settings();
        let due = self
            .engine
            .lock()
            .unwrap()
            .evaluate(&settings.rules, values, Instant::now());
        if !settings.enabled {
            return Vec::new();
        }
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
        let due = self
            .engine
            .lock()
            .unwrap()
            .events(&settings.rules, events, Instant::now());
        for text in &due {
            let _ = self.speak(text);
        }
        due
    }

    /// Liest verzögerte Meldungen vor, sobald sie fällig sind.
    fn speak_delayed(&self) {
        let settings = self.settings();
        let due = self.engine.lock().unwrap().delayed(&settings.rules, Instant::now());
        if settings.enabled {
            for text in &due {
                let _ = self.speak(text);
            }
        }
    }

    /// Nach einem Verbindungsabbruch darf jede Regel wieder melden.
    pub fn reset(&self) {
        let mut engine = self.engine.lock().unwrap();
        engine.reset();
        engine.latest.clear();
    }

    /// Liest eine Warnung zur Probe vor.
    pub fn preview(&self, rule: &AlertRule) -> Result<(), String> {
        let values = preview_values(&self.engine.lock().unwrap().latest);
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
        engine.evaluate(&rules, &high, t);
        assert_eq!(engine.evaluate(&rules, &low, t).len(), 1);
        engine.evaluate(&rules, &high, t);
        assert!(engine.evaluate(&rules, &low, t + Duration::from_secs(5)).is_empty());
        assert_eq!(engine.evaluate(&rules, &low, t + Duration::from_secs(31)).len(), 1);
    }

    #[test]
    fn pause_is_adjustable_per_rule() {
        let mut short = rule("warn_hit", "differs", "Ruhig", "Beschuss");
        short.pause = Some(5);
        let mut none = rule("warn_hit", "differs", "Ruhig", "Ohne Pause");
        none.id = "r2".into();
        none.pause = Some(0);
        let mut usual = rule("warn_hit", "differs", "Ruhig", "Standard");
        usual.id = "r3".into();
        let rules = [short, none, usual];
        let mut engine = AlertEngine::default();
        let start = Instant::now();
        let mut hit = |second: u64| {
            let now = start + Duration::from_secs(second);
            let said = engine.evaluate(&rules, &values("warn_hit", json!("Alarm")), now);
            engine.evaluate(&rules, &values("warn_hit", json!("Ruhig")), now);
            said
        };
        assert_eq!(hit(0), vec!["Beschuss", "Ohne Pause", "Standard"]);
        assert_eq!(hit(4), vec!["Ohne Pause"]);
        assert_eq!(hit(6), vec!["Beschuss", "Ohne Pause"]);
        assert_eq!(hit(31), vec!["Beschuss", "Ohne Pause", "Standard"]);
    }

    #[test]
    fn events_have_no_pause_unless_set() {
        let mut limited = rule("event:death", "", "", "Mit Sperrzeit");
        limited.pause = Some(60);
        let mut free = rule("event:death", "", "", "Ohne");
        free.id = "r2".into();
        let rules = [limited, free];
        let mut engine = AlertEngine::default();
        let start = Instant::now();
        let mut die = |second| engine.events(&rules, &["death"], start + Duration::from_secs(second));
        assert_eq!(die(0), vec!["Mit Sperrzeit", "Ohne"]);
        assert_eq!(die(10), vec!["Ohne"]);
        assert_eq!(die(61), vec!["Mit Sperrzeit", "Ohne"]);
    }

    #[test]
    fn saved_rules_without_pause_keep_the_default() {
        let old: AlertRule = serde_json::from_value(json!({ "id": "a", "sensor_key": "health" })).unwrap();
        assert_eq!(old.pause, None);
    }

    #[test]
    fn handles_above_and_equals() {
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        // Schon beim ersten Wert darüber ist noch kein Ansteigen.
        assert!(engine.evaluate(&[rule("g", "above", "4,5", "G")], &values("g", json!(6.0)), t).is_empty());
        engine.evaluate(&[rule("g", "above", "4,5", "G")], &values("g", json!(1.0)), t);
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
    fn old_limit_blocks_become_the_current_value() {
        let mut r = rule("health", "below", "50", "Leben bei");
        r.parts.push(Part::Limit("health".into()));
        assert!(speak_current_value(&mut r));
        let v = HashMap::from([("health".to_string(), json!(47.0))]);
        assert_eq!(render(&r, &v), "Leben bei 47");
        r.parts.push(Part::Limit("health".into()));
        assert!(speak_current_value(&mut r));
        assert_eq!(r.parts.len(), 2);
    }

    fn condition_met(rule: &AlertRule, current: &Value) -> bool {
        super::condition_met(rule, current, &HashMap::new())
    }

    #[test]
    fn further_condition_can_check_another_sensor() {
        let mut r = rule("radar_altitude", "below", "200", "Fahrwerk ausfahren");
        r.also = vec![Condition {
            sensor_key: "gear".into(),
            condition: "equals".into(),
            value: "Eingefahren".into(),
        }];
        let rules = [r];
        let t = Instant::now();
        let run = |frames: &[(f64, Option<&str>)]| {
            let mut engine = AlertEngine::default();
            frames
                .iter()
                .map(|(m, gear)| {
                    let mut v = values("radar_altitude", json!(m));
                    if let Some(g) = gear {
                        v.insert("gear".into(), json!(g));
                    }
                    engine.evaluate(&rules, &v, t).len()
                })
                .collect::<Vec<_>>()
        };
        let (up, down) = (Some("Eingefahren"), Some("Ausgefahren"));
        // Anflug mit eingefahrenem Fahrwerk; fehlt es im Paket, zählt der letzte Stand.
        assert_eq!(run(&[(900.0, up), (190.0, up), (150.0, down), (120.0, up)]), [0, 1, 0, 0]);
        assert_eq!(run(&[(900.0, up), (190.0, None)]), [0, 1]);
        // Schon ausgefahren oder unbekannt: still, auch beim Abheben und Einfahren danach.
        assert_eq!(run(&[(900.0, down), (190.0, down), (3.7, down), (60.0, up)]), [0, 0, 0, 0]);
        assert_eq!(run(&[(900.0, None), (190.0, None)]), [0, 0]);
    }

    #[test]
    fn old_rules_without_own_sensor_still_load() {
        let c: Condition = serde_json::from_str(r#"{"condition":"greater","value":"20"}"#).unwrap();
        assert!(c.sensor_key.is_empty());
    }

    #[test]
    fn further_conditions_must_all_match() {
        let mut r = rule("health", "below", "20", "Leben niedrig");
        let not = |value: &str| Condition {
            condition: "differs".into(),
            value: value.into(),
            ..Condition::default()
        };
        r.also = vec![not("0"), not("10")];
        assert!(!condition_met(&r, &Value::from(0)));
        assert!(!condition_met(&r, &Value::from(10)));
        assert!(condition_met(&r, &Value::from(15)));
        assert!(!condition_met(&r, &Value::from(50)));
        // Zeilen ohne Wert zählen nicht.
        r.also = vec![not("")];
        assert!(condition_met(&r, &Value::from(0)));
    }

    #[test]
    fn greater_and_less_exclude_the_limit_itself() {
        assert!(!compare("greater", "5", &json!(5.0)));
        assert!(compare("greater", "5", &json!(5.1)));
        assert!(!compare("less", "5", &json!(5.0)));
        assert!(compare("less", "4,5", &json!(4.4)));
        assert!(!compare("greater", "", &json!(5.0)));
        assert!(compare("not_greater", "5", &json!(5.0)));
        assert!(!compare("not_greater", "5", &json!(5.1)));
        assert!(compare("not_less", "5", &json!(5.0)));
        assert!(!compare("not_less", "5", &json!(4.9)));
    }

    #[test]
    fn gear_reminder_speaks_on_approach_but_not_on_the_ground() {
        let mut r = rule("radar_altitude", "below", "200", "Fahrwerk ausfahren");
        r.also = vec![Condition { condition: "greater".into(), value: "5".into(), ..Condition::default() }];
        let rules = [r];
        let mut engine = AlertEngine::default();
        let start = Instant::now();
        let mut said = |height: f64, minute: u64| {
            let now = start + Duration::from_secs(60 * minute);
            engine.evaluate(&rules, &values("radar_altitude", json!(height)), now).len()
        };
        // App am Boden gestartet: Abheben meldet nicht, erst der Anflug.
        assert_eq!(said(0.0, 0), 0);
        assert_eq!(said(60.0, 0), 0);
        assert_eq!(said(190.0, 0), 0);
        assert_eq!(said(1000.0, 1), 0);
        assert_eq!(said(190.0, 2), 1);
        assert_eq!(said(0.0, 3), 0);
        // Wieder abheben nach der Landung bleibt still, der nächste Anflug meldet.
        assert_eq!(said(50.0, 4), 0);
        assert_eq!(said(1000.0, 5), 0);
        assert_eq!(said(190.0, 6), 1);
    }

    #[test]
    fn delayed_rule_speaks_later_with_the_latest_value() {
        let mut r = rule("thirst", "below", "20", "Durst bei");
        r.parts.push(Part::Sensor("thirst".into()));
        r.delay = 5;
        let rules = [r];
        let mut engine = AlertEngine::default();
        let start = Instant::now();
        let after = |s| start + Duration::from_secs(s);
        engine.evaluate(&rules, &values("thirst", json!(90.0)), start);
        assert!(engine.evaluate(&rules, &values("thirst", json!(18.0)), start).is_empty());
        assert!(engine.evaluate(&rules, &values("thirst", json!(15.0)), after(2)).is_empty());
        assert!(engine.delayed(&rules, after(4)).is_empty());
        assert_eq!(engine.delayed(&rules, after(5)), vec!["Durst bei 15"]);
        assert!(engine.delayed(&rules, after(6)).is_empty());
    }

    #[test]
    fn delayed_rule_is_dropped_when_the_value_recovers() {
        let mut r = rule("thirst", "below", "20", "Durst");
        r.delay = 5;
        let rules = [r];
        let mut engine = AlertEngine::default();
        let start = Instant::now();
        let after = |s| start + Duration::from_secs(s);
        engine.evaluate(&rules, &values("thirst", json!(90.0)), start);
        engine.evaluate(&rules, &values("thirst", json!(18.0)), start);
        engine.evaluate(&rules, &values("thirst", json!(90.0)), after(2));
        assert!(engine.delayed(&rules, after(10)).is_empty());
        // Danach meldet sie beim nächsten Mal wieder.
        engine.evaluate(&rules, &values("thirst", json!(10.0)), after(11));
        assert_eq!(engine.delayed(&rules, after(16)), vec!["Durst"]);
    }

    #[test]
    fn preview_without_game_says_not_available() {
        let mut r = rule("health", "below", "20", "Leben bei");
        r.parts.push(Part::Sensor("health".into()));
        let menu = HashMap::from([
            ("game_state".to_string(), json!("Menü")),
            ("health".to_string(), json!(90.0)),
        ]);
        for latest in [HashMap::new(), menu] {
            assert_eq!(render(&r, &preview_values(&latest)), "Leben bei nicht verfügbar");
        }
    }

    #[test]
    fn hovering_value_stays_silent_until_it_clearly_recovers() {
        let rules = [rule("server_fps", "below", "20", "Frames niedrig")];
        let mut engine = AlertEngine::default();
        let start = Instant::now();
        let mut said = |fps: f64, minute: u64| {
            let now = start + Duration::from_secs(60 * minute);
            engine.evaluate(&rules, &values("server_fps", json!(fps)), now).len()
        };
        assert_eq!(said(60.0, 0), 0);
        assert_eq!(said(19.0, 0), 1);
        assert_eq!(said(21.0, 1), 0);
        assert_eq!(said(19.0, 2), 0);
        assert_eq!(said(23.0, 3), 0);
        assert_eq!(said(19.0, 4), 1);
    }

    #[test]
    fn recovery_works_upwards_and_stops_at_full_percent() {
        let ping = rule("ping", "above", "100", "x");
        assert!(!recovered(&ping, &json!(95.0)));
        assert!(recovered(&ping, &json!(90.0)));
        let faster = rule("ping", "greater", "100", "x");
        assert!(!recovered(&faster, &json!(95.0)));
        assert!(recovered(&faster, &json!(90.0)));
        let slower = rule("ping", "less", "100", "x");
        assert!(!recovered(&slower, &json!(105.0)));
        assert!(recovered(&slower, &json!(110.0)));
        let health = rule("health", "below", "95", "x");
        assert!(recovered(&health, &json!(100.0)));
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
            "Du bist auf eu-west-01, Durst bei 17,5 nicht verfügbar"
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
    fn reset_restores_default_rules_and_keeps_voice() {
        let mut s = AlertSettings::default();
        upgrade(&mut s);
        s.rules.remove(0);
        s.rules[0].value = "55".into();
        s.rules.push(rule("health", "below", "5", "eigene"));
        s.voice = "meine".into();
        reset(&mut s);
        assert_eq!(s.rules.len(), DEFAULT_RULES.len());
        assert!(s.rules.iter().all(|r| r.id.starts_with("default-") && r.value != "55"));
        assert_eq!(s.voice, "meine");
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
    fn upgrade_drops_old_defaults_and_converts_old_rules() {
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
                old("default-hull", "hull", "Hülle beschädigt,", true),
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
    fn upgrades_unchanged_welcome_to_region() {
        let mut s = AlertSettings::default();
        s.rules.push(AlertRule {
            id: "default-event:ingame".into(),
            sensor_key: "event:ingame".into(),
            parts: default_parts("Willkommen Citizen, du bist auf Shard", "shard_id"),
            ..AlertRule::default()
        });
        upgrade(&mut s);
        assert_eq!(s.rules[0].parts, welcome_parts());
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
    fn new_install_gets_defaults_in_order_with_limits() {
        let mut s = AlertSettings::default();
        upgrade(&mut s);
        let keys: Vec<_> = s.rules.iter().map(|r| r.sensor_key.as_str()).collect();
        assert_eq!(
            keys,
            ["event:ingame", "health", "thirst", "warn_missile", "warn_hit", "event:quantum_start", "event:quantum_end"]
        );
        let playing = HashMap::from([
            ("health".to_string(), json!(90.0)),
            ("thirst".to_string(), json!(80.0)),
        ]);
        assert_eq!(render(&s.rules[1], &playing), "Leben bei 90 Prozent");
        let arrived = HashMap::from([
            ("shard_region".to_string(), json!("Europa")),
            ("location".to_string(), json!("Lorville")),
        ]);
        assert_eq!(
            render(&s.rules[0], &arrived),
            "O Seven Citizen, du bist auf einem Shard in Europa und befindest dich auf Lorville"
        );
        assert_eq!(
            render(&s.rules[2], &playing),
            "Achtung, Hydration bei 80 Prozent, du solltest etwas trinken."
        );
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
        let mut end = rule("event:quantum_end", "below", "5", "Quantumreise beendet.");
        end.check_key = "quantum_eta".into();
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
    fn low_health_and_thirst_speak_right_after_login() {
        let t = Instant::now();
        for (key, expected) in [("health", 1), ("thirst", 1), ("radar_altitude", 0)] {
            let rules = [rule(key, "below", "20", "x")];
            let mut engine = AlertEngine::default();
            assert_eq!(engine.evaluate(&rules, &values(key, json!(15.0)), t).len(), expected, "{key}");
            assert!(engine.evaluate(&rules, &values(key, json!(14.0)), t).is_empty());
        }
    }

    #[test]
    fn new_ship_on_the_ground_does_not_announce_the_approach() {
        let mut r = rule("radar_altitude", "below", "200", "Fahrwerk ausfahren");
        r.also = vec![Condition { condition: "greater".into(), value: "10".into(), ..Condition::default() }];
        let rules = [r];
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        let mut said = |m: f64| engine.evaluate(&rules, &values("radar_altitude", json!(m)), t).len();
        // Hoch geflogen, dann neues Schiff im Hangar: auch das Abheben bleibt still.
        assert_eq!([said(1000.0), said(3.7), said(60.0), said(190.0)], [0, 0, 0, 0]);
        assert_eq!([said(1000.0), said(199.0), said(3.7)], [0, 1, 0]);
    }

    #[test]
    fn quantum_needs_a_real_start_and_a_falling_eta() {
        let mut start = rule("event:quantum_start", "", "", "Start");
        start.id = "start".into();
        let mut end = rule("event:quantum_end", "below", "3", "Ende");
        end.check_key = "quantum_eta".into();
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
        // Mitten im Flug verbunden: kein Start, das Ende aber schon.
        assert!(frame("Quantumflug", 60.0).is_empty());
        assert_eq!(frame("Quantumflug", 2.5), vec!["Ende"]);
        frame("Bereit", 0.0);
        // Kurzer Sprung, der schon unter der Grenze beginnt: beides still.
        assert!(frame("Quantumflug", 2.0).is_empty());
        assert!(frame("Quantumflug", 1.0).is_empty());
        frame("Bereit", 0.0);
        assert_eq!(frame("Quantumflug", 30.0), vec!["Start"]);
        assert_eq!(frame("Quantumflug", 2.9), vec!["Ende"]);
    }

    #[test]
    fn quantum_end_follows_own_seconds() {
        let mut end = rule("event:quantum_end", "below", "10", "Gleich da");
        end.check_key = "quantum_eta".into();
        let rules = [end];
        let mut engine = AlertEngine::default();
        let t = Instant::now();
        let mut frame = |eta: f64| {
            let v = HashMap::from([
                ("quantum_state".to_string(), json!("Quantumflug")),
                ("quantum_eta".to_string(), json!(eta)),
            ]);
            engine.evaluate(&rules, &v, t).len()
        };
        assert_eq!([frame(0.0), frame(12.0), frame(9.8), frame(4.0)], [0, 0, 1, 0]);
    }

    #[test]
    fn event_condition_filters_by_chosen_sensor() {
        let mut r = rule("event:enter_seat", "below", "50", "Du bist verletzt");
        r.check_key = "health".into();
        let rules = [r];
        assert!(texts_for_events(&rules, &["enter_seat"], &values("health", json!(90.0))).is_empty());
        assert_eq!(texts_for_events(&rules, &["enter_seat"], &values("health", json!(30.0))).len(), 1);
    }

    #[test]
    fn upgrade_shows_quantum_seconds() {
        let mut s = AlertSettings::default();
        upgrade(&mut s);
        let end = s.rules.iter().find(|r| r.sensor_key == QUANTUM_END).unwrap();
        assert_eq!(
            (end.check_key.as_str(), end.condition.as_str(), end.value.as_str()),
            ("quantum_eta", "below", "3")
        );
        assert!(!upgrade(&mut s));
    }

    #[test]
    fn speaks_whole_numbers_when_chosen() {
        let say = |part: Part, now: Value| {
            let mut r = rule("health", "below", "20", "Leben bei");
            r.parts.push(part);
            r.parts.push(Part::Text("Prozent".into()));
            render(&r, &values("health", now))
        };
        let whole = || Part::Whole("health".into());
        assert_eq!(say(whole(), json!(4.1)), "Leben bei 4 Prozent");
        assert_eq!(say(whole(), json!(4.5)), "Leben bei 5 Prozent");
        assert_eq!(say(whole(), json!(12.0)), "Leben bei 12 Prozent");
        assert_eq!(say(whole(), json!(0.3)), "Leben bei unter 1 Prozent");
        assert_eq!(say(whole(), json!(0.0)), "Leben bei 0 Prozent");
        assert_eq!(say(whole(), json!(-0.3)), "Leben bei 0 Prozent");
        assert_eq!(say(whole(), Value::Null), "Leben bei nicht verfügbar Prozent");
        // Ohne den Haken bleibt die Kommastelle.
        assert_eq!(say(Part::Sensor("health".into()), json!(4.1)), "Leben bei 4,1 Prozent");
        let part: Part = serde_json::from_str(r#"{"kind":"whole","value":"health"}"#).unwrap();
        assert_eq!(part, whole());
    }

    #[test]
    fn default_health_and_thirst_speak_whole_numbers() {
        let mut s = AlertSettings::default();
        upgrade(&mut s);
        for key in ["health", "thirst"] {
            let r = s.rules.iter().find(|r| r.sensor_key == key).unwrap();
            assert!(r.parts.contains(&Part::Whole(key.into())), "{key}");
        }
    }

    #[test]
    fn speaks_seconds_as_minutes() {
        assert_eq!(spoken_minutes(266.2), "4 Minuten und 26 Sekunden");
        assert_eq!(spoken_minutes(61.0), "1 Minute und 1 Sekunde");
        assert_eq!(spoken_minutes(120.0), "2 Minuten");
        assert_eq!(spoken_minutes(42.0), "42 Sekunden");
        let part: Part = serde_json::from_str(r#"{"kind":"minutes","value":"quantum_eta"}"#).unwrap();
        assert_eq!(part, Part::Minutes("quantum_eta".into()));
    }

    #[test]
    fn differs_works_for_switches() {
        let r = rule("lights", "differs", "an", "x");
        assert!(condition_met(&r, &json!(false)));
        assert!(!condition_met(&r, &json!(true)));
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
