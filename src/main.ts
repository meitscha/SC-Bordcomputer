import { getVersion } from "@tauri-apps/api/app";
import { invoke } from "@tauri-apps/api/core";
import { listen } from "@tauri-apps/api/event";
import { initAlerts } from "./alerts";

interface AppConfig {
  game_host: string;
  game_port: number;
  passphrase: string;
  minimize_to_tray: boolean;
  update_check: boolean;
}

interface BridgeStatus {
  game_connected: boolean;
  game_text: string;
}

interface SensorDto {
  key: string;
  category_de: string;
  name_de: string;
  description_de: string;
  proto_path: string;
  unit: string | null;
}

interface LogEntry {
  timestamp: string;
  level: string;
  message: string;
}

interface DetectionResult {
  passphrase: string | null;
  source: string | null;
}

interface InitialState {
  config: AppConfig;
  status: BridgeStatus;
  sensors: SensorDto[];
  live_values: Record<string, unknown>;
  logs: LogEntry[];
}

const state = {
  config: null as AppConfig | null,
  sensors: [] as SensorDto[],
  liveValues: {} as Record<string, unknown>,
  logs: [] as LogEntry[],
};

const $ = <T extends HTMLElement>(id: string) => document.getElementById(id) as T;

// Tooltip handling
const tooltipEl = $("hover-tooltip");
const ttTitle = $("tt-title");
const ttDesc = $("tt-desc");
const ttMeta = $("tt-meta");

function showTooltip(e: MouseEvent, title: string, desc: string, meta: string) {
  ttTitle.textContent = title;
  ttDesc.textContent = desc;
  ttMeta.textContent = meta;
  tooltipEl.classList.remove("hidden");
  positionTooltip(e);
}

function positionTooltip(e: MouseEvent) {
  const pad = 14;
  const rect = tooltipEl.getBoundingClientRect();
  let x = e.clientX + pad;
  let y = e.clientY + pad;
  if (x + rect.width > window.innerWidth - 10) {
    x = Math.max(10, e.clientX - rect.width - pad);
  }
  if (y + rect.height > window.innerHeight - 10) {
    y = Math.max(10, e.clientY - rect.height - pad);
  }
  tooltipEl.style.left = `${x}px`;
  tooltipEl.style.top = `${y}px`;
}

function hideTooltip() {
  tooltipEl.classList.add("hidden");
}

function bindTooltip(el: HTMLElement, title: string, desc: string, meta: string) {
  el.addEventListener("mouseenter", (e) => showTooltip(e, title, desc, meta));
  el.addEventListener("mousemove", (e) => positionTooltip(e));
  el.addEventListener("mouseleave", hideTooltip);
}

// Tabs
document.querySelectorAll<HTMLButtonElement>(".tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    const target = btn.dataset.tab!;
    document.querySelectorAll(".tab-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    $(`tab-${target}`).classList.add("active");
  });
});

$("btn-toggle-passphrase").addEventListener("click", () => {
  const inp = $<HTMLInputElement>("cfg-passphrase");
  inp.type = inp.type === "password" ? "text" : "password";
});

function renderStatus(st: BridgeStatus) {
  const pill = $("pill-game");
  $("status-game-text").textContent = st.game_text;
  pill.title = st.game_text;
  pill.className = `status-pill ${st.game_connected ? "is-ok" : "is-warn"}`;
}

function fillConfigForm(cfg: AppConfig) {
  $<HTMLInputElement>("cfg-game-host").value = cfg.game_host;
  $<HTMLInputElement>("cfg-game-port").value = String(cfg.game_port);
  $<HTMLInputElement>("cfg-passphrase").value = cfg.passphrase;
}

function readConfigForm(): AppConfig {
  return {
    ...state.config!,
    game_host: $<HTMLInputElement>("cfg-game-host").value.trim() || "127.0.0.1",
    game_port: Number($<HTMLInputElement>("cfg-game-port").value) || 2942,
    passphrase: $<HTMLInputElement>("cfg-passphrase").value.trim(),
  };
}

function formatLiveValue(s: SensorDto, raw: unknown): string {
  if (raw === undefined || raw === null) return "—";
  if (typeof raw === "boolean") return raw ? "AN / Ja" : "AUS / Nein";
  return s.unit ? `${raw} ${s.unit}` : String(raw);
}

function showLiveValue(el: HTMLElement, s: SensorDto) {
  const text = formatLiveValue(s, state.liveValues[s.key]);
  el.className = `live-val${text === "—" ? " is-empty" : ""}`;
  el.textContent = text;
}

function populateSensorCategories() {
  const select = $<HTMLSelectElement>("filter-sensors-cat");
  const categories = Array.from(new Set(state.sensors.map((s) => s.category_de)));
  select.replaceChildren(new Option("Alle Kategorien", ""), ...categories.map((c) => new Option(c, c)));
}

