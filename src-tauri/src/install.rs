//! Beim ersten Start fragt die App, ob sie sich nach
//! `%LOCALAPPDATA%\Programs\SC Bordcomputer` installieren soll: ohne Adminrechte,
//! mit Verknüpfungen auf dem Desktop und im Startmenü.

use std::path::{Path, PathBuf};

const NAME: &str = "SC Bordcomputer";
const EXE: &str = "sc-bordcomputer.exe";

fn target() -> Option<PathBuf> {
    let local = std::env::var_os("LOCALAPPDATA")?;
    Some(PathBuf::from(local).join("Programs").join(NAME).join(EXE))
}

/// Merkt sich ein "Nein", damit nicht bei jedem Start gefragt wird.
fn declined_marker() -> Option<PathBuf> {
    let roaming = std::env::var_os("APPDATA")?;
    Some(PathBuf::from(roaming).join("sc-bordcomputer").join("ohne-installation"))
}

/// Windows unterscheidet bei Pfaden keine Groß- und Kleinschreibung.
fn same_path(a: &Path, b: &Path) -> bool {
    a.to_string_lossy().to_lowercase() == b.to_string_lossy().to_lowercase()
}

/// Läuft gerade die installierte App?
pub fn is_installed() -> bool {
    matches!((std::env::current_exe(), target()), (Ok(exe), Some(t)) if same_path(&exe, &t))
}

/// Kopiert die Datei an ihren Platz. Eine ältere Installation wird beiseite
/// geschoben, das geht auch, während sie läuft.
fn copy_to(source: &Path, target: &Path) -> std::io::Result<()> {
    if let Some(dir) = target.parent() {
        std::fs::create_dir_all(dir)?;
    }
    let old = target.with_extension("exe.alt");
    let _ = std::fs::remove_file(&old);
    if target.exists() {
        std::fs::rename(target, &old)?;
    }
    if let Err(e) = std::fs::copy(source, target) {
        let _ = std::fs::rename(&old, target);
        return Err(e);
    }
    Ok(())
}

/// Fragt bei Bedarf und installiert. `true`: Die installierte App ist gestartet,
/// diese hier soll sich beenden.
pub fn offer() -> bool {
    // Beim Entwickeln wird nie gefragt.
    if cfg!(debug_assertions) || !cfg!(windows) || is_installed() {
        return false;
    }
    let (Ok(source), Some(target), Some(marker)) =
        (std::env::current_exe(), target(), declined_marker())
    else {
        return false;
    };
    if marker.exists() {
        return false;
    }
    let question = "Soll der SC Bordcomputer auf diesem PC installiert werden?\n\n\
        Er wird nach AppData\\Local kopiert und bekommt eine Verknüpfung auf dem Desktop und im Startmenü.\n\n\
        Bei „Nein“ startet er einfach von hier.";
    if !crate::update::ask(question) {
        if let Some(dir) = marker.parent() {
            let _ = std::fs::create_dir_all(dir);
        }
        let _ = std::fs::write(&marker, "");
        return false;
    }
    let result = copy_to(&source, &target).map_err(|e| e.to_string()).and_then(|_| {
        if let Err(e) = shortcuts::create(&target) {
            crate::update::inform(&format!("Die Verknüpfungen konnten nicht angelegt werden.\n\n{e}"));
        }
        std::process::Command::new(&target).arg(crate::single::RESTART).spawn().map_err(|e| e.to_string())
    });
    match result {
        Ok(_) => true,
        Err(e) => {
            crate::update::inform(&format!("Die Installation hat nicht geklappt.\n\n{e}"));
            false
        }
    }
}

#[cfg(not(windows))]
mod shortcuts {
    pub fn create(_: &std::path::Path) -> Result<(), String> {
        Ok(())
    }
}

