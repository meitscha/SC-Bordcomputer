import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Tab „Warnungen“: Regeln, die Windows vorliest.

interface Condition {
  // Anderer Sensor als beim Auslöser, leer = derselbe Wert.
  sensor_key?: string;
  condition: string;
  value: string;
}

interface AlertRule {
  id: string;
  name?: string;
  enabled: boolean;
  sensor_key: string;
  condition: string;
  value: string;
  also?: Condition[];
  // Sekunden Wartezeit vor der Ansage, 0 = sofort.
  delay?: number;
  // Sekunden, bis dieselbe Warnung wieder sprechen darf; ohne Angabe gilt der Standard.
  pause?: number | null;
  check_key?: string;
  parts: Part[];
  hotkey?: number[];
}

interface Part {
  kind: "text" | "sensor" | "minutes" | "whole";
  value: string;
}

interface AlertSettings {
  enabled: boolean;
  hotkey: number[];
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
  options?: string[];
}

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

const CONDITIONS = [
  ["below", "sinkt auf / unter"],
  ["above", "steigt auf / über"],
  ["equals", "ist gleich"],
  ["differs", "ist nicht"],
];
// "ist gleich" und "ist nicht" lassen sich mit > oder < verbinden.
const ARROWS: Record<string, Record<string, string>> = {
  equals: { ">": "greater", "<": "less" },
  differs: { ">": "not_greater", "<": "not_less" },
};

// "not_greater" → ["differs", ">"], Bedingungen ohne Pfeil bleiben, wie sie sind.
function splitCondition(condition: string): [string, string] {
  for (const [word, arrows] of Object.entries(ARROWS)) {
    const arrow = Object.keys(arrows).find((a) => arrows[a] === condition);
    if (arrow) return [word, arrow];
  }
  return [condition, ""];
}

const ARROW_WORDS: Record<string, string> = { ">": "größer als", "<": "kleiner als" };

function conditionWords(condition: string): string {
  const [word, arrow] = splitCondition(condition);
  if (!arrow) return CONDITIONS.find(([v]) => v === word)?.[1] ?? "";
  return `${word === "differs" ? "ist nicht" : "ist"} ${ARROW_WORDS[arrow]}`;
}

// Auswahl der Bedingung und daneben der Knopf für größer/kleiner.
function conditionFields(options: string[][], target: { condition: string }, fixed: () => boolean, onChange: () => void) {
  const word = document.createElement("select");
  word.className = "select-input";
  // Jeder Klick schaltet weiter: – (zählt nicht), > und <.
  const arrow = document.createElement("button");
  arrow.type = "button";
  arrow.className = "btn btn-secondary alert-arrow";
  let [chosen, sign] = splitCondition(target.condition);
  fillSelect(word, options, chosen);
  const show = () => {
    // Feste Auswahlwerte (z. B. Ruhig/Alarm) sind nie größer oder kleiner,
    // "sinkt" und "steigt" haben ihre Richtung schon.
    arrow.classList.toggle("hidden", fixed() || !word.value);
    arrow.disabled = !ARROWS[word.value];
    if (fixed() || arrow.disabled) sign = "";
    target.condition = ARROWS[word.value]?.[sign] ?? word.value;
    arrow.textContent = sign || "–";
    const meaning = ARROW_WORDS[sign] ?? "ohne größer/kleiner";
    arrow.title = arrow.disabled ? "Nur bei „ist gleich“ und „ist nicht“" : `${meaning} (Klick wechselt)`;
    arrow.setAttribute("aria-label", meaning);
  };
  show();
  word.addEventListener("input", () => {
    show();
    onChange();
  });
  arrow.addEventListener("click", () => {
    sign = { "": ">", ">": "<" }[sign] ?? "";
    show();
    onChange();
  });
  return { word, arrow, show };
}

// Zahlen ohne Einheit; alle übrigen Sensoren ohne Einheit liefern Text oder feste Zustände.
const PLAIN_NUMBERS = [
  "server_hitches", "radiation", "crime_stat", "contract_revision", "weapon_count", "weapons_ready",
  "weapon_preset_number", "weapons_powered", "weapons_in_preset", "decoys", "noise",
];
const isNumber = (info: SensorInfo) => !!info.unit || PLAIN_NUMBERS.includes(info.key);

// Texte und feste Zustände können nicht sinken oder steigen, dort gibt es nur gleich und nicht gleich.
function conditionsFor(info: SensorInfo | undefined, current: string): string[][] {
  const word = splitCondition(current)[0];
  return CONDITIONS.filter(([v]) => !info || isNumber(info) || v === "equals" || v === "differs" || v === word);
}

// Übliche Bedingung je Sensor, als Vorschlag bei der Auswahl.
const USUAL_VALUES: Record<string, string> = {
  game_state: "Im Spiel",
  locomotion: "EVA",
  crew_role: "Pilot",
  operator_mode: "Kampf",
  ship_type: "Raumschiff",
  master_mode: "SCM",
  quantum_state: "Bereit",
  shard_region: "Europa",
  gear: "Ausgefahren",
  vtol: "Ausgefahren",
  transformation: "Ausgefahren",
};
// Hier ist "aus" die Meldung wert, bei allen anderen Schaltern "an".
const USUALLY_OFF = /^(power_|breathable$|doors_locked$)/;
// Zahlen, bei denen eher ein hoher Wert zählt; die übrigen mit Einheit werden knapp.
const USUALLY_ABOVE =
  /^(intoxication|quantum_spool|quantum_calibration|boost_output|speed|g_force|ping|packet_loss|traffic_|frame_time|main_thread|render_thread|gpu_time|server_frame|vram_used|heart_rate|body_temperature|outside_temperature|gravity|pressure|crime_stat|radiation|server_hitches)/;

