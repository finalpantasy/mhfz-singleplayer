#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::process::Stdio;

use crate::backend::{
    hidden_cmd, run_psql, start_postgres, stop_postgres, update_ini_key, uses_sqlite, Paths,
};

const DEFAULT_SERVER_CONFIG: &str =
    include_str!("../config/erupe-solo-max-content.example.json");

pub struct ReleaseCheck {
    pub label: &'static str,
    pub ok: bool,
    pub path: String,
}

pub fn check_release(paths: &Paths) -> Vec<ReleaseCheck> {
    let mut items: Vec<(&str, std::path::PathBuf)> = Vec::new();
    if !uses_sqlite(paths) {
        items.push(("PostgreSQL (pg_ctl)", paths.pg_ctl.clone()));
        items.push(("PostgreSQL Data", paths.pg_data.join("PG_VERSION")));
    }
    items.extend([
        ("In-Process Engine", paths.inproc_dll.clone()),
        ("Erupe Server", paths.server_exe.clone()),
        ("Server Config", paths.server_config.clone()),
        ("Hunting Road Bin", paths.server_bin.join("rengoku_data.bin")),
        (
            "Custom Quests",
            paths
                .server_bin
                .join("events")
                .join("Custom Quests")
                .join("64551d0.bin"),
        ),
        ("MHF-ZZ Client", paths.client_mhf_exe.clone()),
        ("MHFZ Plus 60+ FPS", paths.d3d9_dll.clone()),
        ("DXVK Backend", paths.dxvk_d3d9_dll.clone()),
        ("DXVK 4K Scaling Conf", paths.dxvk_conf.clone()),
        ("mhf-outpost Launcher", paths.launcher_exe.clone()),
    ]);

    items
        .into_iter()
        .map(|(label, p)| ReleaseCheck {
            label,
            ok: p.exists(),
            path: p.to_string_lossy().to_string(),
        })
        .collect()
}

fn find_7z() -> Option<&'static Path> {
    let p = Path::new(r"C:\Program Files\7-Zip\7z.exe");
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

fn download_file(url: &str, dest: &Path) -> Result<(), String> {
    if let Some(parent) = dest.parent() {
        fs::create_dir_all(parent).map_err(|e| format!("mkdir failed: {e}"))?;
    }
    let status = hidden_cmd(Path::new("curl.exe"))
        .args(["-L", "-C", "-", "-o"])
        .arg(dest)
        .arg(url)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("curl failed: {e}"))?;
    if !status.success() {
        return Err(format!("curl exited with {status} for {url}"));
    }
    Ok(())
}

fn extract_archive(archive: &Path, dest_dir: &Path) -> Result<(), String> {
    fs::create_dir_all(dest_dir).map_err(|e| format!("mkdir failed: {e}"))?;
    if let Some(sevenz) = find_7z() {
        let out_arg = format!("-o{}", dest_dir.display());
        let status = hidden_cmd(sevenz)
            .args(["x", "-y", &out_arg])
            .arg(archive)
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| format!("7z failed: {e}"))?;
        if !status.success() {
            return Err(format!("7z exited with {status}"));
        }
        return Ok(());
    }
    let status = hidden_cmd(Path::new("tar.exe"))
        .arg("-xf")
        .arg(archive)
        .arg("-C")
        .arg(dest_dir)
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .status()
        .map_err(|e| format!("tar failed: {e}"))?;
    if !status.success() {
        return Err(format!("tar exited with {status}"));
    }
    Ok(())
}

fn flatten_nested_bin(bin_dir: &Path) {
    let nested = bin_dir.join("bin");
    if !nested.exists() {
        return;
    }
    if let Ok(entries) = fs::read_dir(&nested) {
        for entry in entries.flatten() {
            let src = entry.path();
            let dst = bin_dir.join(entry.file_name());
            if !dst.exists() {
                let _ = fs::rename(&src, &dst);
            }
        }
    }
    let _ = fs::remove_dir_all(&nested);
}

