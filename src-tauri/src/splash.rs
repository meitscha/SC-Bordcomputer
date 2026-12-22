//! Startbild: Das Logo steht in der Bildschirmmitte, bis die Oberfläche geladen ist.
//! Reines Windows-Fenster in eigenem Thread, weil das Programmfenster beim Start
//! einige Sekunden braucht.

use std::sync::atomic::{AtomicBool, Ordering};

static DONE: AtomicBool = AtomicBool::new(false);

/// Blendet das Startbild aus.
pub fn close() {
    DONE.store(true, Ordering::SeqCst);
}

#[cfg(not(windows))]
pub fn show(_: u64) {}

/// Zeigt das Logo, bis `close` gerufen wird, längstens `seconds` Sekunden.
#[cfg(windows)]
pub fn show(seconds: u64) {
    DONE.store(false, Ordering::SeqCst);
    std::thread::spawn(move || win::run(std::time::Duration::from_secs(seconds)));
}

#[cfg(windows)]
mod win {
    use super::DONE;
    use std::ffi::c_void;
    use std::ptr::{null, null_mut};
    use std::sync::atomic::Ordering;
    use std::time::{Duration, Instant};

    type Handle = *mut c_void;

    #[repr(C)]
    struct BitmapInfoHeader {
        size: u32,
        width: i32,
        height: i32,
        planes: u16,
        bit_count: u16,
        compression: u32,
        size_image: u32,
        x_ppm: i32,
        y_ppm: i32,
        clr_used: u32,
        clr_important: u32,
    }

    #[repr(C)]
    struct Pair {
        x: i32,
        y: i32,
    }

    #[repr(C)]
    struct Blend {
        op: u8,
        flags: u8,
        alpha: u8,
        format: u8,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Handle,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt: Pair,
    }

    #[link(name = "user32")]
    extern "system" {
        #[allow(clippy::too_many_arguments)]
        fn CreateWindowExW(
            ex_style: u32, class: *const u16, title: *const u16, style: u32,
            x: i32, y: i32, width: i32, height: i32,
            parent: Handle, menu: Handle, instance: Handle, param: *const c_void,
        ) -> Handle;
        fn DestroyWindow(hwnd: Handle) -> i32;
        fn SetThreadDpiAwarenessContext(context: isize) -> isize;
        fn GetSystemMetrics(index: i32) -> i32;
        fn LoadImageW(inst: Handle, name: usize, kind: u32, cx: i32, cy: i32, flags: u32) -> Handle;
        fn DrawIconEx(dc: Handle, x: i32, y: i32, icon: Handle, cx: i32, cy: i32, step: u32, brush: Handle, flags: u32) -> i32;
        fn DestroyIcon(icon: Handle) -> i32;
        fn UpdateLayeredWindow(
            hwnd: Handle, screen: Handle, position: *const Pair, size: *const Pair,
            source: Handle, origin: *const Pair, key: u32, blend: *const Blend, flags: u32,
        ) -> i32;
        fn PeekMessageW(msg: *mut Msg, hwnd: Handle, min: u32, max: u32, remove: u32) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
    }
    #[link(name = "gdi32")]
    extern "system" {
        fn CreateCompatibleDC(dc: Handle) -> Handle;
        fn CreateDIBSection(dc: Handle, info: *const BitmapInfoHeader, usage: u32, bits: *mut *mut c_void, section: Handle, offset: u32) -> Handle;
        fn SelectObject(dc: Handle, object: Handle) -> Handle;
        fn DeleteObject(object: Handle) -> i32;
        fn DeleteDC(dc: Handle) -> i32;
    }
    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Handle;
    }

    const APP_ICON_ID: usize = 32512; // Ressourcen-ID, die tauri-build vergibt
    const SIZE: i32 = 256;

    /// Nach `timeout` verschwindet das Bild, auch wenn nichts gemeldet wird.
    pub fn run(timeout: Duration) {
        let class: Vec<u16> = "STATIC\0".encode_utf16().collect();
        // SAFETY: reine Win32-Aufrufe; alle Handles werden hier erzeugt und wieder freigegeben.
        unsafe {
            // Echte Bildschirmpixel, sonst verschiebt die Windows-Skalierung das Bild.
            SetThreadDpiAwarenessContext(-4);
            let x = (GetSystemMetrics(0) - SIZE) / 2;
            let y = (GetSystemMetrics(1) - SIZE) / 2;
            // Durchsichtig (layered), im Vordergrund, ohne Eintrag in der Taskleiste.
            let hwnd = CreateWindowExW(
                0x0008_0000 | 0x0000_0008 | 0x0000_0080,
                class.as_ptr(), null(),
                0x8000_0000 | 0x1000_0000, // ohne Rahmen, sichtbar
                x, y, SIZE, SIZE,
                null_mut(), null_mut(), null_mut(), null(),
            );
            if hwnd.is_null() {
                return;
            }

            let icon = LoadImageW(GetModuleHandleW(null()), APP_ICON_ID, 1, SIZE, SIZE, 0);
            let header = BitmapInfoHeader {
                size: std::mem::size_of::<BitmapInfoHeader>() as u32,
                width: SIZE,
                height: -SIZE,
                planes: 1,
                bit_count: 32,
                compression: 0,
                size_image: 0,
                x_ppm: 0,
                y_ppm: 0,
                clr_used: 0,
                clr_important: 0,
            };
            let dc = CreateCompatibleDC(null_mut());
            let mut bits = null_mut();
            let bitmap = CreateDIBSection(dc, &header, 0, &mut bits, null_mut(), 0);
            let previous = SelectObject(dc, bitmap);
            DrawIconEx(dc, 0, 0, icon, SIZE, SIZE, 0, null_mut(), 3);
            UpdateLayeredWindow(
                hwnd, null_mut(), null(), &Pair { x: SIZE, y: SIZE },
                dc, &Pair { x: 0, y: 0 }, 0,
                &Blend { op: 0, flags: 0, alpha: 255, format: 1 }, 2,
            );

            let start = Instant::now();
            let mut msg: Msg = std::mem::zeroed();
            while !DONE.load(Ordering::SeqCst) && start.elapsed() < timeout {
                while PeekMessageW(&mut msg, null_mut(), 0, 0, 1) != 0 {
                    DispatchMessageW(&msg);
                }
                std::thread::sleep(Duration::from_millis(30));
            }

            DestroyWindow(hwnd);
            SelectObject(dc, previous);
            DeleteObject(bitmap);
            DeleteDC(dc);
            DestroyIcon(icon);
        }
    }
}