// Die Grenze bei Zahlen und freien Texten trägt man selbst ein.
function usualCondition(info?: SensorInfo): { condition: string; value: string } {
  if (!info) return { condition: "", value: "" };
  const options = info.options ?? [];
  if (options.includes("Ruhig")) return { condition: "differs", value: "Ruhig" };
  if (options.includes("aus"))
    return { condition: "equals", value: USUALLY_OFF.test(info.key) ? "aus" : "an" };
  if (options.length) return { condition: "equals", value: USUAL_VALUES[info.key] ?? "" };
  if (USUALLY_ABOVE.test(info.key)) return { condition: "above", value: "" };
  const counted = info.unit || /^(decoys|noise|weapons_ready|weapons_powered)$/.test(info.key);
  return { condition: counted ? "below" : "equals", value: "" };
}

// Spielereignisse stehen in derselben Auswahl wie die Sensoren.
const EVENTS: SensorInfo[] = [
  ["spawn", "Gespawnt"],
  ["death", "Gestorben"],
  ["respawn", "Wiederbelebt"],
  ["downed", "Zu Boden gegangen"],
  ["enter_seat", "Sitz betreten"],
  ["leave_seat", "Sitz verlassen"],
  ["quantum_start", "Quantumreise gestartet"],
  ["quantum_end", "Quantumreise fast beendet"],
  ["ingame", "Im Spiel angekommen (Begrüßung)"],
].map(([key, name_de]) => ({ key: `event:${key}`, category_de: "Ereignis", name_de, unit: null }));

const isEvent = (key: string) => key.startsWith("event:");

// Werte, die im Spiel normalerweise bei 100 % stehen.
const FULL_BY_DEFAULT = [
  "health", "oxygen", "hunger", "thirst", "hull", "shields", "shield_front", "shield_back",
  "shield_left", "shield_right", "hydrogen", "quantum_fuel", "boost_reserves",
];
const sensorLabel = (s: SensorInfo) => `${s.category_de}: ${s.name_de}${s.unit ? ` (${s.unit})` : ""}`;

let settings: AlertSettings;
let sensors: SensorInfo[] = [];
let saveTimer: number | null = null;
let liveValues: Record<string, unknown> = {};

const unitOf = (key: string) => sensors.find((s) => s.key === key)?.unit ?? "";
// In der Ansage steht nur, was auch gesprochen wird: von den Einheiten allein Zeiten.
const spokenUnit = (key: string) => (unitOf(key) === "s" ? "s" : "");

// Zahlen, die das Spiel mit Nachkommastellen liefert.
const ALWAYS_WHOLE = ["credits", "vram_used", "vram_budget", "traffic_in", "traffic_out", "intoxication"];
function hasDecimals(key: string): boolean {
  const unit = unitOf(key);
  return key === "radiation" || (!!unit && unit !== "s" && !ALWAYS_WHOLE.includes(key));
}
// Bei Prozenten stört das Komma in der Ansage, nur beim Paketverlust zählt es.
const usualKind = (key: string): Part["kind"] => (unitOf(key) === "%" && hasDecimals(key) && key !== "packet_loss" ? "whole" : "sensor");
// Wie spoken_whole in alerts.rs.
const wholeNumber = (n: number) => (n > 0 && n < 0.5 ? "unter 1" : String(Math.sign(n) * Math.round(Math.abs(n)) || 0));

function formatValue(key: string, raw: unknown, unit = unitOf(key)): string {
  if (raw === undefined || raw === null || raw === "") return "—";
  if (typeof raw === "boolean") return raw ? "an" : "aus";
  return `${String(raw).replace(".", ",")} ${unit}`.trim();
}

function updateValueCells(...only: HTMLElement[]) {
  const cells = only.length ? only : [...document.querySelectorAll<HTMLElement>("[data-alert-sensor]")];
  cells.forEach((el) => {
    const key = el.dataset.alertSensor!;
    const raw = liveValues[key];
    const shown = "whole" in el.dataset && typeof raw === "number" ? wholeNumber(raw) : raw;
    el.textContent = formatValue(key, shown, "spoken" in el.dataset ? spokenUnit(key) : unitOf(key));
  });
}

