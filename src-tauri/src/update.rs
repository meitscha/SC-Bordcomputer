//! "Auf neue Version prüfen": fragt GitHub nach dem neuesten Release. Bei "Ja"
//! wird die neue Programmdatei geladen, geprüft, ersetzt und die App neu gestartet.

use sha2::{Digest, Sha256};
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::Duration;
use tauri::AppHandle;

const API: &str = "https://api.github.com/repos/meitscha/SC-Bordcomputer/releases/latest";
const PAGE: &str = "https://github.com/meitscha/SC-Bordcomputer/releases/latest";
const DOWNLOADS: &str = "https://github.com/meitscha/SC-Bordcomputer/releases/download/";
const ASSET: &str = "sc-bordcomputer.exe";

fn numbers(version: &str) -> Vec<u32> {
    version
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

struct Release {
    version: String,
    url: String,
    size: u64,
    sha256: String,
}

fn client(timeout: u64) -> Result<reqwest::Client, String> {
    reqwest::Client::builder()
        .user_agent("SC-Bordcomputer")
        .timeout(Duration::from_secs(timeout))
        .build()
        .map_err(|e| e.to_string())
}

async fn fetch(url: &str, timeout: u64) -> Result<Vec<u8>, String> {
    client(timeout)?
        .get(url)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| e.to_string())?
        .bytes()
        .await
        .map(|b| b.to_vec())
        .map_err(|e| e.to_string())
}

/// Liest Version und Programmdatei aus der Antwort von GitHub.
fn parse_release(json: &serde_json::Value) -> Result<Release, String> {
    let tag = json["tag_name"].as_str().ok_or("Antwort ohne Versionsnummer")?;
    let asset = json["assets"]
        .as_array()
        .and_then(|list| list.iter().find(|a| a["name"] == ASSET))
        .ok_or("Im neuen Release fehlt die Programmdatei")?;
    // Geladen wird nur aus den Releases dieses Projekts, und nur mit Prüfsumme.
    let url = asset["browser_download_url"]
        .as_str()
        .filter(|u| u.starts_with(DOWNLOADS))
        .ok_or("Unerwartete Download-Adresse")?;
    let sha256 = asset["digest"]
        .as_str()
        .and_then(|d| d.strip_prefix("sha256:"))
        .ok_or("GitHub liefert keine Prüfsumme")?;
    Ok(Release {
        version: tag.trim_start_matches(['v', 'V']).to_string(),
        url: url.to_string(),
        size: asset["size"].as_u64().ok_or("Antwort ohne Dateigröße")?,
        sha256: sha256.to_lowercase(),
    })
}

async fn latest_release() -> Result<Release, String> {
    let body = fetch(API, 10).await?;
    parse_release(&serde_json::from_slice(&body).map_err(|e| e.to_string())?)
}

fn verify(data: &[u8], size: u64, sha256: &str) -> Result<(), String> {
    let hash: String = Sha256::digest(data).iter().map(|b| format!("{b:02x}")).collect();
    if data.len() as u64 != size || hash != sha256 {
        return Err("Die geladene Datei ist unvollständig oder verändert.".into());
    }
    Ok(())
}

/// Legt die neue Datei an die Stelle der alten. Windows erlaubt, eine laufende
/// .exe umzubenennen; gelöscht wird die alte erst beim nächsten Start.
fn swap(exe: &Path, data: &[u8]) -> std::io::Result<()> {
    let new = exe.with_extension("exe.neu");
    let old = exe.with_extension("exe.alt");
    std::fs::write(&new, data)?;
    let _ = std::fs::remove_file(&old);
    std::fs::rename(exe, &old)?;
    if let Err(e) = std::fs::rename(&new, exe) {
        std::fs::rename(&old, exe)?;
        return Err(e);
    }
    Ok(())
}

async fn install(release: &Release) -> Result<std::path::PathBuf, String> {
    let data = fetch(&release.url, 600).await?;
    verify(&data, release.size, &release.sha256)?;
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    swap(&exe, &data).map_err(|e| format!("Die Datei lässt sich nicht ersetzen: {e}"))?;
    Ok(exe)
}

/// Räumt nach einem Update die alte Programmdatei weg.
pub fn cleanup() {
    std::thread::spawn(|| {
        let Ok(exe) = std::env::current_exe() else { return };
        let old = exe.with_extension("exe.alt");
        // Die alte App braucht beim Beenden einen Moment.
        for _ in 0..20 {
            if !old.exists() || std::fs::remove_file(&old).is_ok() {
                return;
            }
            std::thread::sleep(Duration::from_millis(500));
        }
    });
}

static CHECKING: AtomicBool = AtomicBool::new(false);

/// Solange eine Prüfung oder ihr Meldungsfenster offen ist, startet keine zweite.
struct Checking;

impl Checking {
    fn start() -> Option<Self> {
        (!CHECKING.swap(true, Ordering::SeqCst)).then_some(Self)
    }
}

impl Drop for Checking {
    fn drop(&mut self) {
        CHECKING.store(false, Ordering::SeqCst);
    }
}

