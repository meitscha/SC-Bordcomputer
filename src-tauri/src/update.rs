//! "Auf neue Version prüfen": fragt GitHub nach dem neuesten Release. Geladen
//! oder installiert wird nichts, bei "Ja" öffnet sich nur die Download-Seite.

const API: &str = "https://api.github.com/repos/meitscha/SC-Bordcomputer/releases/latest";
const PAGE: &str = "https://github.com/meitscha/SC-Bordcomputer/releases/latest";

fn numbers(version: &str) -> Vec<u32> {
    version
        .trim()
        .trim_start_matches(['v', 'V'])
        .split('.')
        .map(|part| part.parse().unwrap_or(0))
        .collect()
}

async fn latest_version() -> Result<String, String> {
    let client = reqwest::Client::builder()
        .user_agent("SC-Bordcomputer")
        .timeout(std::time::Duration::from_secs(10))
        .build()
        .map_err(|e| e.to_string())?;
    let body = client
        .get(API)
        .send()
        .await
        .and_then(reqwest::Response::error_for_status)
        .map_err(|e| e.to_string())?
        .text()
        .await
        .map_err(|e| e.to_string())?;
    let json: serde_json::Value = serde_json::from_str(&body).map_err(|e| e.to_string())?;
    let tag = json["tag_name"].as_str().ok_or("Antwort ohne Versionsnummer")?;
    Ok(tag.trim_start_matches(['v', 'V']).to_string())
}

pub async fn check(current: String) {
    let latest = latest_version().await;
    // Das Meldungsfenster wartet auf den Klick und braucht deshalb einen eigenen Thread.
    std::thread::spawn(move || match latest {
        Ok(version) if numbers(&version) > numbers(&current) => {
            if ask(&format!("Version {version} gefunden, wollen Sie aktualisieren?")) {
                open_page();
            }
        }
        Ok(_) => inform("Es gibt keine neue Version."),
        Err(e) => inform(&format!("Die Prüfung ist nicht möglich.\n\n{e}")),
    });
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

fn ask(text: &str) -> bool {
    message(text, true)
}

fn inform(text: &str) {
    message(text, false);
}

#[cfg(test)]
mod tests {
    use super::numbers;

    #[test]
    fn compares_versions_by_number() {
        assert!(numbers("v0.10.0") > numbers("0.9.1"));
        assert!(numbers("0.1.0") < numbers("0.1.1"));
        assert_eq!(numbers("v0.1.1"), numbers("0.1.1"));
    }
}
