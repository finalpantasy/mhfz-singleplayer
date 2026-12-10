#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

mod backend;
mod borderless;
mod installer;

use std::env;
use std::fs;
use std::path::Path;
use std::process::Command;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::Duration;

use backend::{
    hidden_cmd, http_200_ready, is_process_running, read_ini_map, start_erupe, start_postgres,
    stop_erupe, stop_postgres, update_ini_key, InProcEngine, Paths, API_PORT,
};

#[derive(Clone, Debug)]
struct Settings {
    play_mode: String,
    resolution: String,
    window_mode: String,
    texture_scale: String,
    target_fps: String,
    orbit_camera: bool,
    solo_mult: String,
}

impl Default for Settings {
    fn default() -> Self {
        Self {
            play_mode: "solo".to_string(),
            resolution: "3840x2160".to_string(),
            window_mode: "borderless".to_string(),
            texture_scale: "crisp_4k".to_string(),
            target_fps: "0".to_string(),
            orbit_camera: false,
            solo_mult: "2".to_string(),
        }
    }
}

impl Settings {
    fn load(paths: &Paths) -> Self {
        let mut s = Self::default();
        let m = read_ini_map(&paths.sp_ini);
        if let Some(v) = m.get("play_mode") {
            s.play_mode = v.clone();
        }
        if let Some(v) = m.get("resolution") {
            s.resolution = v.clone();
        }
        if let Some(v) = m.get("window_mode") {
            s.window_mode = v.clone();
        }
        if let Some(v) = m.get("texture_scale") {
            s.texture_scale = v.clone();
        }
        if let Some(v) = m.get("target_fps") {
            s.target_fps = v.clone();
        }
        if let Some(v) = m.get("orbit_camera") {
            s.orbit_camera = v == "1" || v.eq_ignore_ascii_case("true");
        }
        if let Some(v) = m.get("solo_mult") {
            s.solo_mult = v.clone();
        }
        s
    }

    fn save(&self, paths: &Paths) -> Result<(), String> {
        let content = format!(
            "play_mode={}\r\nresolution={}\r\nwindow_mode={}\r\ntexture_scale={}\r\ntarget_fps={}\r\norbit_camera={}\r\nsolo_mult={}\r\n",
            self.play_mode,
            self.resolution,
            self.window_mode,
            self.texture_scale,
            self.target_fps,
            if self.orbit_camera { "1" } else { "0" },
            self.solo_mult
        );
        fs::write(&paths.sp_ini, content).map_err(|e| format!("Failed to save singleplayer.ini: {e}"))
    }