#[cfg(windows)]
mod shortcuts {
    use super::NAME;
    use std::path::{Path, PathBuf};
    use windows::core::{Interface, GUID, HSTRING};
    use windows::Win32::System::Com::{
        CoCreateInstance, CoInitializeEx, CoTaskMemFree, CoUninitialize, IPersistFile,
        CLSCTX_INPROC_SERVER, COINIT_APARTMENTTHREADED,
    };
    use windows::Win32::UI::Shell::{
        FOLDERID_Desktop, FOLDERID_Programs, IShellLinkW, SHGetKnownFolderPath, ShellLink,
        KF_FLAG_DEFAULT,
    };

    fn folder(id: &GUID) -> windows::core::Result<PathBuf> {
        // SAFETY: Windows liefert den Text, wir geben ihn danach wieder frei.
        unsafe {
            let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None)?;
            let path = String::from_utf16_lossy(raw.as_wide());
            CoTaskMemFree(Some(raw.0 as *const _));
            Ok(path.into())
        }
    }

    pub fn link(target: &Path, file: &Path) -> windows::core::Result<()> {
        // SAFETY: COM-Aufrufe mit Texten, die bis zum Ende des Aufrufs leben.
        unsafe {
            let shell: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER)?;
            shell.SetPath(&HSTRING::from(target.as_os_str()))?;
            if let Some(dir) = target.parent() {
                shell.SetWorkingDirectory(&HSTRING::from(dir.as_os_str()))?;
            }
            shell
                .cast::<IPersistFile>()?
                .Save(&HSTRING::from(file.as_os_str()), true)
        }
    }

    /// Eigener Thread, damit die COM-Einstellung das Programmfenster nicht berührt.
    pub fn create(target: &Path) -> Result<(), String> {
        let target = target.to_path_buf();
        std::thread::spawn(move || {
            // SAFETY: An- und Abmelden im selben Thread.
            unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok()? };
            let result = [FOLDERID_Desktop, FOLDERID_Programs]
                .iter()
                .try_for_each(|id| link(&target, &folder(id)?.join(format!("{NAME}.lnk"))));
            unsafe { CoUninitialize() };
            result
        })
        .join()
        .map_err(|_| "Abbruch beim Anlegen".to_string())?
        .map_err(|e: windows::core::Error| e.to_string())
    }
}

#[cfg(test)]
mod tests {
    use super::{copy_to, same_path};
    use std::path::Path;

    #[test]
    fn compares_paths_without_case() {
        assert!(same_path(Path::new("C:\\A\\App.exe"), Path::new("c:\\a\\app.EXE")));
        assert!(!same_path(Path::new("C:\\A\\app.exe"), Path::new("C:\\B\\app.exe")));
    }

    #[test]
    fn installs_and_replaces_an_older_copy() {
        let dir = std::env::temp_dir().join(format!("scb-install-{}", std::process::id()));
        std::fs::create_dir_all(&dir).unwrap();
        let source = dir.join("download.exe");
        let target = dir.join("Programs").join("app.exe");
        std::fs::write(&source, "eins").unwrap();
        copy_to(&source, &target).unwrap();
        std::fs::write(&source, "zwei").unwrap();
        copy_to(&source, &target).unwrap();
        assert_eq!(std::fs::read_to_string(&target).unwrap(), "zwei");
        std::fs::remove_dir_all(dir).unwrap();
    }

    #[cfg(windows)]
    #[test]
    fn writes_a_windows_shortcut() {
        use windows::Win32::System::Com::{CoInitializeEx, COINIT_APARTMENTTHREADED};
        let file = std::env::temp_dir().join(format!("scb-{}.lnk", std::process::id()));
        // SAFETY: eigener Test-Thread.
        unsafe { CoInitializeEx(None, COINIT_APARTMENTTHREADED).ok().unwrap() };
        super::shortcuts::link(&std::env::current_exe().unwrap(), &file).unwrap();
        assert!(file.exists());
        std::fs::remove_file(file).unwrap();
    }
}
