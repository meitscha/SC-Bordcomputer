//! Der Bordcomputer läuft nur einmal: Ein zweiter Start holt das laufende Fenster nach vorn.

/// Kennzeichnet den Neustart nach Installation oder Update: Der Vorgänger beendet sich gerade.
pub const RESTART: &str = "--neustart";

#[cfg(windows)]
mod win {
    use std::time::{Duration, Instant};
    use windows::core::{HSTRING, PCWSTR};
    use windows::Win32::Foundation::{CloseHandle, GetLastError, ERROR_ALREADY_EXISTS, HANDLE};
    use windows::Win32::System::Threading::{
        CreateEventW, CreateMutexW, SetEvent, WaitForSingleObject, INFINITE,
    };
    use windows::Win32::UI::WindowsAndMessaging::{AllowSetForegroundWindow, ASFW_ANY};

    const LOCK: &str = "Local\\de.scbordcomputer.app.einmal";
    const SHOW: &str = "Local\\de.scbordcomputer.app.zeigen";

    /// Belegt den Namen; `None`, wenn ihn auch nach `wait` noch jemand hält.
    /// Der Griff bleibt absichtlich offen, Windows gibt ihn beim Beenden frei.
    pub fn claim(name: &str, wait: Duration) -> Option<HANDLE> {
        let until = Instant::now() + wait;
        loop {
            // Ohne Sperre lieber starten als gar nicht.
            let Ok(lock) = (unsafe { CreateMutexW(None, false, &HSTRING::from(name)) }) else {
                return Some(HANDLE::default());
            };
            if unsafe { GetLastError() } != ERROR_ALREADY_EXISTS {
                return Some(lock);
            }
            let _ = unsafe { CloseHandle(lock) };
            if Instant::now() >= until {
                return None;
            }
            std::thread::sleep(Duration::from_millis(100));
        }
    }

    fn event() -> Option<HANDLE> {
        unsafe { CreateEventW(None, false, false, PCWSTR(HSTRING::from(SHOW).as_ptr())) }.ok()
    }

    /// `false`: Es läuft schon einer, er wurde gebeten, sein Fenster zu zeigen.
    pub fn first(restart: bool) -> bool {
        let wait = Duration::from_secs(if restart { 15 } else { 0 });
        if claim(LOCK, wait).is_some() {
            // Früh anlegen, damit auch ein Klick während des Starts ankommt.
            let _ = event();
            return true;
        }
        if let Some(signal) = event() {
            unsafe {
                let _ = AllowSetForegroundWindow(ASFW_ANY);
                let _ = SetEvent(signal);
            }
        }
        false
    }

    pub fn on_second_start(show: impl Fn() + Send + 'static) {
        let Some(signal) = event() else { return };
        let signal = signal.0 as isize;
        std::thread::spawn(move || loop {
            let handle = HANDLE(signal as *mut _);
            if unsafe { WaitForSingleObject(handle, INFINITE) }.0 != 0 {
                return;
            }
            show();
        });
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn only_one_holder_at_a_time() {
            let name = format!("Local\\sc-bordcomputer-test-{}", std::process::id());
            let first = claim(&name, Duration::ZERO).expect("frei");
            assert!(claim(&name, Duration::ZERO).is_none());
            let _ = unsafe { CloseHandle(first) };
            assert!(claim(&name, Duration::ZERO).is_some());
        }
    }
}

#[cfg(windows)]
pub use win::{first, on_second_start};

#[cfg(not(windows))]
pub fn first(_restart: bool) -> bool {
    true
}

#[cfg(not(windows))]
pub fn on_second_start(_show: impl Fn() + Send + 'static) {}