function getVisibleSensors(): SensorDto[] {
  const query = $<HTMLInputElement>("search-sensors").value.trim().toLowerCase();
  const category = $<HTMLSelectElement>("filter-sensors-cat").value;
  const sort = $<HTMLSelectElement>("sort-sensors").value;
  const found = state.sensors.filter(
    (s) =>
      (!category || s.category_de === category) &&
      `${s.key} ${s.name_de} ${s.description_de} ${s.proto_path} ${s.category_de}`.toLowerCase().includes(query)
  );
  const byName = (a: SensorDto, b: SensorDto) => a.name_de.localeCompare(b.name_de, "de", { numeric: true });
  if (sort === "name") found.sort(byName);
  if (sort === "category") found.sort((a, b) => a.category_de.localeCompare(b.category_de, "de") || byName(a, b));
  return found;
}

function renderSensorsList() {
  const items = getVisibleSensors();
  const rows = items.map((s) => {
    const row = document.createElement("div");
    row.className = "entity-row";

    const badge = document.createElement("span");
    badge.className = "cat-badge";
    badge.textContent = s.category_de;

    const main = document.createElement("div");
    main.className = "entity-main";
    const title = document.createElement("div");
    title.className = "entity-title";
    title.textContent = s.name_de;
    const sub = document.createElement("div");
    sub.className = "entity-sub";
    sub.textContent = `${s.key}  (${s.proto_path})`;
    main.append(title, sub);

    const live = document.createElement("div");
    live.dataset.sensorKey = s.key;
    showLiveValue(live, s);

    bindTooltip(row, s.name_de, s.description_de, `API: ${s.proto_path}`);
    row.append(badge, main, live);
    return row;
  });
  $("list-sensors").replaceChildren(...rows);
  $("count-sensors").textContent = `${items.length} von ${state.sensors.length} Sensoren`;
}

function updateLiveSensorCells() {
  const byKey = new Map(state.sensors.map((s) => [s.key, s]));
  document.querySelectorAll<HTMLElement>("[data-sensor-key]").forEach((el) => {
    const s = byKey.get(el.dataset.sensorKey!);
    if (s) showLiveValue(el, s);
  });
}

// Tabs
document.querySelectorAll<HTMLButtonElement>(".tab-btn").forEach((btn) => {
  btn.addEventListener("click", () => {
    document.querySelectorAll(".tab-btn").forEach((b) => b.classList.remove("active"));
    document.querySelectorAll(".tab-panel").forEach((p) => p.classList.remove("active"));
    btn.classList.add("active");
    $(`tab-${btn.dataset.tab}`).classList.add("active");
  });
});

// Logs
function renderLogs() {
  const level = $<HTMLSelectElement>("filter-log-level").value;
  const box = $("log-container");
  const frag = document.createDocumentFragment();
  for (const l of state.logs) {
    if (level && l.level !== level) continue;
    const line = document.createElement("div");
    line.className = `log-line is-${l.level}`;
    const ts = document.createElement("span");
    ts.className = "log-ts";
    ts.textContent = l.timestamp;
    const msg = document.createElement("span");
    msg.className = "log-msg";
    msg.textContent = l.message;
    line.append(ts, msg);
    frag.appendChild(line);
  }
  box.innerHTML = "";
  box.appendChild(frag);
  box.scrollTop = box.scrollHeight;
  $("badge-logs").textContent = String(state.logs.length);
}

$("search-sensors").addEventListener("input", renderSensorsList);
$("filter-sensors-cat").addEventListener("change", renderSensorsList);
$("sort-sensors").addEventListener("change", renderSensorsList);
$("filter-log-level").addEventListener("change", renderLogs);

$("btn-detect-passphrase").addEventListener("click", async () => {
  const fb = $("detect-feedback");
  fb.className = "detect-feedback";
  fb.textContent = "Suche Star-Citizen-Konfiguration...";
  const res = await invoke<DetectionResult>("detect_passphrase");
  if (res.passphrase) {
    $<HTMLInputElement>("cfg-passphrase").value = res.passphrase;
    fb.textContent = `Passphrase automatisch erkannt aus: ${res.source ?? "Konfiguration"}`;
    await saveConnection();
  } else {
    fb.className = "detect-feedback is-warn";
    fb.textContent = "Keine Passphrase gefunden. Bitte manuell eintragen.";
  }
});

$("btn-open-log-folder").addEventListener("click", async () => {
  try {
    await invoke("open_log_folder");
  } catch (err) {
    $("footer-status").textContent = `Fehler beim Öffnen des Log-Ordners: ${err}`;
  }
});

$("btn-clear-logs").addEventListener("click", async () => {
  await invoke("clear_logs");
  state.logs = [];
  renderLogs();
});

