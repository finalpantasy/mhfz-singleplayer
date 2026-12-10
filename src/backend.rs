#![allow(dead_code)]

use std::env;
use std::fs::{self, File, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
pub const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub const API_PORT: u16 = 6769;
pub const CHANNEL_PORTS: &[u16] = &[44001, 44002, 44003, 44004, 44005, 44006, 44007, 44008];

#[derive(Clone, Debug)]
pub struct Paths {
    pub root: PathBuf,
    pub sp_ini: PathBuf,
    pub save_db: PathBuf,
    pub inproc_dll: PathBuf,
    pub pg_bin: PathBuf,
    pub pg_ctl: PathBuf,
    pub psql: PathBuf,
    pub pg_dump: PathBuf,
    pub pg_data: PathBuf,
    pub pg_log: PathBuf,
    pub server_dir: PathBuf,
    pub server_exe: PathBuf,
    pub saveutil_exe: PathBuf,
    pub server_config: PathBuf,
    pub server_log: PathBuf,
    pub server_bin: PathBuf,
    pub client_dir: PathBuf,
    pub client_mhf_exe: PathBuf,
    pub mhf_ini: PathBuf,
    pub dxvk_conf: PathBuf,
    pub d3d9_dll: PathBuf,
    pub dxvk_d3d9_dll: PathBuf,
    pub fps_ini: PathBuf,
    pub fps_log: PathBuf,
    pub launcher_exe: PathBuf,
    pub backups_saves: PathBuf,
    pub downloads_dir: PathBuf,
}

impl Paths {
    pub fn resolve() -> Result<Self, String> {
        let exe = env::current_exe().map_err(|e| format!("Failed to locate executable: {e}"))?;
        let mut root = exe
            .parent()
            .ok_or_else(|| "Executable has no parent directory".to_string())?
            .to_path_buf();

        if !root.join("server").exists() {
            if let Ok(cwd) = env::current_dir() {
                if cwd.join("server").exists() {
                    root = cwd;
                } else if Path::new(r"F:\Games\MHF\server").exists() {
                    root = PathBuf::from(r"F:\Games\MHF");
                }
            }
        }

        let pg_bin = root.join("postgres").join("pgsql").join("bin");
        let server_dir = root.join("server");
        let client_dir = root.join("client");

        Ok(Self {
            sp_ini: root.join("singleplayer.ini"),
            save_db: root.join("save.db"),
            inproc_dll: root.join("erupe_inproc.dll"),
            pg_ctl: pg_bin.join("pg_ctl.exe"),
            psql: pg_bin.join("psql.exe"),
            pg_dump: pg_bin.join("pg_dump.exe"),
            pg_bin,
            pg_data: root.join("postgres").join("data"),
            pg_log: root.join("postgres").join("postgres.log"),
            server_exe: server_dir.join("erupe-ce.exe"),
            saveutil_exe: server_dir.join("saveutil.exe"),
            server_config: server_dir.join("config.json"),
            server_log: server_dir.join("erupe.log"),
            server_bin: server_dir.join("bin"),
            server_dir,
            client_mhf_exe: client_dir.join("mhf.exe"),
            mhf_ini: client_dir.join("mhf.ini"),
            dxvk_conf: client_dir.join("dxvk.conf"),
            d3d9_dll: client_dir.join("d3d9.dll"),
            dxvk_d3d9_dll: client_dir.join("dxvk").join("d3d9.dll"),
            fps_ini: client_dir.join("mhfz-fps.ini"),
            fps_log: client_dir.join("mhfz-fps.log"),
            client_dir,
            launcher_exe: root
                .join("launcher")
                .join("PFiles")
                .join("MHF Launcher")
                .join("mhf-launcher-app.exe"),
            backups_saves: root.join("backups").join("saves"),
            downloads_dir: root.join("downloads"),
            root,
        })
    }
}

pub fn hidden_cmd(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

pub fn port_listening(port: u16) -> bool {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok()
}

pub fn http_request(port: u16, method: &str, path: &str, body: Option<&str>) -> Option<(u16, String)> {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let mut stream = TcpStream::connect_timeout(&addr, Duration::from_millis(1000)).ok()?;
    let _ = stream.set_read_timeout(Some(Duration::from_millis(3000)));
    let req = match body {
        Some(b) => format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nContent-Type: application/json\r\nContent-Length: {}\r\nConnection: close\r\n\r\n{b}",
            b.len()
        ),
        None => format!(
            "{method} {path} HTTP/1.1\r\nHost: 127.0.0.1:{port}\r\nConnection: close\r\n\r\n"
        ),
    };
    stream.write_all(req.as_bytes()).ok()?;

    let mut raw = Vec::new();
    let _ = stream.read_to_end(&mut raw);
    let text = String::from_utf8_lossy(&raw);
    let (head, resp_body) = text.split_once("\r\n\r\n").unwrap_or((&text, ""));
    let status_line = head.lines().next()?;
    let code: u16 = status_line.split_whitespace().nth(1)?.parse().ok()?;
    Some((code, resp_body.to_string()))
}

pub fn http_200_ready(port: u16) -> bool {
    matches!(http_request(port, "GET", "/health", None), Some((200, _)))
        || matches!(http_request(port, "GET", "/", None), Some((200, _)))
}

pub fn wait_until(timeout: Duration, mut check: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if check() {
            return true;
        }
        thread::sleep(Duration::from_millis(250));
    }
    false
}