/// Ensures every component of the local release is present, downloading, extracting,
/// and initializing any missing pieces for a fresh PC.
pub fn verify_or_install(paths: &Paths) -> Result<String, String> {
    fs::create_dir_all(&paths.downloads_dir).map_err(|e| format!("mkdir failed: {e}"))?;
    let mut actions = Vec::new();

    if !paths.server_exe.exists() {
        let zip = paths.downloads_dir.join("erupe-Windows-amd64.zip");
        download_file(
            "https://github.com/Mezeporta/Erupe/releases/download/v9.4.1/erupe-Windows-amd64.zip",
            &zip,
        )?;
        extract_archive(&zip, &paths.server_dir)?;
        actions.push("Downloaded Erupe v9.4.1");
    }

    if !paths.server_config.exists() {
        fs::create_dir_all(&paths.server_dir).ok();
        let cfg = DEFAULT_SERVER_CONFIG.replace("\"CHANGE_ME\"", "\"erupe123\"");
        fs::write(&paths.server_config, cfg)
            .map_err(|e| format!("Failed to write server config.json: {e}"))?;
        actions.push("Created solo max-content config.json");
    }

    if !paths.server_bin.join("rengoku_data.bin").exists() {
        let arc = paths.downloads_dir.join("erupe-bin.7z");
        download_file("https://files.catbox.moe/xf0l7w.7z", &arc)?;
        extract_archive(&arc, &paths.server_bin)?;
        flatten_nested_bin(&paths.server_bin);
        actions.push("Downloaded Erupe quest/scenario binaries");
    }

    if !uses_sqlite(paths) && !paths.pg_ctl.exists() {
        let zip = paths.downloads_dir.join("postgres-bin.zip");
        download_file(
            "https://get.enterprisedb.com/postgresql/postgresql-16.8-1-windows-x64-binaries.zip",
            &zip,
        )?;
        extract_archive(&zip, &paths.root.join("postgres"))?;
        actions.push("Installed PostgreSQL 16.8");
    }

    if !uses_sqlite(paths) && !paths.pg_data.join("PG_VERSION").exists() {
        let initdb = paths.pg_bin.join("initdb.exe");
        let createdb = paths.pg_bin.join("createdb.exe");
        let st = hidden_cmd(&initdb)
            .args(["-D"])
            .arg(&paths.pg_data)
            .args(["-U", "postgres", "--auth=trust", "-E", "UTF8"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
            .map_err(|e| format!("initdb failed: {e}"))?;
        if !st.success() {
            return Err(format!("initdb exited with {st}"));
        }
        let started = start_postgres(paths)?;
        let _ = hidden_cmd(&createdb)
            .args(["-U", "postgres", "erupe"])
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status();
        let _ = run_psql(paths, "ALTER USER postgres WITH PASSWORD 'erupe123';");
        if started {
            stop_postgres(paths);
        }
        actions.push("Initialized local PostgreSQL database");
    }

    if !paths.launcher_exe.exists() {
        let msi = paths.downloads_dir.join("mhf-outpost.msi");
        download_file(
            "https://github.com/Mogapedia/mhf-outpost/releases/download/v0.1.2/MHF.Launcher_0.1.2_x64_en-US.msi",
            &msi,
        )?;
        let launcher_root = paths.root.join("launcher");
        fs::create_dir_all(&launcher_root).ok();
        let target_arg = format!("TARGETDIR={}", launcher_root.display());
        let st = hidden_cmd(Path::new("msiexec.exe"))
            .arg("/a")
            .arg(&msi)
            .arg("/qn")
            .arg(&target_arg)
            .status()
            .map_err(|e| format!("msiexec failed: {e}"))?;
        if !st.success() {
            return Err(format!("msiexec exited with {st}"));
        }
        actions.push("Installed mhf-outpost launcher");
    }

    if !paths.d3d9_dll.exists() || !paths.dxvk_d3d9_dll.exists() {
        let zip = paths.downloads_dir.join("MHFZ-Plus-1.5.3.zip");
        download_file(
            "https://github.com/Sushii-dev/mhfz-plus/releases/download/v1.5.3/MHFZ-Plus-1.5.3.zip",
            &zip,
        )?;
        let stage = paths.downloads_dir.join("mhfz-plus");
        extract_archive(&zip, &stage)?;
        let fps_dir = stage.join("MHFZ-Plus-1.5.3").join("payload").join("fps");
        fs::create_dir_all(&paths.client_dir).ok();
        let _ = fs::copy(fps_dir.join("d3d9.dll"), &paths.d3d9_dll);
        let _ = fs::copy(fps_dir.join("mhfz-fps.ini"), &paths.fps_ini);
        let dxvk_dst = paths.client_dir.join("dxvk");
        fs::create_dir_all(&dxvk_dst).ok();
        let _ = fs::copy(
            fps_dir.join("dxvk").join("d3d9.dll"),
            dxvk_dst.join("d3d9.dll"),
        );
        let _ = update_ini_key(
            &paths.fps_ini,
            "d3d9_backend",
            &paths.dxvk_d3d9_dll.to_string_lossy(),
            "=",
        );
        let _ = update_ini_key(&paths.fps_ini, "pad_triggers", "1", "=");
        let _ = update_ini_key(&paths.fps_ini, "latency_trim", "1", "=");
        let _ = update_ini_key(&paths.fps_ini, "input_latch", "1", "=");
        actions.push("Installed MHFZ Plus v1.5.3 + DXVK");
    }

    if !paths.dxvk_conf.exists() {
        fs::create_dir_all(&paths.client_dir).ok();
        let dxvk_content = "# DXVK 4K Texture Scaling, Filtering & Frame-Pacing for MHFZ + MHFZ Plus\r\n\
            d3d9.maxFrameLatency = 1\r\n\
            d3d9.presentInterval = 0\r\n\
            d3d9.samplerAnisotropy = 16\r\n\
            d3d9.samplerLodBias = -0.5\r\n\
            dxvk.enableGraphicsPipelineLibrary = Auto\r\n";
        let _ = fs::write(&paths.dxvk_conf, dxvk_content);
        actions.push("Created 4K DXVK config");
    }

    if !paths.client_mhf_exe.exists() {
        let zip = paths.downloads_dir.join("MHF-ZZ_Installed_Files.zip");
        download_file(
            "https://archive.org/download/mhf-zz-installed-files/MHF-ZZ_Installed_Files.zip",
            &zip,
        )?;
        extract_archive(&zip, &paths.client_dir)?;
        actions.push("Installed MHF-ZZ client");
    }

    let checks = check_release(paths);
    let missing: Vec<&str> = checks.iter().filter(|c| !c.ok).map(|c| c.label).collect();
    if !missing.is_empty() {
        return Err(format!("Still missing: {}", missing.join(", ")));
    }

    if actions.is_empty() {
        Ok(format!("All {} release components verified OK.", checks.len()))
    } else {
        Ok(format!(
            "Completed: {}. All {} components verified OK.",
            actions.join("; "),
            checks.len()
        ))
    }
}
