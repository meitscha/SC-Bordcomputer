"""Erzeugt public/lizenzen.txt aus den lokal vorhandenen Rust- und npm-Paketen.

Nach jeder Änderung an den Abhängigkeiten im Projektordner ausführen:
    python scripts/lizenzen.py
"""
import json
import pathlib
import subprocess
import sys

ROOT = pathlib.Path(__file__).resolve().parent.parent
PATTERNS = ("LICENSE*", "LICENCE*", "COPYING*", "NOTICE*", "COPYRIGHT*", "UNLICENSE*")


def license_files(folder):
    found = {p for pattern in PATTERNS for p in folder.glob(pattern) if p.is_file()}
    for sub in ("LICENSES", "licenses"):
        found.update(p for p in (folder / sub).glob("*") if p.is_file())
    return sorted(found)


def rust_packages():
    raw = subprocess.check_output(
        ["cargo", "metadata", "--offline", "--format-version", "1",
         "--filter-platform", "x86_64-pc-windows-msvc",
         "--manifest-path", str(ROOT / "src-tauri" / "Cargo.toml")])
    data = json.loads(raw)
    used = {node["id"] for node in data["resolve"]["nodes"]}
    for p in data["packages"]:
        if p["id"] in used and p["name"] != "sc-bordcomputer":
            yield (f"{p['name']} {p['version']}", p["license"] or "siehe Lizenzdatei",
                   p.get("repository") or f"https://crates.io/crates/{p['name']}",
                   p.get("authors") or [], pathlib.Path(p["manifest_path"]).parent)


def npm_packages():
    todo = list(json.loads((ROOT / "package.json").read_text("utf-8")).get("dependencies", {}))
    seen = set()
    while todo:
        name = todo.pop()
        if name in seen:
            continue
        seen.add(name)
        folder = ROOT / "node_modules" / name
        p = json.loads((folder / "package.json").read_text("utf-8"))
        todo.extend(p.get("dependencies", {}))
        yield (f"{name} {p['version']} (npm)", p.get("license", "siehe Lizenzdatei"),
               f"https://www.npmjs.com/package/{name}", [], folder)


packages = sorted([*rust_packages(), *npm_packages()], key=lambda p: p[0].lower())
texts = {}  # Lizenztext -> Pakete, die ihn mitbringen
without = []
for name, licence, url, authors, folder in packages:
    files = license_files(folder)
    for file in files:
        text = file.read_text("utf-8", errors="replace").replace("\r\n", "\n").strip()
        texts.setdefault(text, []).append(f"{name} ({file.name})")
    if not files:
        by = f", Autoren: {', '.join(authors)}" if authors else ""
        without.append(f"{name}: {licence}{by}, {url}")

# Für Pakete ohne eigene Datei die üblichen Volltexte je einmal beilegen.
def standard(marker, exclude=None):
    for text in texts:
        if marker in text and (exclude is None or exclude not in text):
            return text
    sys.exit(f"Kein Volltext für {marker} gefunden")


out = [
    "LIZENZEN DER IN SC BORDCOMPUTER ENTHALTENEN BAUSTEINE",
    "",
    "Phonon 40m German (Gradium): CC BY-NC 4.0, unverändert, nur nicht kommerziell.",
    "https://huggingface.co/gradium/phonon-40m-de",
    "Phonon voices (Gradium): laut Anbieterseite Apache 2.0, unverändert.",
    "https://huggingface.co/gradium/phonon-voices",
    "Lizenztext CC BY-NC 4.0: https://creativecommons.org/licenses/by-nc/4.0/legalcode",
    "",
    "Bausteine unter MPL 2.0 sind unverändert; ihr Quellcode liegt unter der jeweils",
    "genannten Adresse.",
    "",
    "=" * 72,
    "ÜBERSICHT",
    "=" * 72,
    *[f"{name}: {licence}, {url}" for name, licence, url, _, _ in packages],
    "",
    "=" * 72,
    "PAKETE OHNE EIGENE LIZENZDATEI (es gelten die Standardtexte unten)",
    "=" * 72,
    *without,
    "",
    "=" * 72,
    "STANDARDTEXT APACHE 2.0",
    "=" * 72,
    standard("TERMS AND CONDITIONS FOR USE, REPRODUCTION"),
    "",
    "=" * 72,
    "STANDARDTEXT MIT",
    "=" * 72,
    standard("Permission is hereby granted, free of charge", "Apache License"),
    "",
]
for text, names in sorted(texts.items(), key=lambda item: item[1][0].lower()):
    out += ["=" * 72, *names, "=" * 72, text, ""]

target = ROOT / "public" / "lizenzen.txt"
target.parent.mkdir(exist_ok=True)
target.write_text("\n".join(out), "utf-8", newline="\n")
print(f"{len(packages)} Pakete, {len(without)} ohne Lizenzdatei, {target.stat().st_size // 1024} KB")
for licence_name in ("MPL", "GPL"):
    print(licence_name, [p[0] for p in packages if licence_name in p[1]])
print("ohne Datei:", "; ".join(w.split(",")[0] for w in without)[:1500])
