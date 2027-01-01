use serde::Serialize;
use serde_json::{json, Value};
use std::collections::HashMap;

pub mod pb {
    tonic::include_proto!("sc.game.telemetry.v1");
}

use pb::*;

#[derive(Debug, Clone, Serialize)]
pub struct SensorDef {
    pub key: &'static str,
    pub group: &'static str,
    pub category_de: &'static str,
    pub name_de: &'static str,
    pub description_de: &'static str,
    pub proto_path: &'static str,
    pub ha_component: &'static str,
    pub unit: Option<&'static str>,
    pub device_class: Option<&'static str>,
    pub state_class: Option<&'static str>,
    pub icon: &'static str,
}

pub const SENSORS: &[SensorDef] = &[
    // === Spiel (game) ===
    SensorDef {
        key: "game_state",
        group: "game",
        category_de: "Spiel",
        name_de: "Spielstatus",
        description_de: "Aktueller Zustand des Spiels (Menü, Laden oder Im Spiel).",
        proto_path: "game.state",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:gamepad-variant",
    },
    SensorDef {
        key: "menu_open",
        group: "game",
        category_de: "Spiel",
        name_de: "Menü offen",
        description_de: "Zeigt an, ob im Spiel gerade das Haupt- oder Pausenmenü geöffnet ist.",
        proto_path: "game.menu_open",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:menu",
    },
    SensorDef {
        key: "game_mode",
        group: "game",
        category_de: "Spiel",
        name_de: "Spielmodus",
        description_de: "Aktueller Spielmodus (z. B. Persistent Universe, Arena Commander).",
        proto_path: "game.game_mode",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:controller",
    },

    // === Debug & Performance (debug) ===
    SensorDef {
        key: "fps",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Client-FPS",
        description_de: "Aktuelle Bildwiederholrate (Frames pro Sekunde) deines Star-Citizen-Clients.",
        proto_path: "game.debug.fps",
        ha_component: "sensor",
        unit: Some("fps"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:speedometer",
    },
    SensorDef {
        key: "frame_time",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Frametime",
        description_de: "Gesamtdauer eines gerenderten Frames auf dem Client in Millisekunden.",
        proto_path: "game.debug.frame_time_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:timer-outline",
    },
    SensorDef {
        key: "main_thread_time",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Main-Thread-Zeit",
        description_de: "Rechenzeit des Haupt-CPU-Threads pro Frame in Millisekunden.",
        proto_path: "game.debug.main_thread_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:cpu-64-bit",
    },
    SensorDef {
        key: "render_thread_time",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Render-Thread-Zeit",
        description_de: "Rechenzeit des Render-Threads pro Frame in Millisekunden.",
        proto_path: "game.debug.render_thread_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:timer-outline",
    },
    SensorDef {
        key: "gpu_time",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "GPU-Zeit",
        description_de: "Benötigte GPU-Zeit pro Frame in Millisekunden.",
        proto_path: "game.debug.gpu_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:expansion-card",
    },
    SensorDef {
        key: "vram_used",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "VRAM belegt",
        description_de: "Aktuell vom Spiel belegter Grafikkartenspeicher in Megabyte.",
        proto_path: "game.debug.vram.used_mb",
        ha_component: "sensor",
        unit: Some("MB"),
        device_class: Some("data_size"),
        state_class: Some("measurement"),
        icon: "mdi:memory",
    },
    SensorDef {
        key: "vram_budget",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "VRAM verfügbar",
        description_de: "Dem Spiel zugewiesenes Grafikspeicher-Budget in Megabyte.",
        proto_path: "game.debug.vram.budget_mb",
        ha_component: "sensor",
        unit: Some("MB"),
        device_class: Some("data_size"),
        state_class: Some("measurement"),
        icon: "mdi:memory",
    },
    SensorDef {
        key: "ping",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Ping",
        description_de: "Netzwerklatenz zum aktuellen Star-Citizen-Server in Millisekunden.",
        proto_path: "game.debug.network.ping_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:lan",
    },
    SensorDef {
        key: "packet_loss",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Paketverlust",
        description_de: "Anteil verlorener Netzwerkpakete in Prozent.",
        proto_path: "game.debug.network.packet_loss_percent",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:lan-disconnect",
    },
    SensorDef {
        key: "traffic_in",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Netzwerk rein",
        description_de: "Eingehende Netzwerkbandbreite vom Gameserver in kbit/s.",
        proto_path: "game.debug.network.bits_per_second_in",
        ha_component: "sensor",
        unit: Some("kbit/s"),
        device_class: Some("data_rate"),
        state_class: Some("measurement"),
        icon: "mdi:download-network",
    },
    SensorDef {
        key: "traffic_out",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Netzwerk raus",
        description_de: "Ausgehende Netzwerkbandbreite zum Gameserver in kbit/s.",
        proto_path: "game.debug.network.bits_per_second_out",
        ha_component: "sensor",
        unit: Some("kbit/s"),
        device_class: Some("data_rate"),
        state_class: Some("measurement"),
        icon: "mdi:upload-network",
    },
    SensorDef {
        key: "server_fps",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Server-FPS",
        description_de: "Aktuelle Tickrate des Server-Shards (Server-FPS).",
        proto_path: "game.debug.server.fps",
        ha_component: "sensor",
        unit: Some("fps"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:server",
    },
    SensorDef {
        key: "server_frame_min",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Server-Frametime min",
        description_de: "Minimale Server-Tick-Dauer in Millisekunden.",
        proto_path: "game.debug.server.min_frame_time_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:server",
    },
    SensorDef {
        key: "server_frame_max",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Server-Frametime max",
        description_de: "Maximale Server-Tick-Dauer in Millisekunden.",
        proto_path: "game.debug.server.max_frame_time_ms",
        ha_component: "sensor",
        unit: Some("ms"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:server",
    },
    SensorDef {
        key: "server_hitches",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Server-Hänger",
        description_de: "Anzahl erkannter Server-Ruckler bzw. Verzögerungen (Hitches).",
        proto_path: "game.debug.server.hitch_count",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:server-off",
    },
    SensorDef {
        key: "shard",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Shard",
        description_de: "Name des aktuellen Server-Shards (z. B. eu-west / pub).",
        proto_path: "game.debug.shard_name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:earth",
    },
    SensorDef {
        key: "shard_id",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Shard-ID",
        description_de: "Eindeutige technische Kennung des verbundenen Shards.",
        proto_path: "game.debug.shard_id",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:identifier",
    },

    // === Charakter & Umgebung (actor) ===
    SensorDef {
        key: "player_name",
        group: "actor",
        category_de: "Charakter",
        name_de: "Spielername",
        description_de: "Dein Ingame-Handle bzw. Charaktername.",
        proto_path: "actor.state.player_name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:account",
    },
    SensorDef {
        key: "health",
        group: "actor",
        category_de: "Charakter",
        name_de: "Gesundheit",
        description_de: "Aktuelle Lebenspunkte deines Charakters in Prozent.",
        proto_path: "actor.vitals.health",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:heart-pulse",
    },
    SensorDef {
        key: "oxygen",
        group: "actor",
        category_de: "Charakter",
        name_de: "Blutsauerstoff",
        description_de: "Aktuelle Sauerstoffsättigung im Blut bzw. Anzug in Prozent.",
        proto_path: "actor.vitals.oxygen",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:lungs",
    },
    SensorDef {
        key: "hunger",
        group: "actor",
        category_de: "Charakter",
        name_de: "Sättigung (Hunger)",
        description_de: "Ernährungszustand deines Charakters in Prozent (100% = satt).",
        proto_path: "actor.vitals.hunger",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:food-drumstick",
    },
    SensorDef {
        key: "thirst",
        group: "actor",
        category_de: "Charakter",
        name_de: "Hydration (Durst)",
        description_de: "Flüssigkeitshaushalt deines Charakters in Prozent (100% = hydratisiert).",
        proto_path: "actor.vitals.thirst",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:cup-water",
    },
    SensorDef {
        key: "body_temperature",
        group: "actor",
        category_de: "Charakter",
        name_de: "Körpertemperatur",
        description_de: "Aktuelle Körpertemperatur des Charakters in Grad Celsius.",
        proto_path: "actor.vitals.body_temperature",
        ha_component: "sensor",
        unit: Some("°C"),
        device_class: Some("temperature"),
        state_class: Some("measurement"),
        icon: "mdi:thermometer",
    },
    SensorDef {
        key: "heart_rate",
        group: "actor",
        category_de: "Charakter",
        name_de: "Puls",
        description_de: "Herzfrequenz deines Charakters in Schlägen pro Minute (bpm).",
        proto_path: "actor.vitals.heart_rate",
        ha_component: "sensor",
        unit: Some("bpm"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:heart-pulse",
    },
    SensorDef {
        key: "gravity",
        group: "actor",
        category_de: "Charakter",
        name_de: "Schwerkraft",
        description_de: "Lokale Schwerkraft am Aufenthaltsort in G (Erdschwerkraft = 1,0 G).",
        proto_path: "actor.vitals.gravity",
        ha_component: "sensor",
        unit: Some("G"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:arrow-down-circle",
    },
    SensorDef {
        key: "pressure",
        group: "actor",
        category_de: "Charakter",
        name_de: "Luftdruck",
        description_de: "Umgebungsdruck am aktuellen Ort in Bar / atm.",
        proto_path: "actor.vitals.pressure",
        ha_component: "sensor",
        unit: Some("atm"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:gauge",
    },
    SensorDef {
        key: "intoxication",
        group: "actor",
        category_de: "Charakter",
        name_de: "Rauschlevel",
        description_de: "Aktueller Blutalkohol- bzw. Berauschungswert des Charakters.",
        proto_path: "actor.vitals.intoxication_level",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:glass-cocktail",
    },
    SensorDef {
        key: "outside_temperature",
        group: "actor",
        category_de: "Charakter",
        name_de: "Außentemperatur",
        description_de: "Temperatur der direkten Umgebung außerhalb von Schiff/Anzug in °C.",
        proto_path: "actor.environment.external_temperature",
        ha_component: "sensor",
        unit: Some("°C"),
        device_class: Some("temperature"),
        state_class: Some("measurement"),
        icon: "mdi:thermometer",
    },
    SensorDef {
        key: "radiation",
        group: "actor",
        category_de: "Charakter",
        name_de: "Strahlung",
        description_de: "Aktuelle Umgebungsstrahlung (Ambient Radiation Rate).",
        proto_path: "actor.environment.ambient_radiation_rate",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:radioactive",
    },
    SensorDef {
        key: "breathable",
        group: "actor",
        category_de: "Charakter",
        name_de: "Atembare Luft",
        description_de: "Zeigt an, ob am aktuellen Ort eine atembare Atmosphäre herrscht.",
        proto_path: "actor.environment.breathable_atmosphere",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:weather-windy",
    },
    SensorDef {
        key: "locomotion",
        group: "actor",
        category_de: "Charakter",
        name_de: "Bewegung",
        description_de: "Fortbewegungsstatus des Charakters (Zu Fuß, EVA oder Sitzt).",
        proto_path: "actor.state.locomotion",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:walk",
    },
    SensorDef {
        key: "crew_role",
        group: "actor",
        category_de: "Charakter",
        name_de: "Crew-Rolle",
        description_de: "Aktuelle Rolle im Schiff (Pilot, Schütze oder Crew).",
        proto_path: "actor.state.crew_role",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:account-hard-hat",
    },
    SensorDef {
        key: "seat",
        group: "actor",
        category_de: "Charakter",
        name_de: "Sitz",
        description_de: "Name des aktuell belegten Sitzes (z. B. Pilot Seat, Turret).",
        proto_path: "actor.state.seat_name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:seat",
    },
    SensorDef {
        key: "operator_mode",
        group: "actor",
        category_de: "Charakter",
        name_de: "Operator-Modus",
        description_de: "Aktiver Bedienmodus im Cockpit (Flug, Kampf, Mining, Salvage, Scannen, Quantum usw.).",
        proto_path: "actor.state.operator_mode",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:monitor-dashboard",
    },
    SensorDef {
        key: "credits",
        group: "actor",
        category_de: "Charakter",
        name_de: "Credits",
        description_de: "Aktueller Kontostand deines Charakters in aUEC.",
        proto_path: "actor.state.uec_balance",
        ha_component: "sensor",
        unit: Some("aUEC"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:cash",
    },
    SensorDef {
        key: "crime_stat",
        group: "actor",
        category_de: "Charakter",
        name_de: "Crime Stat",
        description_de: "Aktuelle Fahndungsstufe (CrimeStat-Level 0 bis 5).",
        proto_path: "actor.state.crime_stat",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:police-badge",
    },
    SensorDef {
        key: "location",
        group: "actor",
        category_de: "Charakter",
        name_de: "Ort",
        description_de: "Spezifischer aktueller Aufenthaltsort (Station, Planet, Mond oder Raumzone).",
        proto_path: "actor.state.location.hierarchy",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:map-marker",
    },
    SensorDef {
        key: "location_path",
        group: "actor",
        category_de: "Charakter",
        name_de: "Ort komplett",
        description_de: "Vollständige Ortshierarchie von System bis Station/Raumzone.",
        proto_path: "actor.state.location.hierarchy",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:map-marker-path",
    },
    SensorDef {
        key: "system",
        group: "actor",
        category_de: "Charakter",
        name_de: "Sternensystem",
        description_de: "Aktuelles Sternensystem (z. B. Stanton, Pyro, Nyx).",
        proto_path: "actor.state.location.hierarchy[0]",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:solar-power-variant",
    },
    SensorDef {
        key: "jurisdiction",
        group: "actor",
        category_de: "Charakter",
        name_de: "Rechtsgebiet",
        description_de: "Zuständige Sicherheits- und Rechtsbehörde (z. B. UEE, Crusader Security).",
        proto_path: "actor.state.location.jurisdiction",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:gavel",
    },
    SensorDef {
        key: "armistice",
        group: "actor",
        category_de: "Charakter",
        name_de: "Waffenruhezone",
        description_de: "Zeigt an, ob du dich in einer Armistice-Zone (Waffen gesperrt) befindest.",
        proto_path: "actor.state.location.armistice_zone",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:shield-check",
    },
    SensorDef {
        key: "contract",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftrag",
        description_de: "Titel des aktuell verfolgten Vertrags / Mission.",
        proto_path: "actor.state.tracked_contract.details.title",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:file-document",
    },
    SensorDef {
        key: "contract_giver",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftraggeber",
        description_de: "Name des Auftraggebers bzw. der Fraktion der aktiven Mission.",
        proto_path: "actor.state.tracked_contract.details.giver_name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:account-tie",
    },
    SensorDef {
        key: "contract_objective",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftragsziel",
        description_de: "Aktuell angezeigtes Teilziel der getrackten Mission.",
        proto_path: "actor.state.tracked_contract.details.current_objective.text",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:flag",
    },
    SensorDef {
        key: "contract_progress",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftragsfortschritt",
        description_de: "Abgeschlossene vs. gesamte Teilziele der aktiven Mission (z. B. 2/5).",
        proto_path: "actor.state.tracked_contract.details.objectives_completed",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:progress-check",
    },

    // === Schiff & Zustand (vehicle) ===
    SensorDef {
        key: "ship_name",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schiff",
        description_de: "Name deines aktuellen Raumschiffs oder Bodenfahrzeugs.",
        proto_path: "vehicle.state.name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:rocket-launch",
    },
    SensorDef {
        key: "ship_class",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schiffsklasse",
        description_de: "Interne technische Klassenbezeichnung des Fahrzeugs.",
        proto_path: "vehicle.state.class_name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:identifier",
    },
    SensorDef {
        key: "manufacturer",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Hersteller",
        description_de: "Hersteller des aktuellen Fahrzeugs (z. B. Anvil, Aegis, RSI, Drake).",
        proto_path: "vehicle.state.manufacturer",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:factory",
    },
    SensorDef {
        key: "ship_type",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Fahrzeugtyp",
        description_de: "Kategorie des Fahrzeugs (Raumschiff, Bodenfahrzeug, Gravlev oder Boot).",
        proto_path: "vehicle.state.type",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:shape",
    },
    SensorDef {
        key: "hull",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Hülle",
        description_de: "Verbleibende Hüllenintegrität des Schiffs in Prozent.",
        proto_path: "vehicle.state.health",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:rocket",
    },
    SensorDef {
        key: "shields",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schilde Gesamt",
        description_de: "Gesamte verbleibende Schildkapazität des Schiffs in Prozent.",
        proto_path: "vehicle.state.shields.level",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:shield",
    },
    SensorDef {
        key: "shield_front",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schild vorne",
        description_de: "Schildstärke der vorderen Schildfläche in Prozent.",
        proto_path: "vehicle.state.shields.faces[0]",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:shield-half-full",
    },
    SensorDef {
        key: "shield_back",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schild hinten",
        description_de: "Schildstärke der hinteren Schildfläche in Prozent.",
        proto_path: "vehicle.state.shields.faces[1]",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:shield-half-full",
    },
    SensorDef {
        key: "shield_left",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schild links",
        description_de: "Schildstärke der linken Schildfläche in Prozent.",
        proto_path: "vehicle.state.shields.faces[2]",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:shield-half-full",
    },
    SensorDef {
        key: "shield_right",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Schild rechts",
        description_de: "Schildstärke der rechten Schildfläche in Prozent.",
        proto_path: "vehicle.state.shields.faces[3]",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:shield-half-full",
    },
    SensorDef {
        key: "lights",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Außenlicht",
        description_de: "Status der Schiffs-Scheinwerfer (Ein/Aus).",
        proto_path: "vehicle.state.lights_enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("light"),
        state_class: None,
        icon: "mdi:car-light-high",
    },
    SensorDef {
        key: "doors_open",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Türen offen",
        description_de: "Zeigt an, ob Außentüren/Rampen des Schiffs geöffnet sind.",
        proto_path: "vehicle.state.doors.open_state",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("door"),
        state_class: None,
        icon: "mdi:door-open",
    },
    SensorDef {
        key: "doors_locked",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Türen verriegelt",
        description_de: "Zeigt an, ob die Schiffstüren verriegelt sind.",
        proto_path: "vehicle.state.doors.lock_state",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("lock"),
        state_class: None,
        icon: "mdi:lock",
    },
    SensorDef {
        key: "master_mode",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Master Mode",
        description_de: "Aktiver Master Mode des Schiffs (NAV = Navigation/Quantum, SCM = Kampf/Standard, Stealth).",
        proto_path: "vehicle.state.master_mode.mode",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:swap-horizontal",
    },
    SensorDef {
        key: "master_mode_ready",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Master Mode bereit",
        description_de: "Zeigt an, ob der aktuelle Master Mode fertig hochgefahren (gespoolt) ist.",
        proto_path: "vehicle.state.master_mode.spooled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle",
    },
    SensorDef {
        key: "quantum_state",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Quantumantrieb",
        description_de: "Zustand des Quantum Drives (Aus, Bereit, Ausrichten, Quantumflug, Abkühlen).",
        proto_path: "vehicle.state.quantum_travel.state",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:atom",
    },
    SensorDef {
        key: "quantum_spool",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Quantum-Aufladung",
        description_de: "Fortschritt beim Spoolen des Quantumantriebs in Prozent.",
        proto_path: "vehicle.state.quantum_travel.spool_ratio",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:atom",
    },
    SensorDef {
        key: "quantum_calibration",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Quantum-Kalibrierung",
        description_de: "Fortschritt der Zielausrichtung (Calibration) für den Quantumsprung in Prozent.",
        proto_path: "vehicle.state.quantum_travel.calibration_ratio",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:target",
    },
    SensorDef {
        key: "quantum_destination",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Quantumziel",
        description_de: "Ausgewählter Zielort für den Quantumsprung.",
        proto_path: "vehicle.state.quantum_travel.destination",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:flag-checkered",
    },
    SensorDef {
        key: "quantum_eta",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Quantum-Ankunft",
        description_de: "Verbleibende Flugzeit bis zum Quantumziel in Sekunden.",
        proto_path: "vehicle.state.quantum_travel.eta_seconds",
        ha_component: "sensor",
        unit: Some("s"),
        device_class: Some("duration"),
        state_class: Some("measurement"),
        icon: "mdi:timer-outline",
    },
    SensorDef {
        key: "quantum_distance",
        group: "vehicle",
        category_de: "Schiff",
        name_de: "Quantum-Reststrecke",
        description_de: "Verbleibende Distanz bis zum Quantumziel in Kilometern.",
        proto_path: "vehicle.state.quantum_travel.remaining_distance_m",
        ha_component: "sensor",
        unit: Some("km"),
        device_class: Some("distance"),
        state_class: Some("measurement"),
        icon: "mdi:map-marker-distance",
    },

    // === Flug & IFCS (flight) ===
    SensorDef {
        key: "speed",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Geschwindigkeit",
        description_de: "Aktuelle Fluggeschwindigkeit des Schiffs in Metern pro Sekunde (m/s).",
        proto_path: "vehicle.flight.instruments.speed",
        ha_component: "sensor",
        unit: Some("m/s"),
        device_class: Some("speed"),
        state_class: Some("measurement"),
        icon: "mdi:speedometer",
    },
    SensorDef {
        key: "hydrogen",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Wasserstoff-Treibstoff",
        description_de: "Füllstand des normalen Schubdüsen-Treibstoffs (Hydrogen Fuel) in Prozent.",
        proto_path: "vehicle.flight.instruments.hydrogen_fuel",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:gas-station",
    },
    SensorDef {
        key: "quantum_fuel",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Quantumtreibstoff",
        description_de: "Füllstand des Quantum-Treibstoffs in Prozent.",
        proto_path: "vehicle.flight.instruments.quantum_fuel",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:fuel",
    },
    SensorDef {
        key: "g_force",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "G-Kraft",
        description_de: "Aktuell auf Pilot/Schiff wirkende Beschleunigung in G.",
        proto_path: "vehicle.flight.instruments.g_meter.current",
        ha_component: "sensor",
        unit: Some("G"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:weight",
    },
    SensorDef {
        key: "g_force_max",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "G-Kraft Maximum",
        description_de: "Höchste gemessene G-Belastung seit dem letzten Reset (über IFCS G-Meter-Reset rücksetzbar).",
        proto_path: "vehicle.flight.instruments.g_meter.max",
        ha_component: "sensor",
        unit: Some("G"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:weight",
    },
    SensorDef {
        key: "boost",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Boost aktiv",
        description_de: "Zeigt an, ob der Nachbrenner (Boost) gerade aktiv ist.",
        proto_path: "vehicle.flight.instruments.boost.engaged",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:rocket-launch",
    },
    SensorDef {
        key: "boost_output",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Boost-Leistung",
        description_de: "Aktuelle Boost-Auslastung in Prozent.",
        proto_path: "vehicle.flight.instruments.boost.output",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:speedometer",
    },
    SensorDef {
        key: "boost_reserves",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Boost-Vorrat",
        description_de: "Verbleibende Boost-Kapazität in Prozent.",
        proto_path: "vehicle.flight.instruments.boost.reserves",
        ha_component: "sensor",
        unit: Some("%"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:gauge",
    },
    SensorDef {
        key: "boost_critical",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Boost kritisch",
        description_de: "Warnung, dass der Boost-Vorrat fast erschöpft ist.",
        proto_path: "vehicle.flight.instruments.boost.critical",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("problem"),
        state_class: None,
        icon: "mdi:gauge-low",
    },
    SensorDef {
        key: "altitude",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Höhe (Meeresspiegel)",
        description_de: "Flughöhe über dem planetaren Nullniveau in Metern.",
        proto_path: "vehicle.flight.instruments.altitude",
        ha_component: "sensor",
        unit: Some("m"),
        device_class: Some("distance"),
        state_class: Some("measurement"),
        icon: "mdi:altimeter",
    },
    SensorDef {
        key: "radar_altitude",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Höhe über Grund",
        description_de: "Per Radar gemessener Abstand direkt zur Oberfläche unter dem Schiff in Metern.",
        proto_path: "vehicle.flight.instruments.radar_altitude",
        ha_component: "sensor",
        unit: Some("m"),
        device_class: Some("distance"),
        state_class: Some("measurement"),
        icon: "mdi:altimeter",
    },
    SensorDef {
        key: "vertical_speed",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Steigrate",
        description_de: "Vertikale Steig- bzw. Sinkgeschwindigkeit in m/s.",
        proto_path: "vehicle.flight.instruments.vertical_speed_indicator",
        ha_component: "sensor",
        unit: Some("m/s"),
        device_class: Some("speed"),
        state_class: Some("measurement"),
        icon: "mdi:arrow-up-down",
    },
    SensorDef {
        key: "air_density",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Luftdichte",
        description_de: "Atmosphärendichte außerhalb des Schiffs in kg/m³ (im All = 0).",
        proto_path: "vehicle.flight.instruments.atmospheric_density",
        ha_component: "sensor",
        unit: Some("kg/m³"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:weather-fog",
    },
    SensorDef {
        key: "heading",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Kurs (Heading)",
        description_de: "Kompasskurs des Schiffs in Grad (0°–360°).",
        proto_path: "vehicle.flight.instruments.heading",
        ha_component: "sensor",
        unit: Some("°"),
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:compass",
    },
    SensorDef {
        key: "landed",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Gelandet",
        description_de: "Zeigt an, ob das Schiff Boden- oder Padkontakt hat.",
        proto_path: "vehicle.flight.state.is_landed",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:airplane-landing",
    },
    SensorDef {
        key: "gear",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Fahrwerk",
        description_de: "Zustand des Landefahrwerks (Eingefahren, Fährt aus, Ausgefahren, Fährt ein).",
        proto_path: "vehicle.flight.state.gear",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:airplane-landing",
    },
    SensorDef {
        key: "vtol",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "VTOL",
        description_de: "Zustand der schwenkbaren Senkrechtstarter-Triebwerke (VTOL).",
        proto_path: "vehicle.flight.state.vtol",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:helicopter",
    },
    SensorDef {
        key: "transformation",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Schiffskonfiguration (Umbau)",
        description_de: "Status beweglicher Flügel/Rumpf-Modi (z. B. Scorpius, Corsair, Hull-C).",
        proto_path: "vehicle.flight.state.transformation",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:swap-horizontal",
    },
    SensorDef {
        key: "coupled",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "IFCS Coupled",
        description_de: "IFCS-Flugmodus: Coupled gleicht Trägheit automatisch aus (Decoupled = freies Driften).",
        proto_path: "vehicle.flight.settings.ifcs_coupled.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "cruise",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Tempomat (Cruise)",
        description_de: "IFCS Cruise Mode hält die gesetzte Zielgeschwindigkeit automatisch.",
        proto_path: "vehicle.flight.settings.ifcs_cruise_mode.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "speed_limiter",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Speed Limiter",
        description_de: "IFCS Geschwindigkeitsbegrenzer aktiviert oder deaktiviert.",
        proto_path: "vehicle.flight.settings.ifcs_speed_limiter.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "g_safe",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "G-Safe",
        description_de: "IFCS G-Safe begrenzt Manöver so, dass der Pilot kein Blackout/Redout erleidet.",
        proto_path: "vehicle.flight.settings.ifcs_g_safe.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "gravity_compensation",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Gravitationsausgleich",
        description_de: "IFCS gleicht Planeten-Schwerkraft automatisch aus, damit das Schiff schwebt.",
        proto_path: "vehicle.flight.settings.ifcs_gravity_compensation.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "proximity_assist",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Näherungsassistent",
        description_de: "IFCS Proximity Assist reduziert Schub in der Nähe von Hindernissen.",
        proto_path: "vehicle.flight.settings.ifcs_proximity_assist.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "landing_assist",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Landeassistent",
        description_de: "IFCS-Assistent für sanftes Aufsetzen bei ausgefahrenem Fahrwerk.",
        proto_path: "vehicle.flight.settings.ifcs_proximity_assist_landing.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "stability",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Stabilitätsassistent",
        description_de: "IFCS-Stabilisierung dämpft unerwünschte Drehbewegungen.",
        proto_path: "vehicle.flight.settings.ifcs_stability.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "ifcs_core",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "IFCS Kern",
        description_de: "Status des zentralen Intelligent Flight Control Systems (IFCS).",
        proto_path: "vehicle.flight.settings.ifcs_core.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "wind_compensation",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Windausgleich",
        description_de: "IFCS kompensiert seitliche Windböen in der Atmosphäre automatisch.",
        proto_path: "vehicle.flight.settings.ifcs_wind_compensation.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:weather-windy",
    },
    SensorDef {
        key: "ifcs_esp",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "IFCS ESP",
        description_de: "Enhanced Stick Precision: glättet Steuereingaben bei Annäherung ans Ziel.",
        proto_path: "vehicle.flight.settings.ifcs_esp.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "command_behaviour",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Command Behaviour",
        description_de: "IFCS Command Behaviour (steuert wie Eingaben in Geschwindigkeits- vs. Schubbefehle übersetzt werden).",
        proto_path: "vehicle.flight.settings.ifcs_command_behaviour.active",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "hud_scm",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "HUD erweitert (SCM)",
        description_de: "Erweitertes Flug-HUD im Kampf-/Standardmodus (SCM) aktiviert.",
        proto_path: "vehicle.flight.settings.advanced_hud_enabled_scm",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:monitor",
    },
    SensorDef {
        key: "hud_nav",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "HUD erweitert (NAV)",
        description_de: "Erweitertes Flug-HUD im Navigations-/Quantummodus (NAV) aktiviert.",
        proto_path: "vehicle.flight.settings.advanced_hud_enabled_nav",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:monitor",
    },
    SensorDef {
        key: "hud_labels",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "HUD Beschriftungen",
        description_de: "Zusätzliche Textbeschriftungen im Cockpit-HUD angezeigt.",
        proto_path: "vehicle.flight.settings.advanced_hud_labels",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:label",
    },
    SensorDef {
        key: "course_prediction",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Kursvorhersage",
        description_de: "Berechnet und zeigt den voraussichtlichen Flugvektor auf dem HUD.",
        proto_path: "vehicle.flight.settings.course_prediction",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:chart-line",
    },
    SensorDef {
        key: "spacebrake_boost",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Spacebrake mit Boost",
        description_de: "Nutzt beim Betätigen der Raumbremse automatisch den Boost für stärkeres Abbremsen.",
        proto_path: "vehicle.flight.settings.ifcs_spacebreak_enables_boost",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:car-brake-alert",
    },
    SensorDef {
        key: "g_safe_off_on_boost",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "G-Safe aus bei Boost",
        description_de: "Deaktiviert G-Safe vorübergehend, solange Boost aktiv ist.",
        proto_path: "vehicle.flight.settings.ifcs_g_safe_disabled_by_boost",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:tune",
    },
    SensorDef {
        key: "night_vision",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Nachtsicht (Cockpit)",
        description_de: "Restlichtverstärkung (Light Amplification) im Cockpit aktiv.",
        proto_path: "vehicle.flight.settings.flight_light_amplification",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:weather-night",
    },

    // === Energie & Warnungen (power) ===
    SensorDef {
        key: "power_plants",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Reaktoren (Powerplants)",
        description_de: "Haupt-Energieversorgung / Reaktoren des Schiffs eingeschaltet.",
        proto_path: "vehicle.state.power.powerplants",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:power",
    },
    SensorDef {
        key: "power_engines",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Triebwerke",
        description_de: "Haupttriebwerke und Steuerdüsen mit Strom versorgt.",
        proto_path: "vehicle.state.power.engines",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:power",
    },
    SensorDef {
        key: "power_shields",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Schildgeneratoren",
        description_de: "Schildgeneratoren eingeschaltet.",
        proto_path: "vehicle.state.power.shield_generators",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:shield",
    },
    SensorDef {
        key: "power_shield_emitters",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Schildemitter",
        description_de: "Schildemitter aktiv.",
        proto_path: "vehicle.state.power.shield_emitters",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:shield",
    },
    SensorDef {
        key: "power_weapons",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Waffensysteme",
        description_de: "Schiffswaffen mit Strom versorgt.",
        proto_path: "vehicle.state.power.weapons",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:pistol",
    },
    SensorDef {
        key: "power_coolers",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Kühler",
        description_de: "Kühlsysteme des Schiffs eingeschaltet.",
        proto_path: "vehicle.state.power.coolers",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:fan",
    },
    SensorDef {
        key: "power_life_support",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Lebenserhaltung",
        description_de: "Lebenserhaltung und Kabinenatmosphäre aktiv.",
        proto_path: "vehicle.state.power.life_support",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:lungs",
    },
    SensorDef {
        key: "power_gravity",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Schwerkraftgenerator",
        description_de: "Künstliche Schwerkraft an Bord eingeschaltet.",
        proto_path: "vehicle.state.power.gravity_generators",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:arrow-down-circle",
    },
    SensorDef {
        key: "power_sensors",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Sensorik",
        description_de: "Radar und Schiffs-Sensorik mit Strom versorgt.",
        proto_path: "vehicle.state.power.sensors",
        ha_component: "binary_sensor",
        unit: None,
        device_class: Some("power"),
        state_class: None,
        icon: "mdi:radar",
    },
    SensorDef {
        key: "warn_hit",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Beschuss",
        description_de: "Annunciator-Warnlampe bei Treffern auf Schilde oder Hülle (Ruhig / Warnung / Alarm).",
        proto_path: "vehicle.state.annunciators.hit",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:flash-alert",
    },
    SensorDef {
        key: "warn_prox",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Nähe",
        description_de: "Kollisions- bzw. Näherungswarnung bei Hindernissen.",
        proto_path: "vehicle.state.annunciators.prox",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:radar",
    },
    SensorDef {
        key: "warn_missile",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Rakete",
        description_de: "Raketen-Zielerfassung bzw. anfliegende Rakete.",
        proto_path: "vehicle.state.annunciators.misl",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:rocket-launch-outline",
    },
    SensorDef {
        key: "warn_power",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Energie",
        description_de: "Warnleuchte für Energieversorgung / Reaktorüberlastung.",
        proto_path: "vehicle.state.annunciators.pwr",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },
    SensorDef {
        key: "warn_weapons",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Waffen",
        description_de: "Warnleuchte für Waffenzustand oder Überhitzung.",
        proto_path: "vehicle.state.annunciators.wpn",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },
    SensorDef {
        key: "warn_thrusters",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Triebwerke",
        description_de: "Warnleuchte für Schubdüsen-Schäden oder -Ausfall.",
        proto_path: "vehicle.state.annunciators.thr",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },
    SensorDef {
        key: "warn_shields",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Schilde",
        description_de: "Warnleuchte bei niedrigen oder ausgefallenen Schilden.",
        proto_path: "vehicle.state.annunciators.shld",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },
    SensorDef {
        key: "warn_cooling",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Kühlung",
        description_de: "Warnleuchte bei unzureichender Kühlleistung.",
        proto_path: "vehicle.state.annunciators.cool",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },
    SensorDef {
        key: "warn_quantum",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Quantum",
        description_de: "Warnleuchte für den Quantum Drive.",
        proto_path: "vehicle.state.annunciators.qdrv",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },
    SensorDef {
        key: "warn_radar",
        group: "power",
        category_de: "Energie & Warnungen",
        name_de: "Warnung: Radar",
        description_de: "Warnleuchte für das Schiffsradar (z. B. gegnerischer Lock).",
        proto_path: "vehicle.state.annunciators.radr",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:alert",
    },

    // === Waffen & Türme (weapons) ===
    SensorDef {
        key: "weapon_preset",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffengruppe",
        description_de: "Name bzw. Index des aktuell gewählten Waffen-Presets.",
        proto_path: "weapons.preset_name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "weapon_count",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffen Anzahl",
        description_de: "Gesamtanzahl erkannter Schiffswaffen.",
        proto_path: "weapons.weapons.len",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:pistol",
    },
    SensorDef {
        key: "weapons_ready",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffen feuerbereit",
        description_de: "Anzahl der Waffen im aktiven Preset, die aktuell feuerbereit sind.",
        proto_path: "weapons.weapons[].ready_to_fire",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:pistol",
    },
    SensorDef {
        key: "weapon_list",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffenliste",
        description_de: "Kommagetrennte Liste der Namen aller installierten Waffen.",
        proto_path: "weapons.weapons[].name",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:format-list-bulleted",
    },
    SensorDef {
        key: "decoys",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Täuschkörper (Decoys)",
        description_de: "Verbleibende Anzahl an Täuschkörpern gegen Raketen.",
        proto_path: "weapons.countermeasures[DECOY]",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:fire",
    },
    SensorDef {
        key: "noise",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Störkörper (Noise)",
        description_de: "Verbleibende Anzahl an Störkörpern (Radar-Unterbrechung).",
        proto_path: "weapons.countermeasures[NOISE]",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: Some("measurement"),
        icon: "mdi:blur",
    },
    SensorDef {
        key: "gimbals_locked",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Gimbals fixiert",
        description_de: "Zeigt an, ob schwenkbare Waffenaufhängungen (Gimbals) fest arretiert sind.",
        proto_path: "weapons.settings.gimbals_locked",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs-gps",
    },
    SensorDef {
        key: "staggered_fire",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Staffelfeuer",
        description_de: "Waffen feuern versetzt nacheinander statt gleichzeitig (höhere Feuerrate).",
        proto_path: "weapons.settings.staggered_fire",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "precision_lines",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Ziellinien (Precision Lines)",
        description_de: "Zeigt feine Ziel-Hilfslinien zum Vorhaltepunkt (PIP).",
        proto_path: "weapons.settings.precision_lines",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "lag_pips",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Lag-Pips aktiv",
        description_de: "Verwendet Lag-Pips (zeigt wo Schüsse landen) statt Lead-Pips (wohin man zielen muss).",
        proto_path: "weapons.settings.use_lag_pips",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "single_pip",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Einzel-Pip",
        description_de: "Fasst Zielmarker verschiedener Waffengeschwindigkeiten zu einem Pip zusammen.",
        proto_path: "weapons.settings.use_single_pips",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "fading_pips",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Pip-Fading",
        description_de: "Blendet Zielmarker bei geringer Genauigkeit automatisch sanft aus.",
        proto_path: "weapons.settings.use_fading_pips",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "weapon_ui_large",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffen-UI vergrößert",
        description_de: "Vergrößerte Zoom-Darstellung des Ziel-HUDs aktiviert.",
        proto_path: "weapons.settings.magnified_ui",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:magnify-plus",
    },
    SensorDef {
        key: "fallback_convergence",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Ersatz-Konvergenz",
        description_de: "Nutzt die Standard-Konvergenzdistanz, wenn kein Ziel anvisiert ist.",
        proto_path: "weapons.settings.fallback_convergence_distance",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:crosshairs",
    },
    SensorDef {
        key: "turret_night_vision",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Turm-Nachtsicht",
        description_de: "Restlichtverstärkung in einem Geschützturm aktiv.",
        proto_path: "turret.light_amplification",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:weather-night",
    },

    // === Ergänzte Werte ===
    SensorDef {
        key: "coupled_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "IFCS Coupled verfügbar",
        description_de: "Zeigt an, ob „IFCS Coupled“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_coupled.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "cruise_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Tempomat (Cruise) verfügbar",
        description_de: "Zeigt an, ob „Tempomat (Cruise)“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_cruise_mode.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "speed_limiter_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Speed Limiter verfügbar",
        description_de: "Zeigt an, ob „Speed Limiter“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_speed_limiter.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "g_safe_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "G-Safe verfügbar",
        description_de: "Zeigt an, ob „G-Safe“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_g_safe.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "gravity_compensation_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Gravitationsausgleich verfügbar",
        description_de: "Zeigt an, ob „Gravitationsausgleich“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_gravity_compensation.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "proximity_assist_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Näherungsassistent verfügbar",
        description_de: "Zeigt an, ob „Näherungsassistent“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_proximity_assist.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "landing_assist_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Landeassistent verfügbar",
        description_de: "Zeigt an, ob „Landeassistent“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_proximity_assist_landing.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "stability_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Stabilitätsassistent verfügbar",
        description_de: "Zeigt an, ob „Stabilitätsassistent“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_stability.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "ifcs_core_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "IFCS Kern verfügbar",
        description_de: "Zeigt an, ob „IFCS Kern“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_core.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "wind_compensation_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Windausgleich verfügbar",
        description_de: "Zeigt an, ob „Windausgleich“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_wind_compensation.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "ifcs_esp_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "IFCS ESP verfügbar",
        description_de: "Zeigt an, ob „IFCS ESP“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_esp.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "command_behaviour_available",
        group: "flight",
        category_de: "Flug & IFCS",
        name_de: "Command Behaviour verfügbar",
        description_de: "Zeigt an, ob „Command Behaviour“ in diesem Schiff verfügbar ist (nicht, ob es gerade aktiv ist).",
        proto_path: "vehicle.flight.settings.ifcs_command_behaviour.enabled",
        ha_component: "binary_sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:check-circle-outline",
    },
    SensorDef {
        key: "contract_ends_at",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftrag läuft ab",
        description_de: "Zeitpunkt, an dem die verfolgte Mission abläuft (leer, wenn ohne Zeitlimit).",
        proto_path: "actor.state.tracked_contract.details.ends_at_unix_ms",
        ha_component: "sensor",
        unit: None,
        device_class: Some("timestamp"),
        state_class: None,
        icon: "mdi:timer-sand",
    },
    SensorDef {
        key: "contract_id",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftrags-ID",
        description_de: "Technische Kennung der verfolgten Mission.",
        proto_path: "actor.state.tracked_contract.details.contract_id",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:identifier",
    },
    SensorDef {
        key: "contract_revision",
        group: "actor",
        category_de: "Charakter",
        name_de: "Auftrags-Änderungsnummer",
        description_de: "Zähler des Spiels, der sich bei Änderungen am verfolgten Auftrag erhöht.",
        proto_path: "actor.state.tracked_contract.revision",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:counter",
    },
    SensorDef {
        key: "weapon_preset_number",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffen-Preset Nummer",
        description_de: "Nummer der gewählten Waffengruppe (ab 1).",
        proto_path: "weapons.preset_index",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:numeric",
    },
    SensorDef {
        key: "weapons_powered",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffen mit Strom",
        description_de: "Anzahl der Waffen, die gerade mit Energie versorgt sind.",
        proto_path: "weapons.weapons[].is_powered",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:flash",
    },
    SensorDef {
        key: "weapons_in_preset",
        group: "weapons",
        category_de: "Waffen & Türme",
        name_de: "Waffen im Preset",
        description_de: "Anzahl der Waffen in der gewählten Waffengruppe.",
        proto_path: "weapons.weapons[].contained_in_preset",
        ha_component: "sensor",
        unit: None,
        device_class: None,
        state_class: None,
        icon: "mdi:format-list-checks",
    },
    SensorDef {
        key: "universe_time",
        group: "debug",
        category_de: "Performance & Debug",
        name_de: "Universumszeit",
        description_de: "Aktuelle Uhrzeit im Spieluniversum laut Spiel.",
        proto_path: "game.debug.universe_time_unix_ms",
        ha_component: "sensor",
        unit: None,
        device_class: Some("timestamp"),
        state_class: None,
        icon: "mdi:clock-outline",
    },
];

pub fn all_sensor_keys() -> Vec<String> {
    SENSORS.iter().map(|s| s.key.to_string()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keeps_contract_details_until_untracked() {
        let frame = |tracked_contract| TelemetryStreamResponse {
            actor: Some(ActorFrame {
                state: Some(ActorState { tracked_contract, ..Default::default() }),
                ..Default::default()
            }),
            ..Default::default()
        };
        let mut cache = ContractCache::default();
        let mut run = |resp: TelemetryStreamResponse| {
            let mut values = extract_telemetry(&resp);
            cache.apply(&resp, &mut values);
            values
        };

        let first = run(frame(Some(ActorContract {
            revision: 1,
            details: Some(ContractDetails { title: "Pilot in Distress".into(), ..Default::default() }),
        })));
        assert_eq!(first["contract"], json!("Pilot in Distress"));
        assert_eq!(first["contract_objective"], Value::Null);

        let next = run(frame(Some(ActorContract { revision: 1, details: None })));
        assert_eq!(next["contract"], json!("Pilot in Distress"));

        let gone = run(frame(None));
        assert_eq!(gone["contract"], Value::Null);
        let after = run(frame(Some(ActorContract { revision: 2, details: None })));
        assert!(!after.contains_key("contract"));
    }

    #[test]
    fn extracts_vehicle_and_actor_telemetry() {
        let resp = TelemetryStreamResponse {
            header: None,
            game: Some(GameFrame {
                state: GameState::InGame as i32,
                menu_open: false,
                game_mode: "Persistent Universe".into(),
                debug: Some(GameDebugInfo {
                    fps: 64.32,
                    frame_time_ms: 15.54,
                    main_thread_ms: 8.1,
                    render_thread_ms: 7.2,
                    gpu_ms: Some(12.3),
                    vram: None,
                    network: None,
                    server: None,
                    universe_time_unix_ms: 0,
                    shard_id: None,
                    shard_name: Some("eu-west-01".into()),
                }),
            }),
            vehicle: Some(VehicleFrame {
                state: Some(VehicleState {
                    name: "C1 Spirit".into(),
                    class_name: "CRUS_Spirit_C1".into(),
                    manufacturer: "Crusader".into(),
                    r#type: VehicleType::Spaceship as i32,
                    lights_enabled: true,
                    doors: None,
                    annunciators: None,
                    flight: Some(VehicleFlight {
                        state: Some(VehicleFlightState {
                            is_landed: false,
                            gear: Some(VehicleComponentDeploymentState::Retracted as i32),
                            vtol: None,
                            transformation: None,
                        }),
                        settings: None,
                        instruments: Some(VehicleFlightInstruments {
                            speed: 215.4,
                            hydrogen_fuel: 0.875,
                            quantum_fuel: Some(0.95),
                            g_meter: Some(Gauge { current: 1.4, max: 5.8 }),
                            boost: None,
                            altitude: Some(1200.0),
                            radar_altitude: 420.5,
                            vertical_speed_indicator: 12.3,
                            atmospheric_density: 0.45,
                            heading: 180.0,
                        }),
                    }),
                    power: None,
                    shields: Some(VehicleShields { level: 0.92, faces: vec![1.0, 0.9, 0.85, 0.95] }),
                    health: Some(1.0),
                    master_mode: Some(VehicleMasterModeState {
                        mode: VehicleMasterMode::Scm as i32,
                        spooled: true,
                    }),
                    quantum_travel: None,
                }),
            }),
            weapons: None,
            events: None,
            actor: Some(ActorFrame {
                vitals: Some(ActorVitals {
                    health: Some(Gauge { current: 98.0, max: 100.0 }),
                    oxygen: None,
                    hunger: None,
                    thirst: None,
                    body_temperature: None,
                    heart_rate: 72.0,
                    gravity: 1.0,
                    pressure: 1.0,
                    intoxication_level: 0,
                }),
                state: None,
                environment: None,
            }),
            force_feedback: None,
            turret: None,
        };

        let vals = extract_telemetry(&resp);
        assert_eq!(vals.get("game_state"), Some(&json!("Im Spiel")));
        assert_eq!(vals.get("fps"), Some(&json!(64.3)));
        assert_eq!(vals.get("ship_name"), Some(&json!("C1 Spirit")));
        assert_eq!(vals.get("speed"), Some(&json!(215.4)));
        assert_eq!(vals.get("g_force_max"), Some(&json!(5.8)));
        assert_eq!(vals.get("hydrogen"), Some(&json!(87.5)));
        assert_eq!(vals.get("gear"), Some(&json!("Eingefahren")));
        assert_eq!(vals.get("master_mode"), Some(&json!("SCM")));
        assert_eq!(vals.get("health"), Some(&json!(98.0)));
        assert_eq!(unix_ms_to_iso(1_700_000_000_000), json!("2023-11-14T22:13:20+00:00"));
        assert_eq!(unix_ms_to_iso(0), Value::Null);
        for key in vals.keys() {
            assert!(SENSORS.iter().any(|s| s.key == key), "Wert ohne Sensor: {key}");
        }
        // Die Auswahl bei den Warnungen richtet sich nach Art, Einheit und festen Werten.
        for s in SENSORS {
            let options = crate::bridge::known_values(s.key, s.ha_component);
            match vals.get(s.key) {
                Some(Value::Bool(_)) => assert_eq!(s.ha_component, "binary_sensor", "{}", s.key),
                Some(Value::Number(_)) => assert!(options.is_empty(), "{}", s.key),
                Some(Value::String(v)) => {
                    assert!(s.unit.is_none(), "{}", s.key);
                    assert!(options.is_empty() || options.contains(v), "{}: {v}", s.key);
                }
                _ => {}
            }
        }
    }
}

/// Wandelt Unix-Millisekunden in einen ISO-8601-Zeitstempel (UTC) um.
fn unix_ms_to_iso(ms: i64) -> Value {
    if ms <= 0 {
        return Value::Null;
    }
    let secs = ms / 1000;
    let (days, rest) = (secs / 86_400, secs % 86_400);
    // Kalenderberechnung nach Howard Hinnant ("civil_from_days")
    let z = days + 719_468;
    let era = z / 146_097;
    let doe = z - era * 146_097;
    let yoe = (doe - doe / 1460 + doe / 36_524 - doe / 146_096) / 365;
    let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
    let mp = (5 * doy + 2) / 153;
    let day = doy - (153 * mp + 2) / 5 + 1;
    let month = if mp < 10 { mp + 3 } else { mp - 9 };
    let year = yoe + era * 400 + i64::from(month <= 2);
    json!(format!(
        "{year:04}-{month:02}-{day:02}T{:02}:{:02}:{:02}+00:00",
        rest / 3600,
        rest % 3600 / 60,
        rest % 60
    ))
}

fn round1(v: f32) -> f64 {
    ((v as f64) * 10.0).round() / 10.0
}

fn round2(v: f32) -> f64 {
    ((v as f64) * 100.0).round() / 100.0
}

fn pct_from_ratio(v: f32) -> f64 {
    if v <= 1.05 {
        round1(v * 100.0)
    } else {
        round1(v)
    }
}

fn gauge_pct(g: &Option<Gauge>) -> Option<f64> {
    let g = g.as_ref()?;
    if g.max > 0.0 {
        Some(round1((g.current / g.max) * 100.0))
    } else {
        Some(round1(g.current))
    }
}

fn deployment_de(val: Option<i32>) -> Value {
    match val.and_then(|v| VehicleComponentDeploymentState::try_from(v).ok()) {
        Some(VehicleComponentDeploymentState::Retracted) => json!("Eingefahren"),
        Some(VehicleComponentDeploymentState::Deploying) => json!("Fährt aus"),
        Some(VehicleComponentDeploymentState::Deployed) => json!("Ausgefahren"),
        Some(VehicleComponentDeploymentState::Retracting) => json!("Fährt ein"),
        _ => Value::Null,
    }
}

fn annunciator_de(val: i32) -> Value {
    match vehicle_annunciator::AnnunciatorState::try_from(val).ok() {
        Some(vehicle_annunciator::AnnunciatorState::Nominal)
        | Some(vehicle_annunciator::AnnunciatorState::Off) => json!("Ruhig"),
        Some(vehicle_annunciator::AnnunciatorState::MinorFlashing)
        | Some(vehicle_annunciator::AnnunciatorState::MinorOn) => json!("Warnung"),
        Some(vehicle_annunciator::AnnunciatorState::MajorFlashing)
        | Some(vehicle_annunciator::AnnunciatorState::MajorOn) => json!("Alarm"),
        _ => Value::Null,
    }
}

pub fn extract_telemetry(resp: &TelemetryStreamResponse) -> HashMap<String, Value> {
    let mut out = HashMap::new();

    // GameFrame
    if let Some(ref game) = resp.game {
        let gs = match GameState::try_from(game.state).ok() {
            Some(GameState::FrontEnd) => json!("Menü"),
            Some(GameState::Loading) => json!("Laden"),
            Some(GameState::InGame) => json!("Im Spiel"),
            _ => Value::Null,
        };
        out.insert("game_state".into(), gs);
        out.insert("menu_open".into(), json!(game.menu_open));
        if !game.game_mode.is_empty() {
            out.insert("game_mode".into(), json!(game.game_mode));
        }
        if let Some(ref dbg) = game.debug {
            out.insert("fps".into(), json!(round1(dbg.fps)));
            out.insert("frame_time".into(), json!(round2(dbg.frame_time_ms)));
            out.insert("main_thread_time".into(), json!(round2(dbg.main_thread_ms)));
            out.insert("render_thread_time".into(), json!(round2(dbg.render_thread_ms)));
            if let Some(gpu) = dbg.gpu_ms {
                out.insert("gpu_time".into(), json!(round2(gpu)));
            }
            if let Some(ref vram) = dbg.vram {
                out.insert("vram_used".into(), json!(vram.used_mb));
                out.insert("vram_budget".into(), json!(vram.budget_mb));
            }
            if let Some(ref net) = dbg.network {
                out.insert("ping".into(), json!(round1(net.ping_ms)));
                out.insert("packet_loss".into(), json!(round2(net.packet_loss_percent)));
                out.insert("traffic_in".into(), json!((net.bits_per_second_in as f64 / 1000.0).round()));
                out.insert("traffic_out".into(), json!((net.bits_per_second_out as f64 / 1000.0).round()));
            }
            if let Some(ref srv) = dbg.server {
                out.insert("server_fps".into(), json!(round1(srv.fps)));
                out.insert("server_frame_min".into(), json!(round2(srv.min_frame_time_ms)));
                out.insert("server_frame_max".into(), json!(round2(srv.max_frame_time_ms)));
                out.insert("server_hitches".into(), json!(srv.hitch_count));
            }
            if let Some(ref sn) = dbg.shard_name {
                out.insert("shard".into(), json!(sn));
            }
            out.insert("universe_time".into(), unix_ms_to_iso(dbg.universe_time_unix_ms));
            if let Some(ref sid) = dbg.shard_id {
                out.insert("shard_id".into(), json!(sid));
            }
        }
    }

    // ActorFrame
    if let Some(ref actor) = resp.actor {
        if let Some(ref vit) = actor.vitals {
            if let Some(v) = gauge_pct(&vit.health) {
                out.insert("health".into(), json!(v));
            }
            if let Some(v) = gauge_pct(&vit.oxygen) {
                out.insert("oxygen".into(), json!(v));
            }
            if let Some(v) = gauge_pct(&vit.hunger) {
                out.insert("hunger".into(), json!(v));
            }
            if let Some(v) = gauge_pct(&vit.thirst) {
                out.insert("thirst".into(), json!(v));
            }
            if let Some(ref bt) = vit.body_temperature {
                out.insert("body_temperature".into(), json!(round1(bt.current)));
            }
            out.insert("heart_rate".into(), json!(round1(vit.heart_rate)));
            out.insert("gravity".into(), json!(round2(vit.gravity)));
            out.insert("pressure".into(), json!(round2(vit.pressure)));
            out.insert("intoxication".into(), json!(vit.intoxication_level));
        }
        if let Some(ref env) = actor.environment {
            out.insert("outside_temperature".into(), json!(round1(env.external_temperature)));
            out.insert("radiation".into(), json!(round2(env.ambient_radiation_rate)));
            out.insert("breathable".into(), json!(env.breathable_atmosphere));
        }
        if let Some(ref st) = actor.state {
            if !st.player_name.is_empty() {
                out.insert("player_name".into(), json!(st.player_name));
            }
            let loco = match ActorLocomotionState::try_from(st.locomotion).ok() {
                Some(ActorLocomotionState::OnFoot) => json!("Zu Fuß"),
                Some(ActorLocomotionState::Eva) => json!("EVA"),
                Some(ActorLocomotionState::Seated) => json!("Sitzt"),
                _ => Value::Null,
            };
            out.insert("locomotion".into(), loco);
            let role = match ActorCrewRole::try_from(st.crew_role).ok() {
                Some(ActorCrewRole::Pilot) => json!("Pilot"),
                Some(ActorCrewRole::Gunner) => json!("Schütze"),
                Some(ActorCrewRole::Crew) => json!("Crew"),
                _ => Value::Null,
            };
            out.insert("crew_role".into(), role);
            if !st.seat_name.is_empty() {
                out.insert("seat".into(), json!(st.seat_name));
            }
            let op_mode = match st.operator_mode.and_then(|v| ActorOperatorMode::try_from(v).ok()) {
                Some(ActorOperatorMode::Inactive) => json!("Inaktiv"),
                Some(ActorOperatorMode::Flight) => json!("Flug"),
                Some(ActorOperatorMode::Combat) => json!("Kampf"),
                Some(ActorOperatorMode::Turret) => json!("Turm"),
                Some(ActorOperatorMode::Missile) => json!("Raketen"),
                Some(ActorOperatorMode::Scanning) => json!("Scannen"),
                Some(ActorOperatorMode::Mining) => json!("Mining"),
                Some(ActorOperatorMode::QuantumNavigation) => json!("Quantum"),
                Some(ActorOperatorMode::Refuel) => json!("Tanken"),
                Some(ActorOperatorMode::Salvage) => json!("Salvage"),
                _ => Value::Null,
            };
            out.insert("operator_mode".into(), op_mode);
            out.insert("credits".into(), json!(st.uec_balance));
            out.insert("crime_stat".into(), json!(st.crime_stat));
            if let Some(ref loc) = st.location {
                let names: Vec<String> = loc
                    .hierarchy
                    .iter()
                    .map(|l| {
                        if !l.display_name.is_empty() {
                            l.display_name.clone()
                        } else {
                            l.id.clone()
                        }
                    })
                    .filter(|s| !s.is_empty())
                    .collect();
                if let Some(sys) = names.first() {
                    out.insert("system".into(), json!(sys));
                }
                if let Some(last) = names.last() {
                    out.insert("location".into(), json!(last));
                }
                if !names.is_empty() {
                    out.insert("location_path".into(), json!(names.join(" > ")));
                }
                if let Some(ref jur) = loc.jurisdiction {
                    let jname = if !jur.display_name.is_empty() {
                        &jur.display_name
                    } else {
                        &jur.id
                    };
                    out.insert("jurisdiction".into(), json!(jname));
                }
                out.insert("armistice".into(), json!(loc.armistice_zone));
            }
            if let Some(ref tc) = st.tracked_contract {
                out.insert("contract_revision".into(), json!(tc.revision));
                if let Some(ref det) = tc.details {
                    out.insert("contract".into(), json!(det.title));
                    out.insert("contract_id".into(), json!(det.contract_id));
                    out.insert(
                        "contract_ends_at".into(),
                        det.ends_at_unix_ms.map(unix_ms_to_iso).unwrap_or(Value::Null),
                    );
                    out.insert("contract_giver".into(), json!(det.giver_name));
                    if let Some(ref obj) = det.current_objective {
                        out.insert("contract_objective".into(), json!(obj.text));
                    }
                    out.insert(
                        "contract_progress".into(),
                        json!(format!("{}/{}", det.objectives_completed, det.objectives_total)),
                    );
                }
            }
        }
    }

    // VehicleFrame
    if let Some(ref veh) = resp.vehicle {
        if let Some(ref st) = veh.state {
            if !st.name.is_empty() {
                out.insert("ship_name".into(), json!(st.name));
            }
            if !st.class_name.is_empty() {
                out.insert("ship_class".into(), json!(st.class_name));
            }
            if !st.manufacturer.is_empty() {
                out.insert("manufacturer".into(), json!(st.manufacturer));
            }
            let vtype = match VehicleType::try_from(st.r#type).ok() {
                Some(VehicleType::Spaceship) => json!("Raumschiff"),
                Some(VehicleType::Ground) => json!("Bodenfahrzeug"),
                Some(VehicleType::Gravlev) => json!("Gravlev"),
                Some(VehicleType::Boat) => json!("Boot"),
                _ => Value::Null,
            };
            out.insert("ship_type".into(), vtype);
            if let Some(h) = st.health {
                out.insert("hull".into(), json!(pct_from_ratio(h)));
            }
            out.insert("lights".into(), json!(st.lights_enabled));
            if let Some(ref doors) = st.doors {
                let open = match vehicle_door_state::DoorOpenState::try_from(doors.open_state).ok() {
                    Some(vehicle_door_state::DoorOpenState::Opened) => json!(true),
                    Some(vehicle_door_state::DoorOpenState::Closed) => json!(false),
                    _ => Value::Null,
                };
                let locked = match vehicle_door_state::DoorLockState::try_from(doors.lock_state).ok() {
                    Some(vehicle_door_state::DoorLockState::Locked) => json!(true),
                    Some(vehicle_door_state::DoorLockState::Unlocked) => json!(false),
                    _ => Value::Null,
                };
                out.insert("doors_open".into(), open);
                out.insert("doors_locked".into(), locked);
            }
            if let Some(ref sh) = st.shields {
                out.insert("shields".into(), json!(pct_from_ratio(sh.level)));
                if let Some(v) = sh.faces.first() {
                    out.insert("shield_front".into(), json!(pct_from_ratio(*v)));
                }
                if let Some(v) = sh.faces.get(1) {
                    out.insert("shield_back".into(), json!(pct_from_ratio(*v)));
                }
                if let Some(v) = sh.faces.get(2) {
                    out.insert("shield_left".into(), json!(pct_from_ratio(*v)));
                }
                if let Some(v) = sh.faces.get(3) {
                    out.insert("shield_right".into(), json!(pct_from_ratio(*v)));
                }
            }
            if let Some(ref mm) = st.master_mode {
                let m = match VehicleMasterMode::try_from(mm.mode).ok() {
                    Some(VehicleMasterMode::Navigation) => json!("NAV"),
                    Some(VehicleMasterMode::Scm) => json!("SCM"),
                    Some(VehicleMasterMode::Stealth) => json!("Stealth"),
                    _ => Value::Null,
                };
                out.insert("master_mode".into(), m);
                out.insert("master_mode_ready".into(), json!(mm.spooled));
            }
            if let Some(ref qt) = st.quantum_travel {
                let qs = match QuantumTravelState::try_from(qt.state).ok() {
                    Some(QuantumTravelState::Off) => json!("Aus"),
                    Some(QuantumTravelState::Idle) => json!("Bereit"),
                    Some(QuantumTravelState::Aligning) => json!("Ausrichten"),
                    Some(QuantumTravelState::Traveling) => json!("Quantumflug"),
                    Some(QuantumTravelState::Cooldown) => json!("Abkühlen"),
                    _ => Value::Null,
                };
                out.insert("quantum_state".into(), qs);
                out.insert("quantum_spool".into(), json!(pct_from_ratio(qt.spool_ratio)));
                out.insert("quantum_calibration".into(), json!(pct_from_ratio(qt.calibration_ratio)));
                if let Some(ref dest) = qt.destination {
                    let dn = if !dest.display_name.is_empty() {
                        &dest.display_name
                    } else {
                        &dest.id
                    };
                    out.insert("quantum_destination".into(), json!(dn));
                }
                if let Some(eta) = qt.eta_seconds {
                    out.insert("quantum_eta".into(), json!(round1(eta)));
                }
                if let Some(dist_m) = qt.remaining_distance_m {
                    out.insert("quantum_distance".into(), json!((dist_m / 100.0).round() / 10.0));
                }
            }
            if let Some(ref pwr) = st.power {
                out.insert("power_plants".into(), json!(pwr.powerplants));
                out.insert("power_engines".into(), json!(pwr.engines));
                out.insert("power_shields".into(), json!(pwr.shield_generators));
                out.insert("power_shield_emitters".into(), json!(pwr.shield_emitters));
                out.insert("power_weapons".into(), json!(pwr.weapons));
                out.insert("power_coolers".into(), json!(pwr.coolers));
                out.insert("power_life_support".into(), json!(pwr.life_support));
                out.insert("power_gravity".into(), json!(pwr.gravity_generators));
                out.insert("power_sensors".into(), json!(pwr.sensors));
            }
            if let Some(ref ann) = st.annunciators {
                out.insert("warn_hit".into(), annunciator_de(ann.hit));
                out.insert("warn_prox".into(), annunciator_de(ann.prox));
                out.insert("warn_missile".into(), annunciator_de(ann.misl));
                out.insert("warn_power".into(), annunciator_de(ann.pwr));
                out.insert("warn_weapons".into(), annunciator_de(ann.wpn));
                out.insert("warn_thrusters".into(), annunciator_de(ann.thr));
                out.insert("warn_shields".into(), annunciator_de(ann.shld));
                out.insert("warn_cooling".into(), annunciator_de(ann.cool));
                out.insert("warn_quantum".into(), annunciator_de(ann.qdrv));
                out.insert("warn_radar".into(), annunciator_de(ann.radr));
            }
            if let Some(ref fl) = st.flight {
                if let Some(ref inst) = fl.instruments {
                    out.insert("speed".into(), json!(round1(inst.speed)));
                    out.insert("hydrogen".into(), json!(pct_from_ratio(inst.hydrogen_fuel)));
                    if let Some(qf) = inst.quantum_fuel {
                        out.insert("quantum_fuel".into(), json!(pct_from_ratio(qf)));
                    }
                    if let Some(ref gm) = inst.g_meter {
                        out.insert("g_force".into(), json!(round2(gm.current)));
                        out.insert("g_force_max".into(), json!(round2(gm.max)));
                    }
                    if let Some(ref b) = inst.boost {
                        out.insert("boost".into(), json!(b.engaged));
                        out.insert("boost_output".into(), json!(pct_from_ratio(b.output)));
                        out.insert("boost_reserves".into(), json!(pct_from_ratio(b.reserves)));
                        out.insert("boost_critical".into(), json!(b.critical));
                    }
                    if let Some(alt) = inst.altitude {
                        out.insert("altitude".into(), json!(round1(alt)));
                    }
                    out.insert("radar_altitude".into(), json!(round1(inst.radar_altitude)));
                    out.insert("vertical_speed".into(), json!(round1(inst.vertical_speed_indicator)));
                    out.insert("air_density".into(), json!(round2(inst.atmospheric_density)));
                    out.insert("heading".into(), json!(round1(inst.heading)));
                }
                if let Some(ref fst) = fl.state {
                    out.insert("landed".into(), json!(fst.is_landed));
                    out.insert("gear".into(), deployment_de(fst.gear));
                    out.insert("vtol".into(), deployment_de(fst.vtol));
                    out.insert("transformation".into(), deployment_de(fst.transformation));
                }
                if let Some(ref set) = fl.settings {
                    let avail = |a: &Option<Availability>| -> Value {
                        a.as_ref().map(|x| json!(x.active)).unwrap_or(Value::Null)
                    };
                    let enabled = |a: &Option<Availability>| -> Value {
                        a.as_ref().map(|x| json!(x.enabled)).unwrap_or(Value::Null)
                    };
                    out.insert("coupled_available".into(), enabled(&set.ifcs_coupled));
                    out.insert("cruise_available".into(), enabled(&set.ifcs_cruise_mode));
                    out.insert("speed_limiter_available".into(), enabled(&set.ifcs_speed_limiter));
                    out.insert("g_safe_available".into(), enabled(&set.ifcs_g_safe));
                    out.insert("gravity_compensation_available".into(), enabled(&set.ifcs_gravity_compensation));
                    out.insert("proximity_assist_available".into(), enabled(&set.ifcs_proximity_assist));
                    out.insert("landing_assist_available".into(), enabled(&set.ifcs_proximity_assist_landing));
                    out.insert("stability_available".into(), enabled(&set.ifcs_stability));
                    out.insert("ifcs_core_available".into(), enabled(&set.ifcs_core));
                    out.insert("wind_compensation_available".into(), enabled(&set.ifcs_wind_compensation));
                    out.insert("ifcs_esp_available".into(), enabled(&set.ifcs_esp));
                    out.insert("command_behaviour_available".into(), enabled(&set.ifcs_command_behaviour));
                    out.insert("coupled".into(), avail(&set.ifcs_coupled));
                    out.insert("cruise".into(), avail(&set.ifcs_cruise_mode));
                    out.insert("speed_limiter".into(), avail(&set.ifcs_speed_limiter));
                    out.insert("g_safe".into(), avail(&set.ifcs_g_safe));
                    out.insert("gravity_compensation".into(), avail(&set.ifcs_gravity_compensation));
                    out.insert("proximity_assist".into(), avail(&set.ifcs_proximity_assist));
                    out.insert("landing_assist".into(), avail(&set.ifcs_proximity_assist_landing));
                    out.insert("stability".into(), avail(&set.ifcs_stability));
                    out.insert("ifcs_core".into(), avail(&set.ifcs_core));
                    out.insert("wind_compensation".into(), avail(&set.ifcs_wind_compensation));
                    out.insert("ifcs_esp".into(), avail(&set.ifcs_esp));
                    out.insert("command_behaviour".into(), avail(&set.ifcs_command_behaviour));
                    out.insert("hud_scm".into(), json!(set.advanced_hud_enabled_scm));
                    out.insert("hud_nav".into(), json!(set.advanced_hud_enabled_nav));
                    out.insert("hud_labels".into(), json!(set.advanced_hud_labels));
                    out.insert("course_prediction".into(), json!(set.course_prediction));
                    out.insert("spacebrake_boost".into(), json!(set.ifcs_spacebreak_enables_boost));
                    out.insert("g_safe_off_on_boost".into(), json!(set.ifcs_g_safe_disabled_by_boost));
                    out.insert("night_vision".into(), json!(set.flight_light_amplification));
                }
            }
        }
    }

    // WeaponsFrame
    if let Some(ref wpn) = resp.weapons {
        let preset_label = if !wpn.preset_name.is_empty() {
            wpn.preset_name.clone()
        } else {
            format!("Gruppe {}", wpn.preset_index + 1)
        };
        out.insert("weapon_preset".into(), json!(preset_label));
        out.insert("weapon_count".into(), json!(wpn.weapons.len()));
        let ready = wpn
            .weapons
            .iter()
            .filter(|w| w.contained_in_preset && w.ready_to_fire)
            .count();
        out.insert("weapons_ready".into(), json!(ready));
        out.insert("weapon_preset_number".into(), json!(wpn.preset_index + 1));
        out.insert("weapons_powered".into(), json!(wpn.weapons.iter().filter(|w| w.is_powered).count()));
        out.insert(
            "weapons_in_preset".into(),
            json!(wpn.weapons.iter().filter(|w| w.contained_in_preset).count()),
        );
        let names: Vec<&str> = wpn.weapons.iter().map(|w| w.name.as_str()).collect();
        out.insert("weapon_list".into(), json!(names.join(", ")));

        for cm in &wpn.countermeasures {
            match countermeasures::CountermeasureType::try_from(cm.r#type).ok() {
                Some(countermeasures::CountermeasureType::Decoy) => {
                    out.insert("decoys".into(), json!(cm.amount));
                }
                Some(countermeasures::CountermeasureType::Noise) => {
                    out.insert("noise".into(), json!(cm.amount));
                }
                _ => {}
            }
        }

        if let Some(ref ws) = wpn.settings {
            out.insert("gimbals_locked".into(), json!(ws.gimbals_locked));
            out.insert("staggered_fire".into(), json!(ws.staggered_fire));
            out.insert("precision_lines".into(), json!(ws.precision_lines));
            out.insert("lag_pips".into(), json!(ws.use_lag_pips));
            out.insert("single_pip".into(), json!(ws.use_single_pips));
            out.insert("fading_pips".into(), json!(ws.use_fading_pips));
            out.insert("weapon_ui_large".into(), json!(ws.magnified_ui));
            out.insert("fallback_convergence".into(), json!(ws.fallback_convergence_distance));
        }
    }

    // TurretFrame
    if let Some(ref tur) = resp.turret {
        out.insert("turret_night_vision".into(), json!(tur.light_amplification));
    }

    out
}

/// Sensoren, die aus den Missionsdetails stammen.
const CONTRACT_DETAIL_KEYS: [&str; 6] = [
    "contract",
    "contract_id",
    "contract_giver",
    "contract_objective",
    "contract_progress",
    "contract_ends_at",
];

/// Das Spiel schickt die Missionsdetails nur einmal pro Änderung. Dieser Speicher
/// ergänzt sie in allen folgenden Paketen und leert sie, wenn keine Mission mehr
/// verfolgt wird.
#[derive(Default)]
pub struct ContractCache {
    details: HashMap<String, Value>,
}

impl ContractCache {
    pub fn apply(&mut self, resp: &TelemetryStreamResponse, values: &mut HashMap<String, Value>) {
        let Some(state) = resp.actor.as_ref().and_then(|a| a.state.as_ref()) else {
            return;
        };
        match &state.tracked_contract {
            None => {
                self.details.clear();
                for key in CONTRACT_DETAIL_KEYS {
                    values.insert(key.into(), Value::Null);
                }
                values.insert("contract_revision".into(), Value::Null);
            }
            Some(tc) if tc.details.is_some() => {
                self.details = CONTRACT_DETAIL_KEYS
                    .iter()
                    .map(|&k| (k.to_string(), values.get(k).cloned().unwrap_or(Value::Null)))
                    .collect();
                values.extend(self.details.clone());
            }
            Some(_) => values.extend(self.details.clone()),
        }
    }
}

pub fn extract_events(resp: &TelemetryStreamResponse) -> Vec<&'static str> {
    let Some(ref evf) = resp.events else {
        return Vec::new();
    };
    evf.events
        .iter()
        .filter_map(|e| match game_event::GameEventType::try_from(e.r#type).ok() {
            Some(game_event::GameEventType::ActorSpawn) => Some("spawn"),
            Some(game_event::GameEventType::ActorDead) => Some("death"),
            Some(game_event::GameEventType::ActorEnterSeat) => Some("enter_seat"),
            Some(game_event::GameEventType::ActorLeaveSeat) => Some("leave_seat"),
            Some(game_event::GameEventType::ActorRespawn) => Some("respawn"),
            Some(game_event::GameEventType::ActorDowned) => Some("downed"),
            _ => None,
        })
        .collect()
}