// Meldungen erscheinen in beiden Tabs, die etwas vorlesen können.
function feedback(text: string, isError = false) {
  for (const id of ["alerts-feedback", "voice-feedback"]) {
    $(id).textContent = text;
    $(id).classList.toggle("is-warn", isError);
  }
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

// Feld für den Vergleichswert: Auswahl bei festen Werten, sonst freie Eingabe.
function valueField(info: SensorInfo | undefined, target: { value: string }): HTMLInputElement | HTMLSelectElement {
  const known = info?.options ?? [];
  let field: HTMLInputElement | HTMLSelectElement;
  if (known.length) {
    field = document.createElement("select");
    field.className = "select-input";
    // Ältere Schreibweisen wie "ruhig" auf den bekannten Eintrag legen.
    const match = known.find((v) => v.toLowerCase() === target.value.trim().toLowerCase());
    fillSelect(field, [["", "Wert …"], ...known.map((v) => [v, v])], match ?? target.value);
  } else {
    field = document.createElement("input");
    field.type = "text";
    field.className = "alert-value";
    field.value = target.value;
    field.placeholder = info?.unit ? `Wert in ${info.unit}` : "Wert";
  }
  field.addEventListener("input", () => {
    target.value = field.value;
    scheduleSave();
  });
  return field;
}

// Aktueller Wert, wird laufend nachgezogen.
function nowLabel(key: string): HTMLElement {
  const now = document.createElement("small");
  now.className = "alert-now";
  if (key) {
    now.dataset.alertSensor = key;
    now.textContent = formatValue(key, liveValues[key]);
  }
  return now;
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
    input.value = s ? sensorLabel(s) : selected ? `${selected} (nicht gefunden)` : "";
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
function partsEditor(rule: AlertRule) {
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
      block.className = `part part-${part.kind === "text" ? "text" : "sensor"}`;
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
        // Zeiten gibt es auch in Minuten, Zahlen mit Komma auch als Ganzzahl.
        const option = document.createElement("label");
        option.className = "part-option";
        const optionText = document.createElement("span");
        const check = document.createElement("input");
        check.type = "checkbox";
        check.addEventListener("change", () => {
          part.kind = check.checked ? (unitOf(part.value) === "s" ? "minutes" : "whole") : "sensor";
          show();
          save();
        });
        option.append(check, optionText);
        const show = () => {
          const possible = unitOf(part.value) === "s" ? "minutes" : hasDecimals(part.value) ? "whole" : "";
          option.classList.toggle("hidden", !possible);
          optionText.textContent = possible === "minutes" ? "in Minuten" : "als Ganzzahl";
          if (part.kind !== possible) part.kind = "sensor";
          check.checked = part.kind === possible;
          if (part.kind === "whole") current.dataset.whole = "";
          else delete current.dataset.whole;
          current.dataset.alertSensor = part.value;
          current.dataset.spoken = "";
          updateValueCells(current);
        };
        show();
        const picker = sensorPicker(
          part.value,
          (key) => {
            if (part.value !== key) part.kind = usualKind(key);
            part.value = key;
            show();
            scheduleSave();
          },
          readings
        );
        block.append(picker, current, option);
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
    // Vorgewählt ist der Sensor des Auslösers, änderbar bleibt er.
    const addSensor = button("+ Sensor", "Sensor-Baustein anhängen", () => {
      const key = isEvent(rule.sensor_key) ? (rule.check_key ?? "") : rule.sensor_key;
      add({ kind: usualKind(key), value: key })();
    });
    addText.className = addSensor.className = "btn btn-secondary btn-sm";
    box.replaceChildren(...blocks, addText, addSensor);
  };

  return { box, render };
}

// Sensorwarnungen bringen Textfeld und bei Zahlenwerten den Sensor gleich mit.
function defaultParts(rule: AlertRule, before: string) {
  const key = isEvent(rule.sensor_key) ? "" : rule.sensor_key;
  rule.parts = rule.parts.filter((p) => p.kind === "text" || p.value !== before);
  if (!key) return;
  // Leere Sensor-Kästchen fallen weg.
  rule.parts = rule.parts.filter((p) => p.kind === "text" || p.value);
  if (!rule.parts.some((p) => p.kind === "text")) rule.parts.unshift({ kind: "text", value: "" });
  // Werte mit fester Auswahl (z. B. Ruhig/Alarm) behalten die Auswahl in der Bedingung.
  if (!sensors.find((s) => s.key === key)?.options?.length && !rule.parts.some((p) => p.value === key)) {
    rule.parts.push({ kind: usualKind(key), value: key });
  }
}

const QUANTUM_END = "event:quantum_end";

// Wie in alerts.rs: Sensorwarnungen 30 s, Ereignisse ohne Sperrzeit.
const defaultPause = (key: string) => (isEvent(key) ? 0 : 30);

const openRules = new Set<string>();

const sensorName = (key: string) => sensors.find((s) => s.key === key)?.name_de ?? key;

// Kurzfassung für die zugeklappte Zeile.
function summary(rule: AlertRule): { title: string; text: string } {
  const condition = conditionWords(rule.condition);
  let title = rule.sensor_key ? sensorName(rule.sensor_key) : "Neue Warnung";
  // "ist nicht Ruhig" heißt einfach: die Warnung ist an.
  if (rule.condition === "differs" && rule.value.toLowerCase() === "ruhig") {
    // nur der Name
  } else if (condition && isEvent(rule.sensor_key)) {
    if (rule.check_key) title += ` · ${sensorName(rule.check_key)} ${condition} ${rule.value}`;
  } else if (condition) {
    title += ` ${condition} ${rule.value}`;
  }
  for (const more of rule.condition ? (rule.also ?? []) : []) {
    const word = conditionWords(more.condition);
    const other = more.sensor_key ? `${sensorName(more.sensor_key)} ` : "";
    if (word && more.value) title += ` und ${other}${word} ${more.value}`;
  }
  if (rule.delay) title += ` · nach ${rule.delay} s`;
  const text = rule.parts
    .map((p) => {
      if (p.kind === "text") return p.value;
      return p.value && `[${sensorName(p.value)}]`;
    })
    .filter(Boolean)
    .join(" ");
  return { title: rule.name || title, text: text || "Noch kein Text." };
}

// Zeile am Griff nach oben oder unten ziehen, innerhalb ihrer Rubrik.
function dragHandle(row: HTMLElement): HTMLElement {
  const handle = document.createElement("span");
  handle.className = "alert-handle";
  handle.title = "Ziehen, um die Reihenfolge zu ändern";
  handle.textContent = "≡";
  handle.addEventListener("pointerdown", (start) => {
    if (start.button !== 0) return;
    start.preventDefault();
    const box = row.parentElement!;
    row.classList.add("is-dragged");
    const move = (e: PointerEvent) => {
      const next = [...box.children].find((other) => {
        const r = other.getBoundingClientRect();
        return other !== row && e.clientY < r.top + r.height / 2;
      });
      if (next !== row.nextElementSibling) box.insertBefore(row, next ?? null);
    };
    const stop = () => {
      window.removeEventListener("pointermove", move);
      window.removeEventListener("pointerup", stop);
      window.removeEventListener("pointercancel", stop);
      row.classList.remove("is-dragged");
      applyOrder([...box.children].map((el) => (el as HTMLElement).dataset.rule!));
    };
    window.addEventListener("pointermove", move);
    window.addEventListener("pointerup", stop);
    window.addEventListener("pointercancel", stop);
  });
  return handle;
}

// Die gezogenen Regeln tauschen nur untereinander ihre Plätze.
function applyOrder(ids: string[]) {
  const ordered = ids.map((id) => settings.rules.find((r) => r.id === id)!);
  let i = 0;
  const rules = settings.rules.map((r) => (ids.includes(r.id) ? ordered[i++] : r));
  if (rules.every((r, at) => r === settings.rules[at])) return;
  settings.rules = rules;
  save();
}

function ruleRow(rule: AlertRule): HTMLElement {
  const row = document.createElement("div");
  row.className = "alert-row";
  row.dataset.rule = rule.id;
  const head = document.createElement("div");
  head.className = "alert-head";
  const body = document.createElement("div");
  body.className = "alert-body";

  const enabled = document.createElement("input");
  enabled.type = "checkbox";
  enabled.checked = rule.enabled;
  enabled.title = "Warnung ein/aus";

  const toggle = document.createElement("button");
  toggle.type = "button";
  toggle.className = "alert-toggle";
  const title = document.createElement("strong");
  const text = document.createElement("span");
  const arrow = document.createElement("i");
  toggle.append(title, text, arrow);
  const refresh = () => {
    const s = summary(rule);
    title.textContent = s.title;
    text.textContent = s.text;
    row.classList.toggle("is-off", !rule.enabled);
  };
  const showOpen = () => {
    const open = openRules.has(rule.id);
    body.classList.toggle("hidden", !open);
    arrow.textContent = open ? "▲" : "▼";
    toggle.setAttribute("aria-expanded", String(open));
  };
  toggle.addEventListener("click", () => {
    if (!openRules.delete(rule.id)) openRules.add(rule.id);
    showOpen();
  });

  const test = document.createElement("button");
  test.type = "button";
  test.className = "btn btn-secondary btn-sm alert-play";
  test.textContent = "▶ Anhören";
  test.title = "So klingt diese Warnung";
  test.addEventListener("click", () => preview(rule));

  const remove = document.createElement("button");
  remove.type = "button";
  remove.className = "btn btn-secondary btn-sm alert-remove";
  remove.textContent = "Warnung löschen";
  remove.addEventListener("click", () => {
    settings.rules = settings.rules.filter((r) => r !== rule);
    renderRules();
    save();
  });

  const field = (label: string, ...content: HTMLElement[]) => {
    const line = document.createElement("div");
    line.className = "alert-line";
    const caption = document.createElement("span");
    caption.textContent = label;
    line.append(caption, ...content);
    return line;
  };

  const pencil = document.createElement("button");
  pencil.type = "button";
  pencil.className = "alert-pencil";
  pencil.textContent = "✎";
  pencil.title = "Überschrift bearbeiten";
  const nameInput = document.createElement("input");
  nameInput.type = "text";
  nameInput.className = "alert-name hidden";
  nameInput.maxLength = 80;
  const editName = (editing: boolean) => {
    nameInput.classList.toggle("hidden", !editing);
    toggle.classList.toggle("hidden", editing);
    pencil.classList.toggle("hidden", editing);
  };
  let before = "";
  pencil.addEventListener("click", () => {
    before = summary(rule).title;
    nameInput.value = before;
    editName(true);
    nameInput.focus();
    nameInput.select();
  });
  // Enter und Klick daneben übernehmen, Esc bricht ab.
  const storeName = (keep: boolean) => {
    if (nameInput.classList.contains("hidden")) return;
    const name = nameInput.value.trim();
    editName(false);
    if (!keep || name === before) return;
    rule.name = name;
    refresh();
    save();
  };
  nameInput.addEventListener("blur", () => storeName(true));
  nameInput.addEventListener("keydown", (e) => {
    if (e.key === "Enter") storeName(true);
    if (e.key === "Escape") storeName(false);
  });

  // Erste Bedingung, steht mit im Auslöser; die "und"-Zeilen kommen darunter.
  const conditionLine = document.createElement("div");
  const andLine = document.createElement("div");
  // Bedingungen zum alten Wert passen nicht zum neuen, die mit eigenem Sensor bleiben.
  const keepOwnSensors = () => (rule.also = (rule.also ?? []).filter((m) => m.sensor_key));
  const parts = partsEditor(rule);
  // Ereignisse vergleichen mit einem frei gewählten Sensor, Sensorwarnungen mit sich selbst.
  const showCondition = () => {
    const event = isEvent(rule.sensor_key);
    const quantumEnd = rule.sensor_key === QUANTUM_END;

    const first = event ? [["", "immer (ohne Bedingung)"]] : rule.condition ? [] : [["", "Bedingung …"]];
    // Verglichen wird bei Ereignissen mit dem gewählten Sensor.
    const source = () => (event ? (rule.check_key ?? "") : rule.sensor_key);
    const sourceInfo = () => sensors.find((s) => s.key === source());
    const condition = conditionFields(
      [...(quantumEnd ? [] : first), ...conditionsFor(sourceInfo(), rule.condition)],
      rule,
      () => {
        const info = sourceInfo();
        return !!info && !isNumber(info);
      },
      () => {
        value.classList.toggle("hidden", event && !rule.condition);
        if (event) showExtras();
        showAnd();
        refresh();
        scheduleSave();
      }
    );
    const value = document.createElement("span");
    value.className = "alert-value-box";
    const showValue = () => {
      const key = source();
      const info = sensors.find((s) => s.key === key);
      value.replaceChildren(valueField(info, rule), nowLabel(key));
    };

    const check = sensorPicker(
      rule.check_key ?? "",
      (key) => {
        rule.check_key = key;
        rule.value = "";
        keepOwnSensors();
        const info = sourceInfo();
        // "sinkt" passt nicht mehr, wenn der neue Sensor keine Zahl liefert.
        if (info && !isNumber(info) && !["equals", "differs"].includes(rule.condition)) rule.condition = "equals";
        showCondition();
        refresh();
        scheduleSave();
      },
      sensors.filter((s) => !isEvent(s.key))
    );
    check.classList.add("alert-check");

    // Weitere "und"-Zeilen, jede mit eigenem Sensor; vorgewählt ist der des Auslösers.
    const and = document.createElement("div");
    and.className = "alert-and";
    const andRow = (more: Condition) => {
      const key = more.sensor_key || source();
      const info = sensors.find((s) => s.key === key);
      const line = document.createElement("div");
      line.className = "alert-and-row";
      const caption = document.createElement("small");
      caption.textContent = "und";
      const picker = sensorPicker(
        key,
        (chosen) => {
          if (chosen === key) return;
          more.sensor_key = chosen === source() ? "" : chosen;
          Object.assign(more, usualCondition(sensors.find((s) => s.key === chosen)));
          // Welcher Zustand zählt, hängt von der Warnung ab: lieber selbst wählen lassen.
          if (chosen in USUAL_VALUES) more.value = "";
          showAnd();
          refresh();
          scheduleSave();
        },
        sensors.filter((s) => !isEvent(s.key))
      );
      const { word, arrow } = conditionFields(
        [["", "Bedingung …"], ...conditionsFor(info, more.condition)],
        more,
        () => !!info && !isNumber(info),
        () => {
          refresh();
          scheduleSave();
        }
      );
      line.append(caption, picker, word, arrow, valueField(info, more));
      // Der Wert des Auslösers steht schon oben.
      if (more.sensor_key) line.append(nowLabel(key));
      return line;
    };
    const showAnd = () => {
      const rows: HTMLElement[] = [];
      // Ohne erste Bedingung gibt es nichts zu ergänzen.
      if (rule.condition) {
        for (const more of rule.also ?? []) {
          const line = andRow(more);
          const remove = document.createElement("button");
          remove.type = "button";
          remove.className = "alert-key-clear";
          remove.textContent = "✕";
          remove.title = "Diese Bedingung entfernen";
          remove.addEventListener("click", () => {
            rule.also = rule.also!.filter((m) => m !== more);
            showAnd();
            scheduleSave();
          });
          line.append(remove);
          rows.push(line);
        }
        const add = document.createElement("button");
        add.type = "button";
        add.className = "btn btn-secondary btn-sm";
        add.textContent = "+ und";
        add.title = "Weitere Bedingung, auch zu einem anderen Sensor";
        add.addEventListener("click", () => {
          (rule.also ??= []).push({ condition: "", value: "" });
          showAnd();
          scheduleSave();
        });
        rows.push(add);
      } else if (!rule.sensor_key) {
        // Neue Warnung: den Knopf schon zeigen, aber erst mit Sensor freigeben.
        const line = document.createElement("div");
        line.className = "alert-and-row";
        const add = document.createElement("button");
        add.type = "button";
        add.className = "btn btn-secondary btn-sm";
        add.textContent = "+ und";
        add.disabled = true;
        // Hinweis an der Zeile: auf gesperrten Knöpfen erscheint er nicht überall.
        line.title = "erst Sensor wählen";
        line.append(add);
        rows.push(line);
      }
      and.replaceChildren(...rows);
      andLine.classList.toggle("hidden", rows.length === 0);
    };

    const showExtras = () => check.classList.toggle("hidden", !rule.condition);
    value.classList.toggle("hidden", event && !rule.condition);
    if (event) showExtras();

    showValue();
    showAnd();

    const when = document.createElement("small");
    when.textContent = quantumEnd ? "auslösen, wenn" : "nur wenn";
    const fields = event ? [when, check, condition.word, condition.arrow, value] : [condition.word, condition.arrow, value];
    // Ohne Bedingung steht beim Ereignis nur die Auswahl "immer" da.
    conditionLine.className = event ? "alert-condition is-own-line" : "alert-condition";
    conditionLine.replaceChildren(...fields);
    andLine.replaceChildren(field("Weitere Bedingungen", and));
    parts.render();
  };

  const trigger = sensorPicker(rule.sensor_key, (key) => {
    const before = rule.sensor_key;
    // Ein Wert des alten Sensors passt nicht zum neuen.
    if (before && before !== key) {
      rule.value = "";
      keepOwnSensors();
    }
    rule.sensor_key = key;
    if (key === QUANTUM_END) {
      Object.assign(rule, { check_key: "quantum_eta", condition: "below", value: "3" });
    } else if (before === QUANTUM_END || isEvent(before) !== isEvent(key)) {
      Object.assign(rule, { check_key: "", condition: "", value: "" });
    }
    if (before !== key && !isEvent(key)) {
      Object.assign(rule, usualCondition(sensors.find((s) => s.key === key)));
    }
    defaultParts(rule, before);
    showCondition();
    showStandard();
    showTimes();
    refresh();
    scheduleSave();
  });
  const standard = document.createElement("small");
  standard.className = "alert-now";
  const showStandard = () => {
    standard.textContent = FULL_BY_DEFAULT.includes(rule.sensor_key) ? "Standard: 100 %" : "";
  };
  showStandard();
  showCondition();

  enabled.addEventListener("input", () => {
    rule.enabled = enabled.checked;
    scheduleSave();
  });
  // Nach jeder Eingabe im Bereich die Kurzfassung nachziehen.
  for (const type of ["input", "click"]) {
    row.addEventListener(type, () => queueMicrotask(refresh));
  }

  if (rule.sensor_key) head.append(dragHandle(row));
  head.append(enabled, toggle, nameInput, pencil, ...ruleHotkey(rule), test);
  const delay = document.createElement("input");
  delay.type = "number";
  delay.className = "alert-value alert-delay";
  delay.min = "0";
  delay.max = "600";
  delay.value = String(rule.delay ?? 0);
  delay.addEventListener("input", () => {
    rule.delay = Math.min(600, Math.max(0, Math.round(Number(delay.value) || 0)));
    refresh();
    scheduleSave();
  });
  const delayHint = document.createElement("small");

  const pause = document.createElement("input");
  pause.type = "number";
  pause.className = "alert-value alert-delay";
  pause.min = "0";
  pause.max = "3600";
  pause.addEventListener("input", () => {
    // Leer gilt wieder der Standard.
    rule.pause = pause.value.trim() ? Math.min(3600, Math.max(0, Math.round(Number(pause.value) || 0))) : null;
    scheduleSave();
  });
  pause.addEventListener("change", () => showTimes());
  const pauseHint = document.createElement("small");
  const showTimes = () => {
    const usual = defaultPause(rule.sensor_key);
    delayHint.textContent = isEvent(rule.sensor_key)
      ? "Sekunden warten, dann ansagen."
      : "Sekunden muss der Wert durchgehend passen.";
    pause.value = String(rule.pause ?? usual);
    pauseHint.textContent = `Sekunden bis zur nächsten Ansage (Standard\u00a0${usual}).`;
  };
  showTimes();
  const time = (label: string, input: HTMLElement, hint: HTMLElement) => {
    const box = document.createElement("label");
    box.className = "alert-time";
    const caption = document.createElement("span");
    caption.textContent = label;
    box.append(caption, input, hint);
    return box;
  };
  const times = document.createElement("div");
  times.className = "alert-line alert-times";
  times.append(time("Verzögerung", delay, delayHint), time("Sperrzeit", pause, pauseHint));

  body.append(
    field("Auslöser", trigger, conditionLine, standard),
    andLine,
    times,
    field("Ansage", parts.box),
    remove
  );
  row.append(head, body);
  refresh();
  showOpen();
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
  const group = (label: string, rules: AlertRule[]) => {
    if (rules.length === 0) return [];
    const heading = document.createElement("button");
    heading.type = "button";
    heading.className = "alert-group";
    const box = document.createElement("div");
    box.className = "alert-group-rows";
    box.append(...rules.map(ruleRow));
    const memory = `alerts-closed-${label}`;
    const show = (closed: boolean) => {
      box.classList.toggle("hidden", closed);
      heading.textContent = `${closed ? "▶" : "▼"} ${label} (${rules.length})`;
      heading.setAttribute("aria-expanded", String(!closed));
    };
    show(localStorage.getItem(memory) === "1");
    heading.addEventListener("click", () => {
      const closed = !box.classList.contains("hidden");
      localStorage.setItem(memory, closed ? "1" : "0");
      show(closed);
    });
    return [heading, box];
  };
  list.replaceChildren(
    // Neue, noch leere Warnungen stehen ganz oben.
    ...settings.rules.filter((r) => !r.sensor_key).map(ruleRow),
    ...group("Ereignisse", settings.rules.filter((r) => r.sensor_key))
  );
}

const MODIFIERS = [17, 16, 18];

function keyName(code: number): string {
  const names: Record<number, string> = {
    8: "Rücktaste", 9: "Tab", 12: "Num 5", 13: "Enter", 16: "Umschalt", 17: "Strg", 18: "Alt",
    19: "Pause", 20: "Feststelltaste", 44: "Druck", 93: "Menü", 144: "Num-Taste", 186: "Ü", 187: "+",
    188: "Komma", 189: "Minus", 190: "Punkt", 191: "#", 192: "Ö", 219: "ß", 220: "^", 221: "´",
    222: "Ä", 226: "<", 32: "Leertaste", 33: "Bild auf", 34: "Bild ab", 35: "Ende", 36: "Pos1",
    37: "Pfeil links", 38: "Pfeil hoch", 39: "Pfeil rechts", 40: "Pfeil runter", 45: "Einfg",
    46: "Entf", 106: "Num *", 107: "Num +", 109: "Num -", 110: "Num ,", 111: "Num /", 145: "Rollen",
  };
  if (names[code]) return names[code];
  if ((code >= 48 && code <= 57) || (code >= 65 && code <= 90)) return String.fromCharCode(code);
  if (code >= 96 && code <= 105) return `Num ${code - 96}`;
  if (code >= 112 && code <= 135) return `F${code - 111}`;
  return `Sondertaste ${code}`;
}

// Strg, Umschalt und Alt stehen vorne.
const sortKeys = (keys: number[]) => {
  const rank = (k: number) => (MODIFIERS.includes(k) ? MODIFIERS.indexOf(k) : MODIFIERS.length);
  return [...keys].sort((a, b) => rank(a) - rank(b));
};

const hotkeyText = (keys: number[] | undefined) => (keys ?? []).map(keyName).join(" + ");

let capturing = false;

// Wofür die Kombination schon vergeben ist; leer = frei.
function hotkeyOwner(keys: number[]): string {
  const same = (other?: number[]) => hotkeyText(other) === hotkeyText(keys);
  if (same(settings.hotkey)) return "Sprachansage ein/aus";
  const rule = settings.rules.find((r) => same(r.hotkey));
  return rule ? `Warnung „${summary(rule).title}“` : "";
}

// Nimmt die nächste Tastenkombination auf. `keys` ist null, wenn nichts übernommen wird.
// `progress` zeigt schon beim Drücken, was angekommen ist.
function captureKeys(progress: (text: string) => void, done: (keys: number[] | null, message: string) => void) {
  capturing = true;
  const held = new Set<number>();
  const finish = (keys: number[] | null, message: string) => {
    capturing = false;
    window.removeEventListener("keydown", down, true);
    window.removeEventListener("keyup", up, true);
    window.removeEventListener("mousedown", leave, true);
    window.removeEventListener("blur", leave);
    done(keys, message);
  };
  const accept = () => {
    const keys = sortKeys([...held]);
    if (keys.every((k) => MODIFIERS.includes(k))) {
      return finish(null, "Bitte zusätzlich eine normale Taste drücken.");
    }
    if (keys.length > 3) return finish(null, "Bitte höchstens 3 Tasten.");
    const owner = hotkeyOwner(keys);
    if (owner) return finish(null, `${hotkeyText(keys)} ist schon belegt: ${owner}.`);
    finish(keys, "Tastenkürzel gespeichert.");
  };
  // Wegklicken übernimmt das Gedrückte, auch wenn das Loslassen nie ankam.
  const leave = () => (held.size ? accept() : finish(null, "Abgebrochen."));
  const down = (e: KeyboardEvent) => {
    e.preventDefault();
    e.stopPropagation();
    if (e.key === "Escape") return finish(null, "Abgebrochen.");
    // Die Windows-Taste bleibt Windows vorbehalten.
    if (e.keyCode === 91 || e.keyCode === 92) return;
    held.add(e.keyCode);
    progress(`${hotkeyText(sortKeys([...held]))} …`);
  };
  const up = (e: KeyboardEvent) => {
    e.preventDefault();
    e.stopPropagation();
    // Die Druck-Taste meldet sich nur beim Loslassen.
    if (e.keyCode === 44) held.add(44);
    if (held.size) accept();
  };
  window.addEventListener("keydown", down, true);
  window.addEventListener("keyup", up, true);
  window.addEventListener("mousedown", leave, true);
  window.addEventListener("blur", leave);
}

// Knopf in der Kopfzeile einer Warnung, daneben ✕ zum Entfernen.
function ruleHotkey(rule: AlertRule): HTMLButtonElement[] {
  const set = document.createElement("button");
  set.type = "button";
  set.className = "btn btn-secondary btn-sm alert-key";
  set.title = "Taste, die diese Warnung ansagt, solange ihr Haken an ist. Esc bricht ab.";
  const clear = document.createElement("button");
  clear.type = "button";
  clear.className = "alert-key-clear";
  clear.textContent = "✕";
  clear.title = "Taste entfernen";
  const show = () => {
    const keys = hotkeyText(rule.hotkey);
    set.textContent = keys ? `⌨ ${keys}` : "⌨ Taste";
    clear.classList.toggle("is-empty", !keys);
    // Passt eine lange Kombination nicht ganz hinein, steht sie im Hinweis.
    set.title = `${keys ? `${keys}: ` : ""}Taste, die diese Warnung ansagt, solange ihr Haken an ist. Esc bricht ab.`;
  };
  show();

  set.addEventListener("click", async () => {
    if (capturing) return;
    const previous = rule.hotkey ?? [];
    // Während der Eingabe ist das alte Kürzel abgeschaltet.
    rule.hotkey = [];
    set.textContent = "Taste drücken …";
    captureKeys((text) => (set.textContent = text), (keys, message) => {
      rule.hotkey = keys ?? previous;
      show();
      save().then(() => feedback(message, !keys));
    });
    await save();
  });
  clear.addEventListener("click", () => {
    rule.hotkey = [];
    show();
    save();
  });
  return [set, clear];
}

// Erst der zweite Klick setzt zurück, damit ein Fehlklick keine Warnung löscht.
function initReset() {
  const button = $<HTMLButtonElement>("btn-alert-reset");
  const label = button.textContent;
  let timer: number | null = null;
  const disarm = () => {
    if (timer !== null) window.clearTimeout(timer);
    timer = null;
    button.textContent = label;
    button.classList.remove("is-armed");
    button.title = "Alle Warnungen durch die Standardwarnungen ersetzen";
  };
  disarm();
  button.addEventListener("click", async () => {
    if (timer === null) {
      button.textContent = "Wirklich? Eigene Warnungen werden gelöscht";
      button.classList.add("is-armed");
      timer = window.setTimeout(disarm, 5000);
      return;
    }
    disarm();
    // Ein noch ausstehendes Speichern darf den alten Stand nicht zurückschreiben.
    if (saveTimer !== null) window.clearTimeout(saveTimer);
    saveTimer = null;
    try {
      settings = await invoke<AlertSettings>("reset_alert_rules");
      openRules.clear();
      renderRules();
      feedback("Standardwarnungen wiederhergestellt.");
    } catch (e) {
      feedback(String(e), true);
    }
  });
}

function initHotkey() {
  const field = $<HTMLInputElement>("hotkey-text");
  const clear = $<HTMLButtonElement>("btn-hotkey-clear");
  const note = $("hotkey-feedback");
  const show = () => {
    field.value = (settings.hotkey ?? []).map(keyName).join(" + ") || "keins festgelegt";
  };
  show();

  // Ein Klick ins Feld startet die Aufnahme.
  field.addEventListener("click", async () => {
    if (capturing) return;
    const previous = settings.hotkey ?? [];
    // Während der Eingabe ist das alte Kürzel abgeschaltet.
    settings.hotkey = [];
    clear.disabled = true;
    field.value = "Tasten drücken …";
    note.textContent = "Kombination drücken und loslassen. Esc bricht ab.";

    captureKeys((text) => (field.value = text), (keys, message) => {
      settings.hotkey = keys ?? previous;
      clear.disabled = false;
      note.textContent = message;
      show();
      save();
    });
    await save();
  });

  clear.addEventListener("click", () => {
    settings.hotkey = [];
    note.textContent = "Tastenkürzel entfernt.";
    show();
    save();
  });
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

  const showVoiceList = (voices: AlertState["voices"]) =>
    fillSelect(voice, [["", "Windows-Standardstimme"], ...voices.map((v) => [v.id, v.name])], settings.voice);
  showVoiceList(initial.voices);
  fillSelect(device, [["", "Standard-Lautsprecher"], ...outputs.map((o) => [o, o])], settings.output_device);
  volume.value = String(settings.volume);
  rate.value = String(settings.rate);

  const main = $<HTMLInputElement>("alerts-enabled");
  const showEnabled = () => {
    main.checked = settings.enabled;
    renderPill();
  };
  showEnabled();
  main.addEventListener("change", async () => {
    try {
      await invoke("set_alerts_enabled", { enabled: main.checked });
    } catch (e) {
      feedback(String(e), true);
    }
  });
  // Kommt auch nach Tastenkürzel und Menü neben der Uhr.
  await listen<boolean>("alerts://enabled", (ev) => {
    settings.enabled = ev.payload;
    showEnabled();
  });
  initHotkey();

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
  initReset();
  $("btn-alert-add").addEventListener("click", () => {
    const id = crypto.randomUUID();
    openRules.add(id);
    settings.rules.unshift({
      id,
      enabled: true,
      sensor_key: "",
      condition: "",
      value: "",
      parts: [{ kind: "text", value: "" }],
    });
    renderRules();
    $("list-alerts").scrollTop = 0;
    save();
  });

  renderRules();

  await listen<Record<string, unknown>>("bridge://telemetry", (ev) => {
    liveValues = ev.payload;
    updateValueCells();
  });
}