    fn apply_to_game(&self, paths: &Paths) -> Result<(), String> {
        self.save(paths)?;

        // 1. Resolution & Window Mode -> client/mhf.ini
        let (w, h) = match self.resolution.as_str() {
            "1920x1080" => ("1920", "1080"),
            "2560x1440" => ("2560", "1440"),
            "3840x2160" => ("3840", "2160"),
            _ => ("3840", "2160"),
        };
        let fs_mode = if self.window_mode == "fullscreen" { "1" } else { "0" };
        if paths.mhf_ini.exists() {
            update_ini_key(&paths.mhf_ini, "FULLSCREEN_MODE", fs_mode, "=")?;
            update_ini_key(&paths.mhf_ini, "WINDOW_RESOLUTION_W", w, "=")?;
            update_ini_key(&paths.mhf_ini, "WINDOW_RESOLUTION_H", h, "=")?;
            update_ini_key(&paths.mhf_ini, "FULLSCREEN_RESOLUTION_W", w, "=")?;
            update_ini_key(&paths.mhf_ini, "FULLSCREEN_RESOLUTION_H", h, "=")?;
        }

        // 2. Texture Scaling -> client/dxvk.conf
        let (af, lod) = match self.texture_scale.as_str() {
            "native" => ("1", "0.0"),
            "perf_4x" => ("4", "0.0"),
            "ultra_4k" => ("16", "-1.0"),
            _ => ("16", "-0.5"), // crisp_4k
        };
        let dxvk_content = format!(
            "# DXVK 4K Texture Scaling, Filtering & Frame-Pacing for MHFZ + MHFZ Plus\r\n\
             d3d9.maxFrameLatency = 1\r\n\
             d3d9.presentInterval = 0\r\n\
             d3d9.samplerAnisotropy = {af}\r\n\
             d3d9.samplerLodBias = {lod}\r\n\
             dxvk.enableGraphicsPipelineLibrary = Auto\r\n"
        );
        fs::write(&paths.dxvk_conf, dxvk_content)
            .map_err(|e| format!("Failed to write dxvk.conf: {e}"))?;

        // 3. FPS Cap & Orbit Camera -> client/mhfz-fps.ini
        if paths.fps_ini.exists() {
            update_ini_key(&paths.fps_ini, "target_fps", &self.target_fps, "=")?;
            update_ini_key(
                &paths.fps_ini,
                "camera",
                if self.orbit_camera { "1" } else { "0" },
                "=",
            )?;
        }

        // 4. Play Mode Host & Solo Multiplier -> server/config.json
        if paths.server_config.exists() {
            let mult: f64 = self.solo_mult.parse().unwrap_or(2.0);
            let carves: i64 = if mult >= 2.0 { 1 } else { 0 };
            if let Ok(raw) = fs::read_to_string(&paths.server_config) {
                if let Ok(mut doc) = serde_json::from_str::<serde_json::Value>(&raw) {
                    if let Some(obj) = doc.as_object_mut() {
                        let host_val = if self.play_mode == "host" { "" } else { "127.0.0.1" };
                        obj.insert("Host".to_string(), serde_json::json!(host_val));
                    }
                    if let Some(gp) = doc
                        .get_mut("GameplayOptions")
                        .and_then(|v| v.as_object_mut())
                    {
                        for k in [
                            "HRPMultiplier",
                            "HRPMultiplierNC",
                            "SRPMultiplier",
                            "SRPMultiplierNC",
                            "GRPMultiplier",
                            "GRPMultiplierNC",
                            "GSRPMultiplier",
                            "GSRPMultiplierNC",
                            "ZennyMultiplier",
                            "ZennyMultiplierNC",
                            "GZennyMultiplier",
                            "GZennyMultiplierNC",
                            "MaterialMultiplier",
                            "MaterialMultiplierNC",
                            "GMaterialMultiplier",
                            "GMaterialMultiplierNC",
                        ] {
                            gp.insert(k.to_string(), serde_json::json!(mult));
                        }
                        for k in ["ExtraCarves", "ExtraCarvesNC", "GExtraCarves", "GExtraCarvesNC"]
                        {
                            gp.insert(k.to_string(), serde_json::json!(carves));
                        }
                    }
                    if let Ok(pretty) = serde_json::to_string_pretty(&doc) {
                        let _ = fs::write(&paths.server_config, pretty);
                    }
                }
            }
        }

        Ok(())
    }
}

fn launch_game_blocking(paths: &Paths, settings: &Settings) -> Result<(), String> {
    settings.apply_to_game(paths)?;

    let mut _inproc: Option<InProcEngine> = None;
    let mut started_pg = false;
    let mut erupe_child = None;

    if settings.play_mode != "join" {
        if paths.inproc_dll.exists() {
            _inproc = Some(InProcEngine::start(paths)?);
        } else {
            started_pg = start_postgres(paths)?;
            erupe_child = start_erupe(paths)?;
        }
    }

    if !paths.launcher_exe.exists() {
        return Err(format!(
            "Missing launcher at {}. Click 'Download / Verify / Build Release' first.",
            paths.launcher_exe.display()
        ));
    }

    let stop_flag = Arc::new(AtomicBool::new(false));
    let watcher = if settings.window_mode == "borderless" {
        Some(borderless::spawn_borderless_watcher(Arc::clone(&stop_flag)))
    } else {
        None
    };

    let launcher_dir = paths.launcher_exe.parent().unwrap_or(&paths.root);
    let mut launcher = Command::new(&paths.launcher_exe)
        .current_dir(launcher_dir)
        .spawn()
        .map_err(|e| format!("Failed to launch mhf-outpost: {e}"))?;

    let _ = launcher.wait();
    while is_process_running("mhf.exe") || is_process_running("mhfi.exe") {
        thread::sleep(Duration::from_secs(2));
    }

    stop_flag.store(true, Ordering::Relaxed);
    if let Some(handle) = watcher {
        let _ = handle.join();
    }

    if let Some(ref mut c) = erupe_child {
        let _ = c.kill();
        let _ = c.wait();
    }
    if started_pg {
        stop_postgres(paths);
    }
    drop(_inproc);
    Ok(())
}