pub fn uses_sqlite(paths: &Paths) -> bool {
    let Ok(raw) = fs::read_to_string(&paths.server_config) else {
        return false;
    };
    raw.contains("\"Driver\"") && raw.contains("\"sqlite\"")
}

pub fn start_postgres(paths: &Paths) -> Result<bool, String> {
    if uses_sqlite(paths) {
        return Ok(false);
    }
    if port_listening(5432) {
        return Ok(false);
    }
    if !paths.pg_ctl.exists() {
        return Err(format!("Missing pg_ctl.exe at {}", paths.pg_ctl.display()));
    }
    let status = hidden_cmd(&paths.pg_ctl)
        .arg("-D")
        .arg(&paths.pg_data)
        .arg("-l")
        .arg(&paths.pg_log)
        .arg("start")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("Failed to start PostgreSQL: {e}"))?;

    if !status.success() {
        return Err(format!("pg_ctl start exited with {status}"));
    }
    if !wait_until(Duration::from_secs(10), || port_listening(5432)) {
        return Err("PostgreSQL did not listen on 127.0.0.1:5432 within 10s".to_string());
    }
    Ok(true)
}

pub fn stop_postgres(paths: &Paths) {
    if uses_sqlite(paths) {
        return;
    }
    let _ = hidden_cmd(&paths.pg_ctl)
        .arg("-D")
        .arg(&paths.pg_data)
        .arg("stop")
        .arg("-m")
        .arg("fast")
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status();
}

pub fn start_erupe(paths: &Paths) -> Result<Option<Child>, String> {
    if http_200_ready(API_PORT) {
        return Ok(None);
    }
    if !paths.server_exe.exists() {
        return Err(format!("Missing erupe-ce.exe at {}", paths.server_exe.display()));
    }
    let log_out: File = OpenOptions::new()
        .create(true)
        .write(true)
        .truncate(true)
        .open(&paths.server_log)
        .map_err(|e| format!("Failed to open {}: {e}", paths.server_log.display()))?;
    let log_err = log_out
        .try_clone()
        .map_err(|e| format!("Failed to clone log handle: {e}"))?;

    let child = hidden_cmd(&paths.server_exe)
        .current_dir(&paths.server_dir)
        .stdout(Stdio::from(log_out))
        .stderr(Stdio::from(log_err))
        .spawn()
        .map_err(|e| format!("Failed to start Erupe: {e}"))?;

    if !wait_until(Duration::from_secs(15), || http_200_ready(API_PORT)) {
        return Err(format!(
            "Erupe API did not respond 200 on 127.0.0.1:{API_PORT} within 15s"
        ));
    }
    Ok(Some(child))
}

#[cfg(windows)]
pub struct InProcEngine {
    module: *mut std::ffi::c_void,
    stop_fn: extern "C" fn(),
}

