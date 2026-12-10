#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::env;
use std::fs::{File, OpenOptions};
use std::io::{Read, Write};
use std::net::{SocketAddr, TcpStream};
use std::path::{Path, PathBuf};
use std::process::{Child, Command, Stdio};
use std::thread;
use std::time::{Duration, Instant};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

#[cfg(windows)]
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

struct Paths {
    root: PathBuf,
    pg_ctl: PathBuf,
    pg_data: PathBuf,
    pg_log: PathBuf,
    server_dir: PathBuf,
    server_exe: PathBuf,
    server_log: PathBuf,
    launcher_exe: PathBuf,
}

impl Paths {
    fn resolve() -> Result<Self, String> {
        let exe = env::current_exe().map_err(|e| format!("Failed to locate executable: {e}"))?;
        let root = exe
            .parent()
            .ok_or_else(|| "Executable has no parent directory".to_string())?
            .to_path_buf();

        Ok(Self {
            pg_ctl: root.join("postgres").join("pgsql").join("bin").join("pg_ctl.exe"),
            pg_data: root.join("postgres").join("data"),
            pg_log: root.join("postgres").join("postgres.log"),
            server_dir: root.join("server"),
            server_exe: root.join("server").join("erupe-ce.exe"),
            server_log: root.join("server").join("erupe.log"),
            launcher_exe: root
                .join("launcher")
                .join("PFiles")
                .join("MHF Launcher")
                .join("mhf-launcher-app.exe"),
            root,
        })
    }
}

fn hidden_cmd(program: &Path) -> Command {
    let mut cmd = Command::new(program);
    #[cfg(windows)]
    cmd.creation_flags(CREATE_NO_WINDOW);
    cmd
}

fn port_listening(port: u16) -> bool {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    TcpStream::connect_timeout(&addr, Duration::from_millis(250)).is_ok()
}

fn http_200_ready(port: u16) -> bool {
    let addr: SocketAddr = ([127, 0, 0, 1], port).into();
    let Ok(mut stream) = TcpStream::connect_timeout(&addr, Duration::from_millis(500)) else {
        return false;
    };
    let _ = stream.set_read_timeout(Some(Duration::from_millis(1000)));
    if stream
        .write_all(b"GET / HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n")
        .is_err()
    {
        return false;
    }
    let mut buf = [0u8; 64];
    let Ok(n) = stream.read(&mut buf) else {
        return false;
    };
    let head = String::from_utf8_lossy(&buf[..n]);
    head.starts_with("HTTP/1.") && head.contains(" 200 ")
}

fn wait_until(timeout: Duration, mut check: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + timeout;
    while Instant::now() < deadline {
        if check() {
            return true;
        }
        thread::sleep(Duration::from_millis(250));
    }
    false
}

fn start_postgres(paths: &Paths) -> Result<bool, String> {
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

fn stop_postgres(paths: &Paths) {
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

fn start_erupe(paths: &Paths) -> Result<Option<Child>, String> {
    if http_200_ready(8080) {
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

    if !wait_until(Duration::from_secs(15), || http_200_ready(8080)) {
        return Err("Erupe API did not respond 200 on 127.0.0.1:8080 within 15s".to_string());
    }
    Ok(Some(child))
}

fn is_game_running() -> bool {
    #[cfg(windows)]
    {
        for image in ["mhf.exe", "mhfi.exe"] {
            if let Ok(out) = hidden_cmd(Path::new("tasklist"))
                .args(["/FI", &format!("IMAGENAME eq {image}"), "/NH"])
                .output()
            {
                let text = String::from_utf8_lossy(&out.stdout);
                if text.to_ascii_lowercase().contains(image) {
                    return true;
                }
            }
        }
    }
    false
}

fn show_error(msg: &str) {
    eprintln!("{msg}");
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

fn run() -> Result<(), String> {
    let test_backend = env::args().any(|a| a == "--test-backend");
    let paths = Paths::resolve()?;

    let started_pg = start_postgres(&paths)?;
    let mut erupe_child = start_erupe(&paths)?;

    if test_backend {
        if !http_200_ready(8080) {
            if let Some(mut c) = erupe_child {
                let _ = c.kill();
                let _ = c.wait();
            }
            if started_pg {
                stop_postgres(&paths);
            }
            return Err("Backend check failed: 127.0.0.1:8080 did not return HTTP 200".to_string());
        }
        if let Some(mut c) = erupe_child {
            let _ = c.kill();
            let _ = c.wait();
        }
        if started_pg {
            stop_postgres(&paths);
        }
        return Ok(());
    }

    if !paths.launcher_exe.exists() {
        return Err(format!(
            "Missing launcher at {} (root: {})",
            paths.launcher_exe.display(),
            paths.root.display()
        ));
    }

    let launcher_dir = paths.launcher_exe.parent().unwrap_or(&paths.root);
    let mut launcher = Command::new(&paths.launcher_exe)
        .current_dir(launcher_dir)
        .spawn()
        .map_err(|e| format!("Failed to launch mhf-outpost: {e}"))?;

    let _ = launcher.wait();
    while is_game_running() {
        thread::sleep(Duration::from_secs(2));
    }

    if let Some(ref mut c) = erupe_child {
        let _ = c.kill();
        let _ = c.wait();
    }
    if started_pg {
        stop_postgres(&paths);
    }
    Ok(())
}

fn main() {
    if let Err(err) = run() {
        show_error(&err);
        std::process::exit(1);
    }
}