fn show_msg(msg: &str) {
    #[cfg(windows)]
    {
        let escaped = msg.replace('\'', "''");
        let _ = hidden_cmd(Path::new("powershell.exe"))
            .args([
                "-NoProfile",
                "-Command",
                &format!(
                    "Add-Type -AssemblyName PresentationFramework; [System.Windows.MessageBox]::Show('{escaped}','Monster Hunter Frontier Z')"
                ),
            ])
            .status();
    }
}

#[cfg(windows)]
mod gui {
    use std::ffi::c_void;
    use std::path::Path;
    use std::ptr::{null, null_mut};
    use std::sync::{Mutex, OnceLock};

    use crate::backend::{hidden_cmd, port_listening, uses_sqlite, Paths, API_PORT};
    use crate::installer;
    use crate::{launch_game_blocking, show_msg, Settings};

    type Hwnd = *mut c_void;
    type Hinstance = *mut c_void;
    type Hmenu = *mut c_void;
    type Hicon = *mut c_void;
    type Hbrush = *mut c_void;

    const WS_OVERLAPPED: u32 = 0x0000_0000;
    const WS_CAPTION: u32 = 0x00C0_0000;
    const WS_SYSMENU: u32 = 0x0008_0000;
    const WS_MINIMIZEBOX: u32 = 0x0002_0000;
    const WS_VISIBLE: u32 = 0x1000_0000;
    const WS_CHILD: u32 = 0x4000_0000;
    const WS_TABSTOP: u32 = 0x0001_0000;

    const BS_DEFPUSHBUTTON: u32 = 0x0000_0001;
    const BS_AUTOCHECKBOX: u32 = 0x0000_0003;
    const CBS_DROPDOWNLIST: u32 = 0x0003;
    const CB_ADDSTRING: u32 = 0x0143;
    const CB_SETCURSEL: u32 = 0x014E;
    const CB_GETCURSEL: u32 = 0x0147;
    const BM_GETCHECK: u32 = 0x00F0;
    const BM_SETCHECK: u32 = 0x00F1;
    const BST_CHECKED: usize = 1;

    const WM_CREATE: u32 = 0x0001;
    const WM_DESTROY: u32 = 0x0002;
    const WM_COMMAND: u32 = 0x0111;
    const WM_SETFONT: u32 = 0x0030;
    const SW_HIDE: i32 = 0;
    const SW_SHOW: i32 = 5;

    const ID_RES: usize = 101;
    const ID_WIN: usize = 102;
    const ID_TEX: usize = 103;
    const ID_FPS: usize = 104;
    const ID_MULT: usize = 105;
    const ID_CAM: usize = 106;
    const ID_MODE: usize = 107;
    const ID_PLAY: usize = 201;
    const ID_INSTALL: usize = 202;
    const ID_SELFTEST: usize = 203;
    const ID_DASHBOARD: usize = 204;
    const ID_BACKUP: usize = 205;
    const ID_STATUS: usize = 301;

    #[repr(C)]
    struct WndClassExW {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: extern "system" fn(Hwnd, u32, usize, isize) -> isize,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: Hinstance,
        h_icon: Hicon,
        h_cursor: Hicon,
        hbr_background: Hbrush,
        lpsz_menu_name: *const u16,
        lpsz_class_name: *const u16,
        h_icon_sm: Hicon,
    }

    #[repr(C)]
    struct Msg {
        hwnd: Hwnd,
        message: u32,
        w_param: usize,
        l_param: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
    }

    #[link(name = "kernel32")]
    extern "system" {
        fn GetModuleHandleW(name: *const u16) -> Hinstance;
    }

    #[link(name = "gdi32")]
    extern "system" {
        fn GetStockObject(index: i32) -> Hbrush;
    }

