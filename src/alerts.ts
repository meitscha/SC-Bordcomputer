import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";

// Tab „Warnungen“: Regeln, die Windows vorliest.

interface AlertRule {
  id: string;
  name?: string;
  enabled: boolean;
  sensor_key: string;
  condition: string;
  value: string;
  check_key?: string;
  parts: Part[];
}

interface Part {
  kind: "text" | "sensor" | "minutes" | "limit";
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

function formatValue(key: string, raw: unknown, unit = unitOf(key)): string {
  if (raw === undefined || raw === null || raw === "") return "—";
  if (typeof raw === "boolean") return raw ? "an" : "aus";
  return `${String(raw).replace(".", ",")} ${unit}`.trim();
}

function updateValueCells() {
  document.querySelectorAll<HTMLElement>("[data-alert-sensor]").forEach((el) => {
    const key = el.dataset.alertSensor!;
    el.textContent = formatValue(key, liveValues[key], "spoken" in el.dataset ? spokenUnit(key) : unitOf(key));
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
// `limit` liefert das Grenzwert-Feld, das bei Sensorwarnungen mit in der Ansage-Zeile steht.
function partsEditor(rule: AlertRule, limit: () => HTMLElement | null) {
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
    const value = limit();
    const blocks = rule.parts.map((part) => {
      const block = document.createElement("div");
      block.className = `part part-${part.kind === "text" ? "text" : "sensor"}`;
      if (part.kind === "limit") {
        // Grenze und Ansage in einem: Die Zahl löst aus und wird gesprochen.
        block.className = "part part-limit";
        block.title = "Ab diesem Wert wird angesagt. Die Zahl wird mitgesprochen.";
        if (value) block.append(value, spokenUnit(part.value));
        return block;
      }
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
        const minutes = document.createElement("label");
        minutes.className = "part-minutes";
        const check = document.createElement("input");
        check.type = "checkbox";
        check.checked = part.kind === "minutes";
        check.addEventListener("change", () => {
          part.kind = check.checked ? "minutes" : "sensor";
          save();
        });
        minutes.append(check, "in Minuten");
        const show = () => {
          // Den Haken gibt es nur bei Werten in Sekunden.
          const seconds = unitOf(part.value) === "s";
          minutes.classList.toggle("hidden", !seconds);
          if (!seconds) part.kind = "sensor";
          current.dataset.alertSensor = part.value;
          current.dataset.spoken = "";
          current.textContent = formatValue(part.value, liveValues[part.value], spokenUnit(part.value));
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
        block.append(picker, current, minutes);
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
    const addSensor = button("+ Sensor", "Sensor-Baustein anhängen", () =>
      add({ kind: "sensor", value: isEvent(rule.sensor_key) ? (rule.check_key ?? "") : rule.sensor_key })()
    );
    addText.className = addSensor.className = "btn btn-secondary btn-sm";
    box.replaceChildren(...blocks, addText, addSensor);
  };

  return { box, render };
}

// Bei Werten, die normal bei 100 % stehen, wird die Grenze gesprochen. Alle anderen
// (FPS, Ping, Temperatur …) sagen den aktuellen Wert, die Grenze steht dann oben.
const speaksLimit = (key: string) => FULL_BY_DEFAULT.includes(key);

// Sensorwarnungen bringen Textfeld und bei Zahlenwerten Grenze oder Sensor gleich mit.
function defaultParts(rule: AlertRule, before: string) {
  const key = isEvent(rule.sensor_key) ? "" : rule.sensor_key;
  rule.parts = rule.parts.filter((p) => p.kind !== "limit" && (p.kind === "text" || p.value !== before));
  if (!key) return;
  // Leere Sensor-Kästchen fallen weg.
  rule.parts = rule.parts.filter((p) => p.kind === "text" || p.value);
  if (!rule.parts.some((p) => p.kind === "text")) rule.parts.unshift({ kind: "text", value: "" });
  // Werte mit fester Auswahl (z. B. Ruhig/Alarm) behalten die Auswahl in der Bedingung.
  if (!sensors.find((s) => s.key === key)?.options?.length) {
    rule.parts.push({ kind: speaksLimit(key) ? "limit" : "sensor", value: key });
  }
}

const QUANTUM_END = "event:quantum_end";
const openRules = new Set<string>();

const sensorName = (key: string) => sensors.find((s) => s.key === key)?.name_de ?? key;

// Ältere Warnungen auf das Grenzfeld in der Ansage umstellen: Gesprochen wird die
// eingestellte Grenze, nicht der aktuelle Wert.
function addMissingLimits(): boolean {
  let changed = false;
  for (const rule of settings.rules) {
    const sensor = sensors.find((s) => s.key === rule.sensor_key);
    if (!sensor || isEvent(sensor.key) || sensor.options?.length) continue;
    if (rule.condition !== "below" && rule.condition !== "above") continue;
    if (!speaksLimit(sensor.key)) {
      // Schon mit Grenze in der Ansage gebaut: Dort steht jetzt der aktuelle Wert.
      const at = rule.parts.findIndex((p) => p.kind === "limit");
      if (at < 0) continue;
      const has = rule.parts.some((p) => p.kind === "sensor" && p.value === sensor.key);
      rule.parts.splice(at, 1, ...(has ? [] : [{ kind: "sensor", value: sensor.key } as Part]));
      changed = true;
      continue;
    }
    if (rule.parts.some((p) => p.kind === "limit")) continue;
    const limit: Part = { kind: "limit", value: sensor.key };
    const own = rule.parts.findIndex((p) => p.kind === "sensor" && p.value === sensor.key);
    // Die Grenze, die schon im Satz steht: "… unter 20 Prozent, …" (die Einheit bleibt Text)
    const written = /^-?\d+([.,]\d+)?$/.test(rule.value.trim())
      ? new RegExp(`(?<![\\d.,])${rule.value.trim().replace(".", "\\.")}(?![\\d]|[.,]\\d)`)
      : null;
    const at = rule.parts.findIndex((p) => p.kind === "text" && written?.test(p.value));
    if (own >= 0) {
      rule.parts[own] = limit;
    } else if (at >= 0) {
      const [before, after] = rule.parts[at].value.split(written!).filter((_, i, all) => i === 0 || i === all.length - 1);
      const pieces: Part[] = [{ kind: "text", value: before.trim() }, limit];
      if (after.trim()) pieces.push({ kind: "text", value: after.trim() });
      rule.parts.splice(at, 1, ...pieces);
    } else if (rule.parts.length === 1 && rule.parts[0].kind === "text" && rule.parts[0].value.trim() && !/\d/.test(rule.parts[0].value)) {
      rule.parts.push(limit);
    } else {
      continue;
    }
    changed = true;
  }
  return changed;
}

// Kurzfassung für die zugeklappte Zeile.
function summary(rule: AlertRule): { title: string; text: string } {
  const condition = CONDITIONS.find(([v]) => v === rule.condition)?.[1];
  let title = rule.sensor_key ? sensorName(rule.sensor_key) : "Neue Warnung";
  // "ist nicht Ruhig" heißt einfach: die Warnung ist an.
  if (rule.condition === "differs" && rule.value.toLowerCase() === "ruhig") {
    // nur der Name
  } else if (condition && isEvent(rule.sensor_key)) {
    if (rule.check_key) title += ` · ${sensorName(rule.check_key)} ${condition} ${rule.value}`;
  } else if (condition) {
    title += ` ${condition} ${rule.value}`;
  }
  const text = rule.parts
    .map((p) => {
      if (p.kind === "text") return p.value;
      if (p.kind === "limit") return rule.value && `${rule.value} ${spokenUnit(p.value)}`.trim();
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

  const conditionLine = document.createElement("div");
  let limit: HTMLElement | null = null;
  const parts = partsEditor(rule, () => limit);
  // Ereignisse vergleichen mit einem frei gewählten Sensor, Sensorwarnungen mit sich selbst.
  const showCondition = () => {
    const event = isEvent(rule.sensor_key);
    const quantumEnd = rule.sensor_key === QUANTUM_END;

    const condition = document.createElement("select");
    condition.className = "select-input";
    const first = event ? [["", "immer (ohne Bedingung)"]] : rule.condition ? [] : [["", "Bedingung …"]];
    fillSelect(condition, quantumEnd ? CONDITIONS : [...first, ...CONDITIONS], rule.condition);

    // Verglichen wird bei Ereignissen mit dem gewählten Sensor.
    const source = () => (event ? (rule.check_key ?? "") : rule.sensor_key);
    const value = document.createElement("span");
    value.className = "alert-value-box";
    const showValue = () => {
      const key = source();
      const info = sensors.find((s) => s.key === key);
      const known = info?.options ?? [];
      let field: HTMLInputElement | HTMLSelectElement;
      if (known.length) {
        field = document.createElement("select");
        field.className = "select-input";
        // Ältere Schreibweisen wie "ruhig" auf den bekannten Eintrag legen.
        const match = known.find((v) => v.toLowerCase() === rule.value.trim().toLowerCase());
        fillSelect(field, [["", "Wert …"], ...known.map((v) => [v, v])], match ?? rule.value);
      } else {
        field = document.createElement("input");
        field.type = "text";
        field.className = "alert-value";
        field.value = rule.value;
        field.placeholder = info?.unit ? `Wert in ${info.unit}` : "Wert";
      }
      field.addEventListener("input", () => {
        rule.value = field.value;
        scheduleSave();
      });
      const now = document.createElement("small");
      now.className = "alert-now";
      if (key) {
        now.dataset.alertSensor = key;
        now.textContent = formatValue(key, liveValues[key]);
      }
      value.replaceChildren(field, now);
    };

    const check = sensorPicker(
      rule.check_key ?? "",
      (key) => {
        rule.check_key = key;
        rule.value = "";
        showValue();
        refresh();
        scheduleSave();
      },
      sensors.filter((s) => !isEvent(s.key))
    );
    check.classList.add("alert-check");

    const showExtras = () => check.classList.toggle("hidden", !rule.condition);
    value.classList.toggle("hidden", event && !rule.condition);
    if (event) showExtras();

    condition.addEventListener("input", () => {
      rule.condition = condition.value;
      value.classList.toggle("hidden", event && !rule.condition);
      if (event) showExtras();
      scheduleSave();
    });
    showValue();

    const inline = !event && rule.parts.some((p) => p.kind === "limit");
    const fields = event ? [check, condition, value] : inline ? [condition] : [condition, value];
    limit = inline ? value : null;
    // Ohne Bedingung steht beim Ereignis nur die Auswahl "immer" da.
    conditionLine.replaceChildren(field(quantumEnd ? "Auslösen, wenn" : event ? "Nur wenn" : "Wenn der Wert", ...fields));
    parts.render();
  };

  const trigger = sensorPicker(rule.sensor_key, (key) => {
    const before = rule.sensor_key;
    // Ein Wert des alten Sensors passt nicht zum neuen.
    if (before && before !== key) rule.value = "";
    rule.sensor_key = key;
    if (key === QUANTUM_END) {
      Object.assign(rule, { check_key: "quantum_eta", condition: "below", value: "5" });
    } else if (before === QUANTUM_END || isEvent(before) !== isEvent(key)) {
      Object.assign(rule, { check_key: "", condition: "", value: "" });
    }
    defaultParts(rule, before);
    showCondition();
    showStandard();
    refresh();
    scheduleSave();
  });
  const standard = document.createElement("small");
  standard.className = "alert-now";
  const showStandard = () => {
    const key = isEvent(rule.sensor_key) ? "" : rule.sensor_key;
    delete standard.dataset.alertSensor;
    if (FULL_BY_DEFAULT.includes(key)) {
      standard.textContent = "Standard: 100 %";
    } else if (key) {
      standard.dataset.alertSensor = key;
      standard.textContent = formatValue(key, liveValues[key]);
    } else {
      standard.textContent = "";
    }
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
  head.append(enabled, toggle, nameInput, pencil, test);
  body.append(field("Auslöser", trigger, standard), conditionLine, field("Ansage", parts.box), remove);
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
    19: "Pause", 32: "Leertaste", 33: "Bild auf", 34: "Bild ab", 35: "Ende", 36: "Pos1",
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

function initHotkey() {
  const field = $<HTMLInputElement>("hotkey-text");
  const set = $<HTMLButtonElement>("btn-hotkey-set");
  const clear = $<HTMLButtonElement>("btn-hotkey-clear");
  const note = $("hotkey-feedback");
  const show = () => {
    field.value = (settings.hotkey ?? []).map(keyName).join(" + ") || "keins festgelegt";
  };
  show();

  set.addEventListener("click", async () => {
    const previous = settings.hotkey ?? [];
    const held = new Set<number>();
    // Während der Eingabe ist das alte Kürzel abgeschaltet.
    settings.hotkey = [];
    await save();
    set.disabled = clear.disabled = true;
    field.value = "Tasten drücken …";
    note.textContent = "Kombination drücken und loslassen. Esc bricht ab.";

    const finish = (keys: number[], message: string) => {
      window.removeEventListener("keydown", down, true);
      window.removeEventListener("keyup", up, true);
      window.removeEventListener("blur", cancel);
      settings.hotkey = keys;
      set.disabled = clear.disabled = false;
      note.textContent = message;
      show();
      save();
    };
    const cancel = () => finish(previous, "Abgebrochen.");
    const down = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      if (e.key === "Escape") return cancel();
      // Die Windows-Taste bleibt Windows vorbehalten.
      if (e.keyCode !== 91 && e.keyCode !== 92) held.add(e.keyCode);
    };
    const up = (e: KeyboardEvent) => {
      e.preventDefault();
      e.stopPropagation();
      const keys = sortKeys([...held]);
      if (keys.length === 0) return;
      if (keys.every((k) => MODIFIERS.includes(k))) {
        return finish(previous, "Bitte zusätzlich eine normale Taste drücken.");
      }
      if (keys.length > 3) return finish(previous, "Bitte höchstens 3 Tasten.");
      finish(keys, "Tastenkürzel gespeichert.");
    };
    window.addEventListener("keydown", down, true);
    window.addEventListener("keyup", up, true);
    window.addEventListener("blur", cancel);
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
  $("btn-alert-add").addEventListener("click", () => {
    const id = crypto.randomUUID();
    openRules.add(id);
    settings.rules.unshift({
      id,
      enabled: true,
      sensor_key: "",
      condition: "",
      value: "",
      // Das Grenzfeld steht gleich in der Ansage, auch bevor ein Auslöser gewählt ist.
      parts: [{ kind: "text", value: "" }, { kind: "limit", value: "" }],
    });
    renderRules();
    $("list-alerts").scrollTop = 0;
    save();
  });

  if (addMissingLimits()) save();
  renderRules();

  await listen<Record<string, unknown>>("bridge://telemetry", (ev) => {
    liveValues = ev.payload;
    updateValueCells();
  });
}
