#![allow(dead_code)]

use std::fs;
use std::path::Path;
use std::process::Stdio;

use crate::backend::{hidden_cmd, Paths};

pub struct ReleaseCheck {
    pub label: &'static str,
    pub ok: bool,
    pub path: String,
}

pub fn check_release(paths: &Paths) -> Vec<ReleaseCheck> {
    let items: [(&str, std::path::PathBuf); 12] = [
        ("PostgreSQL (pg_ctl)", paths.pg_ctl.clone()),
        ("PostgreSQL Data", paths.pg_data.join("PG_VERSION")),
        ("Erupe Server", paths.server_exe.clone()),
        ("Erupe SaveUtil", paths.saveutil_exe.clone()),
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
    ];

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

/// Ensures every component of the local release is present, downloading any missing pieces.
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

    if !paths.server_bin.join("rengoku_data.bin").exists() {
        let arc = paths.downloads_dir.join("erupe-bin.7z");
        download_file("https://files.catbox.moe/xf0l7w.7z", &arc)?;
        extract_archive(&arc, &paths.server_bin)?;
        actions.push("Downloaded Erupe quest/scenario binaries");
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
        actions.push("Installed MHFZ Plus v1.5.3 + DXVK");
    }

    if !paths.pg_ctl.exists() {
        let zip = paths.downloads_dir.join("postgres-bin.zip");
        download_file(
            "https://get.enterprisedb.com/postgresql/postgresql-16.8-1-windows-x64-binaries.zip",
            &zip,
        )?;
        extract_archive(&zip, &paths.root.join("postgres"))?;
        actions.push("Installed PostgreSQL 16.8");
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