    #[link(name = "user32")]
    extern "system" {
        fn RegisterClassExW(wc: *const WndClassExW) -> u16;
        fn CreateWindowExW(
            ex_style: u32,
            class_name: *const u16,
            window_name: *const u16,
            style: u32,
            x: i32,
            y: i32,
            w: i32,
            h: i32,
            parent: Hwnd,
            menu: Hmenu,
            instance: Hinstance,
            param: *mut c_void,
        ) -> Hwnd;
        fn DefWindowProcW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn GetMessageW(msg: *mut Msg, hwnd: Hwnd, min: u32, max: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageW(msg: *const Msg) -> isize;
        fn PostQuitMessage(code: i32);
        fn SendMessageW(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize;
        fn SetWindowTextW(hwnd: Hwnd, text: *const u16) -> i32;
        fn GetDlgItem(hwnd: Hwnd, id: i32) -> Hwnd;
        fn ShowWindow(hwnd: Hwnd, cmd: i32) -> i32;
        fn LoadCursorW(inst: Hinstance, name: *const u16) -> Hicon;
    }

    struct AppState {
        paths: Paths,
    }

    static APP: OnceLock<Mutex<AppState>> = OnceLock::new();

    fn wide(s: &str) -> Vec<u16> {
        s.encode_utf16().chain(std::iter::once(0)).collect()
    }

    fn set_status(hwnd: Hwnd, text: &str) {
        unsafe {
            let lbl = GetDlgItem(hwnd, ID_STATUS as i32);
            let w = wide(text);
            SetWindowTextW(lbl, w.as_ptr());
        }
    }

    fn add_combo_items(hwnd: Hwnd, id: usize, items: &[&str], selected: usize) {
        unsafe {
            let cb = GetDlgItem(hwnd, id as i32);
            for item in items {
                let w = wide(item);
                SendMessageW(cb, CB_ADDSTRING, 0, w.as_ptr() as isize);
            }
            SendMessageW(cb, CB_SETCURSEL, selected, 0);
        }
    }

    fn get_combo_idx(hwnd: Hwnd, id: usize) -> usize {
        unsafe {
            let cb = GetDlgItem(hwnd, id as i32);
            let r = SendMessageW(cb, CB_GETCURSEL, 0, 0);
            if r < 0 { 0 } else { r as usize }
        }
    }

    fn read_gui_settings(hwnd: Hwnd) -> Settings {
        let mode_idx = get_combo_idx(hwnd, ID_MODE);
        let res_idx = get_combo_idx(hwnd, ID_RES);
        let win_idx = get_combo_idx(hwnd, ID_WIN);
        let tex_idx = get_combo_idx(hwnd, ID_TEX);
        let fps_idx = get_combo_idx(hwnd, ID_FPS);
        let mult_idx = get_combo_idx(hwnd, ID_MULT);
        let cam_checked = unsafe {
            let chk = GetDlgItem(hwnd, ID_CAM as i32);
            SendMessageW(chk, BM_GETCHECK, 0, 0) as usize == BST_CHECKED
        };

        Settings {
            play_mode: ["solo", "host", "join"]
                .get(mode_idx)
                .unwrap_or(&"solo")
                .to_string(),
            resolution: ["3840x2160", "2560x1440", "1920x1080"]
                .get(res_idx)
                .unwrap_or(&"3840x2160")
                .to_string(),
            window_mode: ["borderless", "fullscreen", "windowed"]
                .get(win_idx)
                .unwrap_or(&"borderless")
                .to_string(),
            texture_scale: ["crisp_4k", "ultra_4k", "perf_4x", "native"]
                .get(tex_idx)
                .unwrap_or(&"crisp_4k")
                .to_string(),
            target_fps: ["0", "60", "120", "144", "165", "240"]
                .get(fps_idx)
                .unwrap_or(&"0")
                .to_string(),
            orbit_camera: cam_checked,
            solo_mult: ["2", "1", "5"]
                .get(mult_idx)
                .unwrap_or(&"2")
                .to_string(),
        }
    }

    fn ctrl(
        parent: Hwnd,
        inst: Hinstance,
        font: Hbrush,
        class: &str,
        text: &str,
        style: u32,
        x: i32,
        y: i32,
        w: i32,
        h: i32,
        id: usize,
    ) {
        unsafe {
            let c = wide(class);
            let t = wide(text);
            let hwnd = CreateWindowExW(
                0,
                c.as_ptr(),
                t.as_ptr(),
                WS_CHILD | WS_VISIBLE | style,
                x,
                y,
                w,
                h,
                parent,
                id as Hmenu,
                inst,
                null_mut(),
            );
            SendMessageW(hwnd, WM_SETFONT, font as usize, 1);
        }
    }

    extern "system" fn wnd_proc(hwnd: Hwnd, msg: u32, w_param: usize, l_param: isize) -> isize {
        match msg {
            WM_CREATE => {
                let inst = unsafe { GetModuleHandleW(null()) };
                let font = unsafe { GetStockObject(17) }; // DEFAULT_GUI_FONT

                ctrl(hwnd, inst, font, "STATIC", "Play Mode:", 0, 20, 20, 120, 20, 0);
                ctrl(hwnd, inst, font, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 150, 16, 270, 160, ID_MODE);

                ctrl(hwnd, inst, font, "STATIC", "Resolution:", 0, 20, 52, 120, 20, 0);
                ctrl(hwnd, inst, font, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 150, 48, 270, 160, ID_RES);

                ctrl(hwnd, inst, font, "STATIC", "Window Mode:", 0, 20, 84, 120, 20, 0);
                ctrl(hwnd, inst, font, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 150, 80, 270, 160, ID_WIN);

                ctrl(hwnd, inst, font, "STATIC", "4K Texture Scale:", 0, 20, 116, 120, 20, 0);
                ctrl(hwnd, inst, font, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 150, 112, 270, 160, ID_TEX);

                ctrl(hwnd, inst, font, "STATIC", "FPS Cap:", 0, 20, 148, 120, 20, 0);
                ctrl(hwnd, inst, font, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 150, 144, 270, 160, ID_FPS);

                ctrl(hwnd, inst, font, "STATIC", "Solo Multiplier:", 0, 20, 180, 120, 20, 0);
                ctrl(hwnd, inst, font, "COMBOBOX", "", CBS_DROPDOWNLIST | WS_TABSTOP, 150, 176, 270, 160, ID_MULT);

                ctrl(hwnd, inst, font, "BUTTON", "Enable Orbit Camera (Ctrl+Shift+C)", BS_AUTOCHECKBOX | WS_TABSTOP, 150, 212, 270, 22, ID_CAM);

                ctrl(hwnd, inst, font, "BUTTON", "Play MHFZ", BS_DEFPUSHBUTTON | WS_TABSTOP, 20, 250, 400, 38, ID_PLAY);
                ctrl(hwnd, inst, font, "BUTTON", "Download / Verify / Build Release", WS_TABSTOP, 20, 298, 195, 30, ID_INSTALL);
                ctrl(hwnd, inst, font, "BUTTON", "Run Self-Test", WS_TABSTOP, 225, 298, 195, 30, ID_SELFTEST);
                ctrl(hwnd, inst, font, "BUTTON", "Server Dashboard", WS_TABSTOP, 20, 336, 195, 30, ID_DASHBOARD);
                ctrl(hwnd, inst, font, "BUTTON", "Backup Saves", WS_TABSTOP, 225, 336, 195, 30, ID_BACKUP);

                ctrl(hwnd, inst, font, "STATIC", "Ready. Click Play MHFZ or Verify Release.", 0, 20, 378, 400, 38, ID_STATUS);

                let paths = APP.get().unwrap().lock().unwrap().paths.clone();
                let s = Settings::load(&paths);

                add_combo_items(
                    hwnd,
                    ID_MODE,
                    &[
                        "Single-Player (Offline, No Server)",
                        "Host Co-op Lobby (LAN / Friends, Same Save)",
                        "Join Friend / Public Server",
                    ],
                    match s.play_mode.as_str() {
                        "host" => 1,
                        "join" => 2,
                        _ => 0,
                    },
                );

                add_combo_items(
                    hwnd,
                    ID_RES,
                    &["3840x2160 (4K UHD)", "2560x1440 (1440p)", "1920x1080 (1080p)"],
                    match s.resolution.as_str() {
                        "2560x1440" => 1,
                        "1920x1080" => 2,
                        _ => 0,
                    },
                );
                add_combo_items(
                    hwnd,
                    ID_WIN,
                    &["Windowed Borderless Fullscreen", "Exclusive Fullscreen", "Windowed"],
                    match s.window_mode.as_str() {
                        "fullscreen" => 1,
                        "windowed" => 2,
                        _ => 0,
                    },
                );
                add_combo_items(
                    hwnd,
                    ID_TEX,
                    &[
                        "Crisp 4K (16x AF, -0.5 LOD)",
                        "Ultra Sharp 4K (16x AF, -1.0 LOD)",
                        "Performance (4x AF, 0.0 LOD)",
                        "Native (1x AF, 0.0 LOD)",
                    ],
                    match s.texture_scale.as_str() {
                        "ultra_4k" => 1,
                        "perf_4x" => 2,
                        "native" => 3,
                        _ => 0,
                    },
                );
                add_combo_items(
                    hwnd,
                    ID_FPS,
                    &["Monitor Refresh (Uncapped)", "60 FPS", "120 FPS", "144 FPS", "165 FPS", "240 FPS"],
                    match s.target_fps.as_str() {
                        "60" => 1,
                        "120" => 2,
                        "144" => 3,
                        "165" => 4,
                        "240" => 5,
                        _ => 0,
                    },
                );
                add_combo_items(
                    hwnd,
                    ID_MULT,
                    &["2x Solo Boost + Extra Carve", "1x Vanilla Rates", "5x Fast Progression + Extra Carve"],
                    match s.solo_mult.as_str() {
                        "1" => 1,
                        "5" => 2,
                        _ => 0,
                    },
                );
                if s.orbit_camera {
                    unsafe {
                        let chk = GetDlgItem(hwnd, ID_CAM as i32);
                        SendMessageW(chk, BM_SETCHECK, BST_CHECKED, 0);
                    }
                }
                0
            }
            WM_COMMAND => {
                let id = w_param & 0xFFFF;
                let paths = APP.get().unwrap().lock().unwrap().paths.clone();
                match id {
                    ID_PLAY => {
                        let s = read_gui_settings(hwnd);
                        set_status(hwnd, "Starting local server and launching MHFZ...");
                        unsafe { ShowWindow(hwnd, SW_HIDE); }
                        if let Err(e) = launch_game_blocking(&paths, &s) {
                            unsafe { ShowWindow(hwnd, SW_SHOW); }
                            set_status(hwnd, &e);
                            show_msg(&e);
                        } else {
                            unsafe { PostQuitMessage(0); }
                        }
                    }
                    ID_INSTALL => {
                        let _ = read_gui_settings(hwnd).apply_to_game(&paths);
                        set_status(hwnd, "Verifying / downloading local release...");
                        match installer::verify_or_install(&paths) {
                            Ok(msg) => set_status(hwnd, &msg),
                            Err(e) => {
                                set_status(hwnd, &e);
                                show_msg(&e);
                            }
                        }
                    }
                    ID_SELFTEST => {
                        let mcp = paths.root.join("mhf-mcp.exe");
                        if !mcp.exists() {
                            set_status(hwnd, "mhf-mcp.exe not found in root.");
                        } else {
                            set_status(hwnd, "Running full self-test...");
                            match hidden_cmd(&mcp).arg("--selftest").status() {
                                Ok(st) if st.success() => set_status(hwnd, "Self-test PASSED (all checks OK)."),
                                Ok(st) => set_status(hwnd, &format!("Self-test failed (exit {st}).")),
                                Err(e) => set_status(hwnd, &format!("Self-test error: {e}")),
                            }
                        }
                    }
                    ID_DASHBOARD => {
                        if !port_listening(API_PORT) {
                            set_status(hwnd, &format!("Start Play MHFZ first so the local engine is running on :{API_PORT}."));
                        } else {
                            let url = format!("http://127.0.0.1:{API_PORT}/dashboard");
                            let _ = hidden_cmd(Path::new("cmd.exe"))
                                .args(["/c", "start", &url])
                                .spawn();
                            set_status(hwnd, &format!("Opened {url} in browser."));
                        }
                    }
                    ID_BACKUP => {
                        let _ = std::fs::create_dir_all(&paths.backups_saves);
                        if uses_sqlite(&paths) {
                            if paths.save_db.exists() {
                                let out = paths.backups_saves.join("save-backup.db");
                                match std::fs::copy(&paths.save_db, &out) {
                                    Ok(_) => set_status(hwnd, "Saved backup to backups\\saves\\save-backup.db"),
                                    Err(e) => set_status(hwnd, &format!("Backup failed: {e}")),
                                }
                            } else {
                                set_status(hwnd, "No save.db yet (created automatically on first Play).");
                            }
                        } else if port_listening(5432) {
                            let out = paths.backups_saves.join("manual-backup.sql");
                            let st = hidden_cmd(&paths.pg_dump)
                                .args(["-U", "postgres", "-d", "erupe", "-f"])
                                .arg(&out)
                                .env("PGPASSWORD", "erupe123")
                                .status();
                            match st {
                                Ok(s) if s.success() => set_status(hwnd, "Saved backup to backups\\saves\\manual-backup.sql"),
                                _ => set_status(hwnd, "Backup failed."),
                            }
                        } else {
                            set_status(hwnd, "Database is not running (starts automatically when you Play).");
                        }
                    }
                    _ => {}
                }
                0
            }
            WM_DESTROY => {
                unsafe { PostQuitMessage(0); }
                0
            }
            _ => unsafe { DefWindowProcW(hwnd, msg, w_param, l_param) },
        }
    }

    pub fn run_gui(paths: Paths) -> Result<(), String> {
        let _ = APP.set(Mutex::new(AppState { paths }));
        unsafe {
            let inst = GetModuleHandleW(null());
            let cls = wide("MhfSinglePlayerGui");
            let title = wide("Monster Hunter Frontier Z — Single-Player");
            let wc = WndClassExW {
                cb_size: std::mem::size_of::<WndClassExW>() as u32,
                style: 0,
                lpfn_wnd_proc: wnd_proc,
                cb_cls_extra: 0,
                cb_wnd_extra: 0,
                h_instance: inst,
                h_icon: null_mut(),
                h_cursor: LoadCursorW(null_mut(), 32512 as *const u16),
                hbr_background: GetStockObject(0), // WHITE_BRUSH
                lpsz_menu_name: null(),
                lpsz_class_name: cls.as_ptr(),
                h_icon_sm: null_mut(),
            };
            RegisterClassExW(&wc);
            let hwnd = CreateWindowExW(
                0,
                cls.as_ptr(),
                title.as_ptr(),
                WS_OVERLAPPED | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX | WS_VISIBLE,
                200,
                140,
                456,
                464,
                null_mut(),
                null_mut(),
                inst,
                null_mut(),
            );
            if hwnd.is_null() {
                return Err("Failed to create launcher window".to_string());
            }

            let mut msg: Msg = std::mem::zeroed();
            while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        Ok(())
    }
}

fn run() -> Result<(), String> {
    let args: Vec<String> = env::args().collect();
    let paths = Paths::resolve()?;

    if args.iter().any(|a| a == "--verify-release") {
        let checks = installer::check_release(&paths);
        let mut ok_all = true;
        for c in &checks {
            if !c.ok {
                ok_all = false;
            }
            println!("{}: {} ({})", c.label, if c.ok { "OK" } else { "MISSING" }, c.path);
        }
        if !ok_all {
            return Err("One or more release components are missing".to_string());
        }
        return Ok(());
    }

    if args.iter().any(|a| a == "--install") {
        let msg = installer::verify_or_install(&paths)?;
        println!("{msg}");
        return Ok(());
    }

    if args.iter().any(|a| a == "--test-backend") {
        if paths.inproc_dll.exists() {
            let engine = InProcEngine::start(&paths)?;
            let ok = http_200_ready(API_PORT)
                && !is_process_running("erupe-ce.exe")
                && !is_process_running("postgres.exe");
            drop(engine);
            if !ok {
                return Err(format!("In-process backend check failed on 127.0.0.1:{API_PORT}"));
            }
            return Ok(());
        }
        let started_pg = start_postgres(&paths)?;
        let mut erupe_child = start_erupe(&paths)?;
        let ok = http_200_ready(API_PORT);
        if let Some(ref mut c) = erupe_child {
            let _ = c.kill();
            let _ = c.wait();
        } else {
            stop_erupe();
        }
        if started_pg {
            stop_postgres(&paths);
        }
        if !ok {
            return Err(format!("Backend check failed: 127.0.0.1:{API_PORT} did not return HTTP 200"));
        }
        return Ok(());
    }

    if args.iter().any(|a| a == "--play") {
        let settings = Settings::load(&paths);
        return launch_game_blocking(&paths, &settings);
    }

    #[cfg(windows)]
    {
        gui::run_gui(paths)
    }
    #[cfg(not(windows))]
    {
        let settings = Settings::load(&paths);
        launch_game_blocking(&paths, &settings)
    }
}

fn main() {
    if let Err(err) = run() {
        eprintln!("{err}");
        if env::args().count() <= 1 {
            show_msg(&err);
        }
        std::process::exit(1);
    }
}