/// Aus dem Menü neben der Uhr und per Klick auf die Versionsnummer.
/// `agreed`: Im Programmfenster wurde schon zugestimmt, dann ohne Rückfrage.
pub async fn check(app: AppHandle, agreed: bool) {
    let Some(checking) = Checking::start() else { return };
    let current = app.package_info().version.to_string();
    let latest = latest_release().await;
    // Die Meldungsfenster warten auf den Klick und brauchen deshalb einen eigenen Thread.
    std::thread::spawn(move || {
        let _checking = checking;
        match latest {
            Ok(release) if is_newer(&release, &current) => {
                if agreed || ask(&question(&release)) {
                    run(&app, &release);
                }
            }
            Ok(_) => inform("Es gibt keine neue Version."),
            Err(e) => inform(&format!("Die Prüfung ist nicht möglich.\n\n{e}")),
        }
    });
}

fn is_newer(release: &Release, current: &str) -> bool {
    numbers(&release.version) > numbers(current)
}

/// Für den Hinweis im Fenster: die neue Versionsnummer, falls es eine gibt.
pub async fn newer_version(app: &AppHandle) -> Result<Option<String>, String> {
    let current = app.package_info().version.to_string();
    let release = latest_release().await?;
    Ok(is_newer(&release, &current).then_some(release.version))
}

fn question(release: &Release) -> String {
    format!(
        "Version {} gefunden, wollen Sie aktualisieren?\n\nDie App lädt die neue Version herunter ({} MB) und startet danach neu.",
        release.version,
        release.size / 1_000_000
    )
}

fn run(app: &AppHandle, release: &Release) {
    // Das Logo zeigt, dass gerade geladen wird.
    crate::splash::show(600);
    let result = tauri::async_runtime::block_on(install(release));
    crate::splash::close();
    let started = result.and_then(|exe| {
        std::process::Command::new(exe).arg(crate::single::RESTART).spawn().map_err(|e| e.to_string())
    });
    match started {
        Ok(_) => app.exit(0),
        Err(e) => {
            if ask(&format!("Das Update hat nicht geklappt.\n\n{e}\n\nDownload-Seite öffnen?")) {
                open_page();
            }
        }
    }
}

#[cfg(windows)]
fn message(text: &str, question: bool) -> bool {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::WindowsAndMessaging::*;

    let kind = if question {
        MB_YESNO | MB_ICONQUESTION
    } else {
        MB_OK | MB_ICONINFORMATION
    };
    // SAFETY: die Texte leben bis zum Ende des Aufrufs.
    unsafe {
        MessageBoxW(None, &HSTRING::from(text), w!("SC Bordcomputer"), kind | MB_SETFOREGROUND)
            == IDYES
    }
}

#[cfg(windows)]
fn open_page() {
    use windows::core::{w, HSTRING};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    // SAFETY: feste Adresse, keine Daten aus der Antwort.
    unsafe {
        ShellExecuteW(None, w!("open"), &HSTRING::from(PAGE), None, None, SW_SHOWNORMAL);
    }
}

#[cfg(not(windows))]
fn message(_: &str, _: bool) -> bool {
    false
}
#[cfg(not(windows))]
fn open_page() {}

pub(crate) fn ask(text: &str) -> bool {
    message(text, true)
}

pub(crate) fn inform(text: &str) {
    message(text, false);
}

#[cfg(test)]
mod tests {
    use super::{numbers, Checking, parse_release, swap, verify};

    #[test]
    fn only_one_check_at_a_time() {
        let first = Checking::start();
        assert!(first.is_some());
        assert!(Checking::start().is_none());
        drop(first);
        assert!(Checking::start().is_some());
    }

    const HASH_ABC: &str = "ba7816bf8f01cfea414140de5dae2223b00361a396177a9cb410ff61f20015ad";

    fn release(url: &str) -> serde_json::Value {
        serde_json::json!({"tag_name": "v1.2.0", "assets": [{
            "name": "sc-bordcomputer.exe", "browser_download_url": url,
            "size": 3, "digest": format!("sha256:{HASH_ABC}")
        }]})
    }

    #[test]
    fn accepts_downloads_from_this_project_only() {
        let own = "https://github.com/meitscha/SC-Bordcomputer/releases/download/v1.2.0/sc-bordcomputer.exe";
        assert_eq!(parse_release(&release(own)).unwrap().version, "1.2.0");
        assert!(parse_release(&release("https://example.com/sc-bordcomputer.exe")).is_err());
    }

    #[test]
    fn rejects_changed_or_incomplete_files() {
        assert!(verify(b"abc", 3, HASH_ABC).is_ok());
        assert!(verify(b"abd", 3, HASH_ABC).is_err());
        assert!(verify(b"abc", 4, HASH_ABC).is_err());
    }

    #[test]
    fn swaps_the_program_file_and_keeps_the_old_one() {
        let dir = std::env::temp_dir().join(format!("scb-update-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let exe = dir.join("app.exe");
        std::fs::write(&exe, "alt").unwrap();
        swap(&exe, b"neu").unwrap();
        assert_eq!(std::fs::read_to_string(&exe).unwrap(), "neu");
        assert_eq!(std::fs::read_to_string(dir.join("app.exe.alt")).unwrap(), "alt");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[test]
    fn compares_versions_by_number() {
        assert!(numbers("v0.10.0") > numbers("0.9.1"));
        assert!(numbers("0.1.0") < numbers("0.1.1"));
        assert_eq!(numbers("v0.1.1"), numbers("0.1.1"));
    }
}
