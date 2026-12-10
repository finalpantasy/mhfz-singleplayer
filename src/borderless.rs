#![allow(dead_code)]

#[cfg(windows)]
mod win {
    use std::ffi::c_void;
    use std::path::Path;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread;
    use std::time::Duration;

    use crate::backend::hidden_cmd;

    type Hwnd = *mut c_void;

    const GWL_STYLE: i32 = -16;
    const WS_CAPTION: isize = 0x00C0_0000;
    const WS_THICKFRAME: isize = 0x0004_0000;
    const WS_MINIMIZEBOX: isize = 0x0002_0000;
    const WS_MAXIMIZEBOX: isize = 0x0001_0000;
    const WS_SYSMENU: isize = 0x0008_0000;
    const WS_POPUP: isize = 0x8000_0000_u32 as isize;

    const SWP_NOZORDER: u32 = 0x0004;
    const SWP_FRAMECHANGED: u32 = 0x0020;
    const SWP_SHOWWINDOW: u32 = 0x0040;

    const SM_CXSCREEN: i32 = 0;
    const SM_CYSCREEN: i32 = 1;

    #[link(name = "user32")]
    extern "system" {
        fn EnumWindows(cb: extern "system" fn(Hwnd, isize) -> i32, lparam: isize) -> i32;
        fn GetWindowThreadProcessId(hwnd: Hwnd, pid: *mut u32) -> u32;
        fn IsWindowVisible(hwnd: Hwnd) -> i32;
        fn GetWindowLongPtrW(hwnd: Hwnd, index: i32) -> isize;
        fn SetWindowLongPtrW(hwnd: Hwnd, index: i32, new_long: isize) -> isize;
        fn SetWindowPos(
            hwnd: Hwnd,
            insert_after: Hwnd,
            x: i32,
            y: i32,
            cx: i32,
            cy: i32,
            flags: u32,
        ) -> i32;
        fn GetSystemMetrics(index: i32) -> i32;
        fn GetWindowRect(hwnd: Hwnd, rect: *mut [i32; 4]) -> i32;
    }

    struct EnumState {
        pids: Vec<u32>,
        screen_w: i32,
        screen_h: i32,
    }

    extern "system" fn enum_cb(hwnd: Hwnd, lparam: isize) -> i32 {
        unsafe {
            if IsWindowVisible(hwnd) == 0 {
                return 1;
            }
            let state = &*(lparam as *const EnumState);
            let mut pid: u32 = 0;
            GetWindowThreadProcessId(hwnd, &mut pid);
            if !state.pids.contains(&pid) {
                return 1;
            }

            let mut rect = [0i32; 4];
            if GetWindowRect(hwnd, &mut rect) == 0 {
                return 1;
            }
            let w = rect[2] - rect[0];
            let h = rect[3] - rect[1];
            // Ignore tiny helper windows
            if w < 320 || h < 240 {
                return 1;
            }

            let style = GetWindowLongPtrW(hwnd, GWL_STYLE);
            let strip = WS_CAPTION | WS_THICKFRAME | WS_MINIMIZEBOX | WS_MAXIMIZEBOX | WS_SYSMENU;
            let desired = (style & !strip) | WS_POPUP;

            if style != desired
                || rect[0] != 0
                || rect[1] != 0
                || w != state.screen_w
                || h != state.screen_h
            {
                SetWindowLongPtrW(hwnd, GWL_STYLE, desired);
                SetWindowPos(
                    hwnd,
                    std::ptr::null_mut(),
                    0,
                    0,
                    state.screen_w,
                    state.screen_h,
                    SWP_NOZORDER | SWP_FRAMECHANGED | SWP_SHOWWINDOW,
                );
            }
        }
        1
    }

    fn game_pids() -> Vec<u32> {
        let mut pids = Vec::new();
        for img in ["mhf.exe", "mhfi.exe"] {
            if let Ok(out) = hidden_cmd(Path::new("tasklist"))
                .args(["/FI", &format!("IMAGENAME eq {img}"), "/FO", "CSV", "/NH"])
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout);
                for line in text.lines() {
                    if line.to_ascii_lowercase().contains(img) {
                        let cols: Vec<&str> = line.split(',').collect();
                        if cols.len() >= 2 {
                            if let Ok(pid) = cols[1].trim_matches('"').parse::<u32>() {
                                pids.push(pid);
                            }
                        }
                    }
                }
            }
        }
        pids
    }

    pub fn spawn_borderless_watcher(stop: Arc<AtomicBool>) -> thread::JoinHandle<()> {
        thread::spawn(move || {
            while !stop.load(Ordering::Relaxed) {
                let pids = game_pids();
                if !pids.is_empty() {
                    let (sw, sh) = unsafe {
                        (GetSystemMetrics(SM_CXSCREEN), GetSystemMetrics(SM_CYSCREEN))
                    };
                    if sw > 0 && sh > 0 {
                        let state = EnumState {
                            pids,
                            screen_w: sw,
                            screen_h: sh,
                        };
                        unsafe {
                            EnumWindows(enum_cb, &state as *const EnumState as isize);
                        }
                    }
                }
                thread::sleep(Duration::from_millis(750));
            }
        })
    }
}

#[cfg(windows)]
pub use win::spawn_borderless_watcher;

#[cfg(not(windows))]
pub fn spawn_borderless_watcher(
    _stop: std::sync::Arc<std::sync::atomic::AtomicBool>,
) -> std::thread::JoinHandle<()> {
    std::thread::spawn(|| {})
}
