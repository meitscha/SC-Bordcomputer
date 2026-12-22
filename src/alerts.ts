import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Tab „Warnungen“: Regeln, die Windows vorliest.

interface AlertRule {
  id: string;
  enabled: boolean;
  sensor_key: string;
  condition: string;
  value: string;
  parts: Part[];
}

interface Part {
  kind: "text" | "sensor";
  value: string;
}

interface AlertSettings {
  enabled: boolean;
  voice: string;
  output_device: string;
  volume: number;
  rate: number;
  rules: AlertRule[];
}

interface AlertState {
  settings: AlertSettings;
  voices: { id: string; name: string }[];
}

interface SensorInfo {
  key: string;
  category_de: string;
  name_de: string;
  unit: string | null;
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const CONDITIONS = [
  ["below", "sinkt auf / unter"],
  ["above", "steigt auf / über"],
  ["equals", "ist gleich"],
  ["differs", "ist nicht"],
];

// Spielereignisse stehen in derselben Auswahl wie die Sensoren.
const EVENTS: SensorInfo[] = [
  ["spawn", "Gespawnt"],
  ["death", "Gestorben"],
  ["respawn", "Wiederbelebt"],
  ["downed", "Zu Boden gegangen"],
  ["enter_seat", "Sitz betreten"],
  ["leave_seat", "Sitz verlassen"],
  ["quantum_start", "Quantumreise gestartet"],
  ["quantum_end", "Quantumreise fast beendet (5 Sekunden)"],
  ["ingame", "Im Spiel angekommen (Begrüßung)"],
].map(([key, name_de]) => ({ key: `event:${key}`, category_de: "Ereignis", name_de, unit: null }));

const isEvent = (key: string) => key.startsWith("event:");
const sensorLabel = (s: SensorInfo) => `${s.category_de}: ${s.name_de}${s.unit ? ` (${s.unit})` : ""}`;

let settings: AlertSettings;
let sensors: SensorInfo[] = [];
let saveTimer: number | null = null;
let liveValues: Record<string, unknown> = {};

const unitOf = (key: string) => sensors.find((s) => s.key === key)?.unit ?? "";

function formatValue(key: string, raw: unknown): string {
  if (raw === undefined || raw === null || raw === "") return "—";
  if (typeof raw === "boolean") return raw ? "an" : "aus";
  return `${String(raw).replace(".", ",")} ${unitOf(key)}`.trim();
}

function updateValueCells() {
  document.querySelectorAll<HTMLElement>("[data-alert-sensor]").forEach((el) => {
    const key = el.dataset.alertSensor!;
    el.textContent = formatValue(key, liveValues[key]);
  });
}

function feedback(text: string, isError = false) {
  const el = $("alerts-feedback");
  el.textContent = text;
  el.classList.toggle("is-warn", isError);
}

async function save() {
  if (saveTimer !== null) window.clearTimeout(saveTimer);
  saveTimer = null;
  try {
    await invoke("save_alerts", { settings });
    feedback("Gespeichert.");
  } catch (e) {
    feedback(String(e), true);
  }
}

function scheduleSave() {
  if (saveTimer !== null) window.clearTimeout(saveTimer);
  saveTimer = window.setTimeout(save, 400);
}

async function speak(text: string) {
  if (!text.trim()) return feedback("Bitte zuerst einen Text eingeben.", true);
  try {
    await save();
    await invoke("test_alert", { text });
  } catch (e) {
    feedback(String(e), true);
  }
}

function fillSelect(select: HTMLSelectElement, options: string[][], value: string) {
  select.replaceChildren(...options.map(([v, label]) => new Option(label, v)));
  // Gespeicherte, aber derzeit fehlende Einträge nicht stillschweigend ersetzen.
  if (value && !options.some(([v]) => v === value)) {
    select.add(new Option(`${value} (nicht gefunden)`, value));
  }
  select.value = value;
}

function renderPill() {
  $("pill-alerts").className = `status-pill ${settings.enabled ? "is-ok" : ""}`;
  $("status-alerts-text").textContent = settings.enabled ? "Aktiviert" : "Aus";
}

async function preview(rule: AlertRule) {
  try {
    await save();
    await invoke("preview_alert", { rule });
    feedback("Wird vorgelesen.");
  } catch (e) {
    feedback(String(e), true);
  }
}

// Auswahlfeld mit Suche: tippen filtert, Klick oder Enter wählt.
function sensorPicker(selected: string, onPick: (key: string) => void, options = sensors): HTMLElement {
  const box = document.createElement("div");
  box.className = "picker";
  const input = document.createElement("input");
  input.type = "text";
  input.placeholder = "Suchen …";
  input.spellcheck = false;
  const list = document.createElement("div");
  list.className = "picker-list hidden";
  box.append(input, list);

  const showSelected = () => {
    const s = sensors.find((x) => x.key === selected);
    input.value = s ? sensorLabel(s) : `${selected} (nicht gefunden)`;
  };
  const matches = (query: string) => {
    const words = query.toLowerCase().split(/\s+/).filter(Boolean);
    return options.filter((s) => words.every((w) => `${sensorLabel(s)} ${s.key}`.toLowerCase().includes(w)));
  };
  const pick = (key: string) => {
    selected = key;
    onPick(key);
    showSelected();
    list.classList.add("hidden");
    input.blur();
  };
  const render = (query: string) => {
    const found = matches(query);
    list.replaceChildren(
      ...found.map((s) => {
        const item = document.createElement("button");
        item.type = "button";
        item.textContent = sensorLabel(s);
        // mousedown statt click, damit das Feld den Fokus nicht vorher verliert
        item.addEventListener("mousedown", (e) => {
          e.preventDefault();
          pick(s.key);
        });
        return item;
      })
    );
    if (found.length === 0) list.textContent = "Nichts gefunden.";
    list.classList.remove("hidden");
  };

  input.addEventListener("focus", () => {
    input.value = "";
    render("");
  });
  input.addEventListener("input", () => render(input.value));
  input.addEventListener("keydown", (e) => {
    if (e.key === "Escape") input.blur();
    if (e.key === "Enter") {
      const first = matches(input.value)[0];
      if (first) pick(first.key);
    }
  });
  input.addEventListener("blur", () => {
    list.classList.add("hidden");
    showSelected();
  });
  showSelected();
  return box;
}

// Bausteine: Text- und Sensor-Kästchen, die nacheinander gesprochen werden.
function partsEditor(rule: AlertRule): HTMLElement {
  const box = document.createElement("div");
  box.className = "alert-parts";
  const readings = sensors.filter((s) => !isEvent(s.key));

  const button = (label: string, title: string, onClick: () => void) => {
    const b = document.createElement("button");
    b.type = "button";
    b.textContent = label;
    b.title = title;
    b.addEventListener("click", onClick);
    return b;
  };

  const render = () => {
    const blocks = rule.parts.map((part) => {
      const block = document.createElement("div");
      block.className = `part part-${part.kind}`;
      if (part.kind === "text") {
        const input = document.createElement("input");
        input.type = "text";
        input.value = part.value;
        input.placeholder = "Text …";
        const fit = () => (input.size = Math.min(60, Math.max(10, input.value.length + 1)));
        fit();
        input.addEventListener("input", () => {
          part.value = input.value;
          fit();
          scheduleSave();
        });
        block.append(input);
      } else {
        const current = document.createElement("strong");
        const show = () => {
          current.dataset.alertSensor = part.value;
          current.textContent = formatValue(part.value, liveValues[part.value]);
        };
        show();
        const picker = sensorPicker(
          part.value,
          (key) => {
            part.value = key;
            show();
            scheduleSave();
          },
          readings
        );
        block.append(picker, current);
      }
      const remove = button("✕", "Baustein entfernen", () => {
        rule.parts = rule.parts.filter((p) => p !== part);
        render();
        save();
      });
      remove.className = "part-remove";
      block.append(remove);
      return block;
    });

    const add = (part: Part) => () => {
      rule.parts.push(part);
      render();
      save();
    };
    const addText = button("+ Text", "Text-Baustein anhängen", add({ kind: "text", value: "" }));
    const addSensor = button("+ Sensor", "Sensor-Baustein anhängen", add({ kind: "sensor", value: "health" }));
    addText.className = addSensor.className = "btn btn-secondary btn-sm";
    box.replaceChildren(...blocks, addText, addSensor);
  };

  render();
  return box;
}

function ruleRow(rule: AlertRule): HTMLElement {
  const row = document.createElement("div");
  row.className = "alert-row";

  const enabled = document.createElement("input");
  enabled.type = "checkbox";
  enabled.checked = rule.enabled;
  enabled.title = "Regel aktiv";

  const sensor = sensorPicker(rule.sensor_key, (key) => {
    rule.sensor_key = key;
    showConditionFields();
    scheduleSave();
  });

  const condition = document.createElement("select");
  condition.className = "select-input";
  fillSelect(condition, CONDITIONS, rule.condition);

  const value = document.createElement("input");
  value.type = "text";
  value.value = rule.value;
  value.placeholder = "Wert";

  const test = document.createElement("button");
  test.type = "button";
  test.className = "btn btn-secondary btn-sm alert-play";
  test.textContent = "▶ Anhören";
  test.title = "So klingt diese Warnung";
  test.addEventListener("click", () => preview(rule));

  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "btn btn-secondary btn-sm";
  remove.textContent = "Löschen";
  remove.addEventListener("click", () => {
    settings.rules = settings.rules.filter((r) => r !== rule);
    renderRules();
    save();
  });

  const bind = (el: HTMLInputElement | HTMLSelectElement, apply: () => void) =>
    el.addEventListener("input", () => {
      apply();
      scheduleSave();
    });
  // Ereignisse haben weder Bedingung noch Wert.
  const showConditionFields = () => {
    condition.style.visibility = value.style.visibility = isEvent(rule.sensor_key) ? "hidden" : "";
  };
  showConditionFields();

  bind(enabled, () => (rule.enabled = enabled.checked));
  bind(condition, () => (rule.condition = condition.value));
  bind(value, () => (rule.value = value.value));

  row.append(enabled, sensor, condition, value, partsEditor(rule), test, remove);
  return row;
}

function renderRules() {
  const list = $("list-alerts");
  if (settings.rules.length === 0) {
    const empty = document.createElement("p");
    empty.className = "hint";
    empty.textContent = "Noch keine Warnung. Klicke auf „Neue Warnung“.";
    list.replaceChildren(empty);
    return;
  }
  list.replaceChildren(...settings.rules.map(ruleRow));
}

export async function initAlerts(sensorList: SensorInfo[]) {
  sensors = [...EVENTS, ...sensorList];
  let initial: AlertState;
  let outputs: string[];
  try {
    initial = await invoke<AlertState>("get_alerts");
    outputs = await invoke<string[]>("get_output_devices");
  } catch (e) {
    return feedback(String(e), true);
  }
  settings = initial.settings;

  const voice = $<HTMLSelectElement>("alert-voice");
  const device = $<HTMLSelectElement>("alert-output");
  const volume = $<HTMLInputElement>("alert-volume");
  const rate = $<HTMLInputElement>("alert-rate");

  fillSelect(voice, [["", "Windows-Standardstimme"], ...initial.voices.map((v) => [v.id, v.name])], settings.voice);
  fillSelect(device, [["", "Standard-Lautsprecher"], ...outputs.map((o) => [o, o])], settings.output_device);
  volume.value = String(settings.volume);
  rate.value = String(settings.rate);

  const main = $<HTMLInputElement>("alerts-enabled");
  main.checked = settings.enabled;
  renderPill();
  main.addEventListener("change", () => {
    settings.enabled = main.checked;
    renderPill();
    if (main.checked) speak("Lokale Warnungen aktiviert.");
    else save();
  });

  voice.addEventListener("change", () => {
    settings.voice = voice.value;
    save();
  });
  device.addEventListener("change", () => {
    settings.output_device = device.value;
    save();
  });
  volume.addEventListener("input", () => {
    settings.volume = Number(volume.value);
    scheduleSave();
  });
  rate.addEventListener("input", () => {
    settings.rate = Number(rate.value);
    scheduleSave();
  });
  $("btn-alert-voice-test").addEventListener("click", () => speak("Das ist deine Stimme für Warnungen."));
  $("btn-alert-add").addEventListener("click", () => {
    settings.rules.push({
      id: crypto.randomUUID(),
      enabled: true,
      sensor_key: "thirst",
      condition: "below",
      value: "20",
      parts: [
        { kind: "text", value: "Ich habe Durst, meine Hydration ist bei" },
        { kind: "sensor", value: "thirst" },
      ],
    });
    renderRules();
    save();
  });

  renderRules();

  await listen<Record<string, unknown>>("bridge://telemetry", (ev) => {
    liveValues = ev.payload;
    updateValueCells();
  });
}
