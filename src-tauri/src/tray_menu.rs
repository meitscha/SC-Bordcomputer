//! Das Menü neben der Uhr. Die Bibliothek richtet seine Unterkante am Mauszeiger
//! aus, also mitten in der Taskleiste, die dann die untersten Einträge verdeckt.
//! Deshalb öffnet die App es selbst, oberhalb der Taskleiste.

use tauri::menu::{ContextMenu, Menu};
use tauri::tray::TrayIcon;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, RECT, WPARAM};
use windows::Win32::Graphics::Gdi::{
    GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTONEAREST,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetCursorPos, PostMessageW, SetForegroundWindow, TrackPopupMenu, HMENU, TPM_BOTTOMALIGN,
    TPM_LEFTALIGN, WM_NULL,
};

/// Schiebt den Klickpunkt in den Arbeitsbereich, also aus der Taskleiste heraus.
fn anchor(cursor: (i32, i32), work: RECT) -> (i32, i32) {
    (
        cursor.0.clamp(work.left, work.right),
        cursor.1.clamp(work.top, work.bottom),
    )
}

pub fn show(tray: &TrayIcon, menu: &Menu<tauri::Wry>) {
    // Das Fenster des Symbols empfängt auch die Klicks auf die Menüeinträge.
    let Ok(window) = tray.with_inner_tray_icon(|t| t.window_handle() as isize) else {
        return;
    };
    let Ok(popup) = menu.hpopupmenu() else {
        return;
    };
    let (window, popup) = (HWND(window as _), HMENU(popup as _));
    // SAFETY: reine Win32-Aufrufe im Hauptthread; Fenster und Menü leben mit dem Symbol.
    unsafe {
        let mut cursor = POINT::default();
        if GetCursorPos(&mut cursor).is_err() {
            return;
        }
        let mut info = MONITORINFO {
            cbSize: std::mem::size_of::<MONITORINFO>() as u32,
            ..Default::default()
        };
        let monitor = MonitorFromPoint(cursor, MONITOR_DEFAULTTONEAREST);
        let (x, y) = if GetMonitorInfoW(monitor, &mut info).as_bool() {
            anchor((cursor.x, cursor.y), info.rcWork)
        } else {
            (cursor.x, cursor.y)
        };
        // Ohne Vordergrund schließt sich das Menü beim Klick daneben nicht.
        let _ = SetForegroundWindow(window);
        let _ = TrackPopupMenu(popup, TPM_BOTTOMALIGN | TPM_LEFTALIGN, x, y, None, window, None);
        let _ = PostMessageW(Some(window), WM_NULL, WPARAM(0), LPARAM(0));
    }
}

#[cfg(test)]
mod tests {
    use super::anchor;
    use windows::Win32::Foundation::RECT;

    #[test]
    fn opens_above_the_taskbar() {
        let work = RECT { left: 0, top: 0, right: 2560, bottom: 1392 };
        assert_eq!(anchor((2300, 1416), work), (2300, 1392));
        assert_eq!(anchor((100, 500), work), (100, 500));
    }
}