#[cfg(windows)]
impl InProcEngine {
    pub fn start(paths: &Paths) -> Result<Self, String> {
        use std::ffi::{c_void, CString};

        #[link(name = "kernel32")]
        extern "system" {
            fn LoadLibraryW(name: *const u16) -> *mut c_void;
            fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
            fn FreeLibrary(module: *mut c_void) -> i32;
        }

        let wide_path: Vec<u16> = paths
            .inproc_dll
            .to_string_lossy()
            .encode_utf16()
            .chain(std::iter::once(0))
            .collect();

        let module = unsafe { LoadLibraryW(wide_path.as_ptr()) };
        if module.is_null() {
            return Err(format!(
                "LoadLibraryW failed for {}",
                paths.inproc_dll.display()
            ));
        }

        let start_sym = unsafe { GetProcAddress(module, b"ErupeStart\0".as_ptr()) };
        let stop_sym = unsafe { GetProcAddress(module, b"ErupeStop\0".as_ptr()) };
        if start_sym.is_null() || stop_sym.is_null() {
            unsafe { FreeLibrary(module); }
            return Err("Missing ErupeStart/ErupeStop exports in erupe_inproc.dll".to_string());
        }

        let start_fn: extern "C" fn(*const i8) -> i32 = unsafe { std::mem::transmute(start_sym) };
        let stop_fn: extern "C" fn() = unsafe { std::mem::transmute(stop_sym) };

        let work_dir = CString::new(paths.server_dir.to_string_lossy().as_bytes())
            .map_err(|e| format!("Invalid server_dir path: {e}"))?;
        let rc = start_fn(work_dir.as_ptr());
        if rc != 0 {
            unsafe { FreeLibrary(module); }
            return Err(format!("ErupeStart returned error code {rc} (see server\\erupe-inproc-err.log)"));
        }

        if !wait_until(Duration::from_secs(15), || http_200_ready(API_PORT)) {
            stop_fn();
            unsafe { FreeLibrary(module); }
            return Err(format!("In-process API did not respond 200 on 127.0.0.1:{API_PORT}"));
        }

        Ok(Self { module, stop_fn })
    }
}

#[cfg(windows)]
impl Drop for InProcEngine {
    fn drop(&mut self) {
        // Call ErupeStop() to gracefully close listeners and SQLite; do not FreeLibrary
        // because the Go runtime's background sysmon threads stay alive until process exit.
        (self.stop_fn)();
        let _ = self.module;
    }
}

pub fn stop_erupe() {
    #[cfg(windows)]
    {
        let _ = hidden_cmd(Path::new("taskkill"))
            .args(["/IM", "erupe-ce.exe", "/F"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
    }
}

pub fn is_process_running(image: &str) -> bool {
    #[cfg(windows)]
    {
        if let Ok(out) = hidden_cmd(Path::new("tasklist"))
            .args(["/FI", &format!("IMAGENAME eq {image}"), "/NH"])
            .output()
        {
            let text = String::from_utf8_lossy(&out.stdout);
            return text.to_ascii_lowercase().contains(&image.to_ascii_lowercase());
        }
    }
    false
}

pub fn run_psql(paths: &Paths, sql: &str) -> Result<String, String> {
    if !paths.psql.exists() {
        return Err(format!("Missing psql.exe at {}", paths.psql.display()));
    }
    let out = hidden_cmd(&paths.psql)
        .args(["-U", "postgres", "-d", "erupe", "-c", sql])
        .env("PGPASSWORD", "erupe123")
        .output()
        .map_err(|e| format!("Failed to run psql: {e}"))?;
    let stdout = String::from_utf8_lossy(&out.stdout).to_string();
    let stderr = String::from_utf8_lossy(&out.stderr).to_string();
    if !out.status.success() {
        return Err(format!("psql failed: {stderr} {stdout}"));
    }
    Ok(stdout)
}

pub fn tail_file(path: &Path, max_lines: usize) -> String {
    let Ok(content) = fs::read_to_string(path) else {
        return String::new();
    };
    let lines: Vec<&str> = content.lines().collect();
    let start = lines.len().saturating_sub(max_lines);
    lines[start..].join("\n")
}

pub fn update_ini_key(path: &Path, key: &str, value: &str, sep: &str) -> Result<(), String> {
    let raw = fs::read_to_string(path).unwrap_or_default();
    let mut found = false;
    let mut out_lines = Vec::new();
    for line in raw.lines() {
        let trimmed = line.trim_start();
        if !trimmed.starts_with(';') && !trimmed.starts_with('#') && !trimmed.starts_with('[') {
            if let Some((k, _)) = line.split_once('=') {
                if k.trim() == key {
                    out_lines.push(format!("{key}{sep}{value}"));
                    found = true;
                    continue;
                }
            }
        }
        out_lines.push(line.to_string());
    }
    if !found {
        out_lines.push(format!("{key}{sep}{value}"));
    }
    fs::write(path, out_lines.join("\r\n") + "\r\n")
        .map_err(|e| format!("Failed to write {}: {e}", path.display()))
}

pub fn read_ini_map(path: &Path) -> std::collections::BTreeMap<String, String> {
    let mut map = std::collections::BTreeMap::new();
    if let Ok(raw) = fs::read_to_string(path) {
        for line in raw.lines() {
            let trimmed = line.trim();
            if trimmed.is_empty()
                || trimmed.starts_with(';')
                || trimmed.starts_with('#')
                || trimmed.starts_with('[')
            {
                continue;
            }
            if let Some((k, v)) = trimmed.split_once('=') {
                map.insert(k.trim().to_string(), v.trim().to_string());
            }
        }
    }
    map
}