// Die Verbindung speichert sich selbst, sobald ein Feld geändert ist (Enter oder Wegklicken).
async function saveConnection() {
  const cfg = readConfigForm();
  const old = state.config!;
  if (cfg.game_host === old.game_host && cfg.game_port === old.game_port && cfg.passphrase === old.passphrase) return;
  state.config = cfg;
  try {
    await invoke("save_and_connect", { config: cfg });
    $("footer-status").textContent = "Einstellungen gespeichert.";
  } catch (err) {
    state.config = old;
    $("footer-status").textContent = `Fehler: ${err}`;
  }
}

for (const id of ["cfg-game-host", "cfg-game-port", "cfg-passphrase"]) {
  $(id).addEventListener("change", saveConnection);
}

async function initAutostart() {
  const box = $<HTMLInputElement>("cfg-autostart");
  box.addEventListener("change", async () => {
    try {
      await invoke("set_autostart", { enabled: box.checked });
      $("footer-status").textContent = box.checked ? "Startet ab jetzt mit Windows." : "Autostart ausgeschaltet.";
    } catch (err) {
      box.checked = !box.checked;
      $("footer-status").textContent = String(err);
    }
  });
  box.checked = await invoke<boolean>("get_autostart");
}

const updateDialog = $<HTMLDialogElement>("update-dialog");

// Still: ohne Internet oder neue Version bleibt alles, wie es ist.
async function initUpdateCheck() {
  const box = $<HTMLInputElement>("cfg-update-check");
  box.checked = state.config!.update_check;
  box.addEventListener("change", async () => {
    try {
      await invoke("set_update_check", { enabled: box.checked });
      state.config!.update_check = box.checked;
      $("footer-status").textContent = box.checked ? "Sucht beim Start nach neuen Versionen." : "Suche beim Start ausgeschaltet.";
    } catch (err) {
      box.checked = !box.checked;
      $("footer-status").textContent = String(err);
    }
  });
  if (!box.checked) return;
  const version = await invoke<string | null>("find_update").catch(() => null);
  if (!version) return;
  const hint = $("update-hint");
  hint.textContent = `Version ${version} verfügbar`;
  hint.classList.remove("hidden");
  $("update-title").textContent = `Version ${version} ist verfügbar`;
  // Gehört zum Programmfenster: im Hintergrund unsichtbar, beim Öffnen steht es da.
  updateDialog.showModal();
}

async function init() {
  initAutostart();
  const initial = await invoke<InitialState>("get_initial_state");
  state.config = initial.config;
  state.sensors = initial.sensors;
  state.liveValues = initial.live_values;
  state.logs = initial.logs;

  fillConfigForm(initial.config);
  renderStatus(initial.status);
  populateSensorCategories();
  renderSensorsList();
  renderLogs();
  initAlerts(initial.sensors);
  initUpdateCheck();

  await listen<BridgeStatus>("bridge://status", (ev) => renderStatus(ev.payload));
  await listen<LogEntry>("bridge://log", (ev) => {
    state.logs.push(ev.payload);
    if (state.logs.length > 1000) state.logs.shift();
    renderLogs();
  });
  await listen<Record<string, unknown>>("bridge://telemetry", (ev) => {
    state.liveValues = ev.payload;
    updateLiveSensorCells();
  });

  // Das Spiel kann sich verbinden, bevor die Listener oben stehen: Stand nachholen.
  renderStatus((await invoke<InitialState>("get_initial_state")).status);
}

// Auch bei einem Fehler das Fenster zeigen, sonst bliebe nur das Startbild.
init().finally(() => invoke("app_ready"));

getVersion().then((v) => {
  $("app-version").textContent = $("info-version").textContent = `v${v}`;
});

// Klick auf die Versionsnummer; das Ergebnis meldet die App in einem eigenen Fenster.
async function checkUpdate(agreed: boolean) {
  const button = $<HTMLButtonElement>("app-version");
  const version = button.textContent;
  button.disabled = true;
  button.textContent = "Prüfe …";
  try {
    await invoke("check_update", { agreed });
  } catch (e) {
    $("footer-status").textContent = String(e);
  } finally {
    button.textContent = version;
    button.disabled = false;
  }
}

$("app-version").addEventListener("click", () => checkUpdate(false));
// Nach „Später“ bleibt der Hinweis oben und öffnet die Meldung wieder.
$("update-hint").addEventListener("click", () => updateDialog.showModal());
$("btn-update-later").addEventListener("click", () => updateDialog.close());
$("btn-update-now").addEventListener("click", () => {
  updateDialog.close();
  checkUpdate(true);
});

// Die Lizenztexte sind groß und werden erst beim Aufklappen geladen.
$("license-details").addEventListener(
  "toggle",
  async () => {
    const res = await fetch("/lizenzen.txt");
    $("license-text").textContent = res.ok ? await res.text() : "Lizenzdatei fehlt.";
  },
  { once: true }
);
