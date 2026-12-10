mod backend;

use std::collections::BTreeMap;
use std::env;
use std::fs;
use std::io::{self, BufRead, Write};
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

use backend::{
    hidden_cmd, http_request, is_process_running, port_listening, run_psql, start_erupe,
    start_postgres, stop_erupe, stop_postgres, tail_file, update_ini_key, uses_sqlite, Paths,
    API_PORT, CHANNEL_PORTS,
};
use serde_json::{json, Value};

fn count_files(dir: &Path) -> usize {
    let Ok(entries) = fs::read_dir(dir) else {
        return 0;
    };
    let mut total = 0;
    for entry in entries.flatten() {
        let path = entry.path();
        if path.is_dir() {
            total += count_files(&path);
        } else if path.is_file() {
            total += 1;
        }
    }
    total
}

fn collect_matching_files(dir: &Path, filter: &str, limit: usize, out: &mut Vec<String>) {
    if out.len() >= limit {
        return;
    }
    let Ok(entries) = fs::read_dir(dir) else {
        return;
    };
    for entry in entries.flatten() {
        if out.len() >= limit {
            break;
        }
        let path = entry.path();
        if path.is_dir() {
            collect_matching_files(&path, filter, limit, out);
        } else if path.is_file() {
            let s = path.to_string_lossy().to_string();
            if filter.is_empty() || s.to_ascii_lowercase().contains(filter) {
                out.push(s);
            }
        }
    }
}

fn tool_status(paths: &Paths) -> Value {
    let sqlite_mode = uses_sqlite(paths);
    let pg_up = if sqlite_mode { false } else { port_listening(5432) };
    let api_health = http_request(API_PORT, "GET", "/health", None);
    let api_status = http_request(API_PORT, "GET", "/v2/server/status", None);
    let sign_up = port_listening(53312);
    let entrance_up = port_listening(53310);

    let mut channels = BTreeMap::new();
    for &p in CHANNEL_PORTS {
        channels.insert(p.to_string(), port_listening(p));
    }

    json!({
        "database_mode": if sqlite_mode { "sqlite" } else { "postgres" },
        "save_db_exists": paths.save_db.exists(),
        "postgres_5432": pg_up,
        "api_8080_health": api_health.map(|(c, b)| json!({"code": c, "body": b})),
        "api_8080_status": api_status.map(|(c, b)| json!({"code": c, "body": serde_json::from_str::<Value>(&b).unwrap_or(Value::String(b))})),
        "sign_53312": sign_up,
        "entrance_53310": entrance_up,
        "channels": channels,
        "processes": {
            "erupe_ce": is_process_running("erupe-ce.exe"),
            "postgres": is_process_running("postgres.exe"),
            "mhf_exe": is_process_running("mhf.exe"),
            "launcher": is_process_running("mhf-launcher-app.exe")
        },
        "fps_log_tail": tail_file(&paths.fps_log, 10)
    })
}

fn tool_server_control(paths: &Paths, args: &Value) -> Result<Value, String> {
    let action = args
        .get("action")
        .and_then(|v| v.as_str())
        .ok_or("Missing required string parameter: action")?;

    match action {
        "start" => {
            let pg_started = start_postgres(paths)?;
            let erupe_child = start_erupe(paths)?;
            if let Some(child) = erupe_child {
                std::mem::forget(child);
            }
            Ok(json!({
                "action": "start",
                "postgres_started": pg_started,
                "status": tool_status(paths)
            }))
        }
        "stop" => {
            stop_erupe();
            stop_postgres(paths);
            Ok(json!({ "action": "stop", "stopped": true }))
        }
        "restart" => {
            stop_erupe();
            stop_postgres(paths);
            start_postgres(paths)?;
            if let Some(child) = start_erupe(paths)? {
                std::mem::forget(child);
            }
            Ok(json!({ "action": "restart", "status": tool_status(paths) }))
        }
        "logs" => {
            let lines = args.get("lines").and_then(|v| v.as_u64()).unwrap_or(40) as usize;
            Ok(json!({
                "erupe_log": tail_file(&paths.server_log, lines),
                "postgres_log": tail_file(&paths.pg_log, lines)
            }))
        }
        other => Err(format!("Unsupported action: {other}")),
    }
}

fn tool_run_selftest(paths: &Paths) -> Result<Value, String> {
    let was_pg_up = port_listening(5432);
    let was_erupe_up = port_listening(API_PORT);

    let mut checks: Vec<Value> = Vec::new();
    let mut all_ok = true;

    let mut record = |name: &str, ok: bool, detail: Value| {
        if !ok {
            all_ok = false;
        }
        checks.push(json!({ "name": name, "ok": ok, "detail": detail }));
    };

    let required = [
        ("MHF-SinglePlayer.exe", paths.root.join("MHF-SinglePlayer.exe")),
        ("erupe_inproc.dll", paths.inproc_dll.clone()),
        ("singleplayer.ini", paths.sp_ini.clone()),
        ("erupe-ce.exe", paths.server_exe.clone()),
        ("saveutil.exe", paths.saveutil_exe.clone()),
        ("config.json", paths.server_config.clone()),
        ("rengoku_data.bin", paths.server_bin.join("rengoku_data.bin")),
        (
            "custom_quest_64551",
            paths
                .server_bin
                .join("events")
                .join("Custom Quests")
                .join("64551d0.bin"),
        ),
        ("client_mhf.exe", paths.client_mhf_exe.clone()),
        ("mhf_ini", paths.mhf_ini.clone()),
        ("dxvk_conf", paths.dxvk_conf.clone()),
        ("mhfz_plus_d3d9.dll", paths.d3d9_dll.clone()),
        ("mhfz_fps_ini", paths.fps_ini.clone()),
        ("dxvk_d3d9.dll", paths.dxvk_d3d9_dll.clone()),
        ("mhf_outpost", paths.launcher_exe.clone()),
    ];
    for (label, p) in required {
        record(
            &format!("file:{label}"),
            p.exists(),
            json!({ "path": p.to_string_lossy() }),
        );
    }

    let mhf_ini_raw = fs::read_to_string(&paths.mhf_ini).unwrap_or_default();
    record(
        "config:4k_borderless",
        mhf_ini_raw.contains("WINDOW_RESOLUTION_W=3840") && mhf_ini_raw.contains("FULLSCREEN_MODE=0"),
        json!({ "mhf_ini": paths.mhf_ini.to_string_lossy() }),
    );

    let sqlite_mode = uses_sqlite(paths);
    let pg_started = start_postgres(paths)?;
    let mut erupe_child = start_erupe(paths)?;

    if sqlite_mode {
        record(
            "file:save_db",
            paths.save_db.exists(),
            json!({ "path": paths.save_db.to_string_lossy() }),
        );
    } else {
        record("port:postgres_5432", port_listening(5432), json!(5432));
    }
    record("port:api_6769", port_listening(API_PORT), json!(API_PORT));
    record("port:entrance_53310", port_listening(53310), json!(53310));
    record("port:sign_53312", port_listening(53312), json!(53312));
    for &p in CHANNEL_PORTS {
        record(&format!("port:channel_{p}"), port_listening(p), json!(p));
    }

    for ep in ["/health", "/version", "/v2/server/status", "/api/dashboard/stats"] {
        let res = http_request(API_PORT, "GET", ep, None);
        let ok = matches!(&res, Some((200, _)));
        record(
            &format!("http:{ep}"),
            ok,
            json!(res.map(|(c, b)| json!({"code": c, "body": b}))),
        );
    }

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);
    let auth_user = format!("__selftest_{ts}__");
    let auth_body = format!(r#"{{"username":"{auth_user}","password":"__selftest_pw__"}}"#);
    let reg = http_request(API_PORT, "POST", "/v2/register", Some(&auth_body));
    let reg_ok = matches!(&reg, Some((200 | 201 | 409, _)));
    record("auth:register", reg_ok, json!(reg));

    let login = http_request(API_PORT, "POST", "/v2/login", Some(&auth_body));
    let login_ok = match &login {
        Some((200, body)) => body.contains("token"),
        _ => false,
    };
    record("auth:login", login_ok, json!(login));

    if !sqlite_mode {
        let cleanup = run_psql(paths, "DELETE FROM users WHERE username='__selftest__';");
        record("db:cleanup_selftest_user", cleanup.is_ok(), json!(cleanup));
    }

    let log_text = fs::read_to_string(&paths.server_log).unwrap_or_default();
    let fatal_lines: Vec<&str> = log_text
        .lines()
        .filter(|l| l.contains("FATAL") || l.contains("panic"))
        .collect();
    record("logs:no_fatal_or_panic", fatal_lines.is_empty(), json!(fatal_lines));

    if !was_erupe_up {
        if let Some(ref mut c) = erupe_child {
            let _ = c.kill();
            let _ = c.wait();
        } else {
            stop_erupe();
        }
    } else if let Some(child) = erupe_child {
        std::mem::forget(child);
    }
    if !was_pg_up && pg_started {
        stop_postgres(paths);
    }

    Ok(json!({
        "all_passed": all_ok,
        "checks": checks
    }))
}

fn tool_db_query(paths: &Paths, args: &Value) -> Result<Value, String> {
    let sql = args
        .get("sql")
        .and_then(|v| v.as_str())
        .ok_or("Missing required string parameter: sql")?
        .trim();

    let upper = sql.to_ascii_uppercase();
    let allowed = upper.starts_with("SELECT ")
        || upper.starts_with("WITH ")
        || upper.starts_with("EXPLAIN ")
        || upper == "\\DT";
    if !allowed {
        return Err("Only read-only SELECT, WITH, EXPLAIN, or \\dt queries are permitted".to_string());
    }
    if !port_listening(5432) {
        return Err("PostgreSQL is not running. Start the server first with mhf_server_control.".to_string());
    }
    let out = run_psql(paths, sql)?;
    Ok(json!({ "output": out }))
}

fn tool_config_get(paths: &Paths, args: &Value) -> Result<Value, String> {
    let target = args
        .get("target")
        .and_then(|v| v.as_str())
        .ok_or("Missing required string parameter: target (\"server\" | \"fps\" | \"display\" | \"dxvk\")")?;
    match target {
        "server" => {
            let raw = fs::read_to_string(&paths.server_config)
                .map_err(|e| format!("Failed to read config.json: {e}"))?;
            let parsed: Value = serde_json::from_str(&raw)
                .map_err(|e| format!("Failed to parse config.json: {e}"))?;
            Ok(parsed)
        }
        "fps" => {
            let raw = fs::read_to_string(&paths.fps_ini)
                .map_err(|e| format!("Failed to read mhfz-fps.ini: {e}"))?;
            Ok(json!({ "path": paths.fps_ini.to_string_lossy(), "content": raw }))
        }
        "display" => {
            let raw = fs::read_to_string(&paths.mhf_ini)
                .map_err(|e| format!("Failed to read mhf.ini: {e}"))?;
            Ok(json!({ "path": paths.mhf_ini.to_string_lossy(), "content": raw }))
        }
        "dxvk" => {
            let raw = fs::read_to_string(&paths.dxvk_conf)
                .map_err(|e| format!("Failed to read dxvk.conf: {e}"))?;
            Ok(json!({ "path": paths.dxvk_conf.to_string_lossy(), "content": raw }))
        }
        other => Err(format!("Unknown config target: {other}")),
    }
}

fn val_to_str(val: &Value) -> Result<String, String> {
    match val {
        Value::String(s) => Ok(s.clone()),
        Value::Number(n) => Ok(n.to_string()),
        Value::Bool(b) => Ok(if *b { "1".to_string() } else { "0".to_string() }),
        _ => Err("Value must be string, number, or boolean".to_string()),
    }
}

fn tool_config_set(paths: &Paths, args: &Value) -> Result<Value, String> {
    let target = args
        .get("target")
        .and_then(|v| v.as_str())
        .ok_or("Missing required string parameter: target (\"server\" | \"fps\" | \"display\" | \"dxvk\")")?;
    let key = args
        .get("key")
        .and_then(|v| v.as_str())
        .ok_or("Missing required string parameter: key")?;
    let val = args
        .get("value")
        .ok_or("Missing required parameter: value")?;

    match target {
        "fps" => {
            let val_str = val_to_str(val)?;
            let raw = fs::read_to_string(&paths.fps_ini)
                .map_err(|e| format!("Failed to read mhfz-fps.ini: {e}"))?;
            let _ = fs::write(paths.fps_ini.with_extension("ini.bak"), &raw);
            update_ini_key(&paths.fps_ini, key, &val_str, "=")?;
            Ok(json!({ "updated": "fps", "key": key, "value": val_str }))
        }
        "display" => {
            let val_str = val_to_str(val)?;
            let raw = fs::read_to_string(&paths.mhf_ini)
                .map_err(|e| format!("Failed to read mhf.ini: {e}"))?;
            let _ = fs::write(paths.mhf_ini.with_extension("ini.bak"), &raw);
            update_ini_key(&paths.mhf_ini, key, &val_str, "=")?;
            Ok(json!({ "updated": "display", "key": key, "value": val_str }))
        }
        "dxvk" => {
            let val_str = val_to_str(val)?;
            let raw = fs::read_to_string(&paths.dxvk_conf).unwrap_or_default();
            let _ = fs::write(paths.dxvk_conf.with_extension("conf.bak"), &raw);
            update_ini_key(&paths.dxvk_conf, key, &val_str, " = ")?;
            Ok(json!({ "updated": "dxvk", "key": key, "value": val_str }))
        }
        "server" => {
            let raw = fs::read_to_string(&paths.server_config)
                .map_err(|e| format!("Failed to read config.json: {e}"))?;
            let _ = fs::write(paths.server_config.with_extension("json.bak"), &raw);
            let mut doc: Value = serde_json::from_str(&raw)
                .map_err(|e| format!("Failed to parse config.json: {e}"))?;

            if let Some(subkey) = key.strip_prefix("GameplayOptions.") {
                let gp = doc
                    .get_mut("GameplayOptions")
                    .and_then(|v| v.as_object_mut())
                    .ok_or("GameplayOptions object missing in config.json")?;
                gp.insert(subkey.to_string(), val.clone());
            } else {
                let obj = doc
                    .as_object_mut()
                    .ok_or("config.json root is not an object")?;
                obj.insert(key.to_string(), val.clone());
            }
            let pretty = serde_json::to_string_pretty(&doc)
                .map_err(|e| format!("Failed to serialize config.json: {e}"))?;
            fs::write(&paths.server_config, pretty)
                .map_err(|e| format!("Failed to write config.json: {e}"))?;
            Ok(json!({ "updated": "server", "key": key, "value": val }))
        }
        other => Err(format!("Unknown config target: {other}")),
    }
}

fn tool_quests_list(paths: &Paths, args: &Value) -> Value {
    let filter = args
        .get("filter")
        .and_then(|v| v.as_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    let limit = args.get("limit").and_then(|v| v.as_u64()).unwrap_or(50) as usize;

    let quests_count = count_files(&paths.server_bin.join("quests"));
    let events_count = count_files(&paths.server_bin.join("events"));
    let scenarios_count = count_files(&paths.server_bin.join("scenarios"));
    let custom_count = count_files(&paths.server_bin.join("events").join("Custom Quests"));

    let mut matches = Vec::new();
    if !filter.is_empty() {
        collect_matching_files(&paths.server_bin, &filter, limit, &mut matches);
    } else {
        collect_matching_files(
            &paths.server_bin.join("events").join("Custom Quests"),
            "",
            limit,
            &mut matches,
        );
    }

    json!({
        "counts": {
            "quests": quests_count,
            "events": events_count,
            "scenarios": scenarios_count,
            "custom_quests": custom_count
        },
        "matches": matches
    })
}

fn tool_save_backup(paths: &Paths) -> Result<Value, String> {
    fs::create_dir_all(&paths.backups_saves)
        .map_err(|e| format!("Failed to create backup dir: {e}"))?;

    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map(|d| d.as_secs())
        .unwrap_or(0);

    let out_file = if uses_sqlite(paths) {
        if !paths.save_db.exists() {
            return Err("No save.db found yet (created automatically on first start).".to_string());
        }
        let dst = paths.backups_saves.join(format!("save-{ts}.db"));
        fs::copy(&paths.save_db, &dst)
            .map_err(|e| format!("Failed to copy save.db: {e}"))?;
        dst
    } else {
        if !port_listening(5432) {
            return Err("PostgreSQL is not running. Start the server first with mhf_server_control.".to_string());
        }
        let dst = paths.backups_saves.join(format!("erupe-{ts}.sql"));
        let out = hidden_cmd(&paths.pg_dump)
            .args(["-U", "postgres", "-d", "erupe", "-f"])
            .arg(&dst)
            .env("PGPASSWORD", "erupe123")
            .output()
            .map_err(|e| format!("Failed to run pg_dump: {e}"))?;
        if !out.status.success() {
            return Err(format!(
                "pg_dump failed: {}",
                String::from_utf8_lossy(&out.stderr)
            ));
        }
        dst
    };

    let mut existing = Vec::new();
    if let Ok(entries) = fs::read_dir(&paths.backups_saves) {
        for e in entries.flatten() {
            existing.push(e.file_name().to_string_lossy().to_string());
        }
    }

    Ok(json!({
        "backup_file": out_file.to_string_lossy(),
        "backups": existing
    }))
}

fn tools_schema() -> Value {
    json!([
        {
            "name": "mhf_status",
            "description": "Check live status of PostgreSQL, Erupe API/Sign/Entrance/Channel ports, game processes, and MHFZ Plus FPS log tail.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "mhf_server_control",
            "description": "Start, stop, restart, or read logs for the local PostgreSQL and Erupe server.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "action": { "type": "string", "enum": ["start", "stop", "restart", "logs"] },
                    "lines": { "type": "integer", "description": "Number of log lines for action=logs (default 40)" }
                },
                "required": ["action"]
            }
        },
        {
            "name": "mhf_run_selftest",
            "description": "Run the end-to-end automated bug-test suite across files, 4K/borderless config, ports, HTTP endpoints, auth roundtrip, DB cleanup, and server logs.",
            "inputSchema": { "type": "object", "properties": {} }
        },
        {
            "name": "mhf_db_query",
            "description": "Run a read-only SQL query (SELECT, WITH, EXPLAIN, or \\dt) against the local erupe PostgreSQL database.",
            "inputSchema": {
                "type": "object",
                "properties": { "sql": { "type": "string" } },
                "required": ["sql"]
            }
        },
        {
            "name": "mhf_config_get",
            "description": "Read server/config.json, client/mhfz-fps.ini (fps), client/mhf.ini (display), or client/dxvk.conf (dxvk).",
            "inputSchema": {
                "type": "object",
                "properties": { "target": { "type": "string", "enum": ["server", "fps", "display", "dxvk"] } },
                "required": ["target"]
            }
        },
        {
            "name": "mhf_config_set",
            "description": "Update a key in client/mhfz-fps.ini, client/mhf.ini, client/dxvk.conf, or server/config.json (creates a .bak backup first).",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "target": { "type": "string", "enum": ["server", "fps", "display", "dxvk"] },
                    "key": { "type": "string" },
                    "value": {}
                },
                "required": ["target", "key", "value"]
            }
        },
        {
            "name": "mhf_quests_list",
            "description": "Count and search installed quests, events, custom quests, and scenarios in server/bin/.",
            "inputSchema": {
                "type": "object",
                "properties": {
                    "filter": { "type": "string" },
                    "limit": { "type": "integer" }
                }
            }
        },
        {
            "name": "mhf_save_backup",
            "description": "Create a timestamped SQL backup of the local erupe PostgreSQL database and list backups.",
            "inputSchema": { "type": "object", "properties": {} }
        }
    ])
}

fn call_tool(paths: &Paths, name: &str, args: &Value) -> Result<Value, String> {
    match name {
        "mhf_status" => Ok(tool_status(paths)),
        "mhf_server_control" => tool_server_control(paths, args),
        "mhf_run_selftest" => tool_run_selftest(paths),
        "mhf_db_query" => tool_db_query(paths, args),
        "mhf_config_get" => tool_config_get(paths, args),
        "mhf_config_set" => tool_config_set(paths, args),
        "mhf_quests_list" => Ok(tool_quests_list(paths, args)),
        "mhf_save_backup" => tool_save_backup(paths),
        other => Err(format!("Unknown tool: {other}")),
    }
}

fn run_mcp_stdio(paths: &Paths) {
    let stdin = io::stdin();
    let mut stdout = io::stdout();

    for line in stdin.lock().lines() {
        let Ok(line) = line else {
            break;
        };
        let trimmed = line.trim();
        if trimmed.is_empty() {
            continue;
        }
        let Ok(req) = serde_json::from_str::<Value>(trimmed) else {
            let err = json!({
                "jsonrpc": "2.0",
                "id": Value::Null,
                "error": { "code": -32700, "message": "Parse error" }
            });
            let _ = writeln!(stdout, "{err}");
            let _ = stdout.flush();
            continue;
        };

        let id = req.get("id").cloned();
        let method = req.get("method").and_then(|v| v.as_str()).unwrap_or("");
        let params = req.get("params").cloned().unwrap_or_else(|| json!({}));

        let Some(req_id) = id else {
            continue;
        };

        let resp = match method {
            "initialize" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": {
                    "protocolVersion": "2024-11-05",
                    "capabilities": { "tools": {} },
                    "serverInfo": {
                        "name": "mhf-mcp",
                        "version": env!("CARGO_PKG_VERSION")
                    }
                }
            }),
            "ping" => json!({ "jsonrpc": "2.0", "id": req_id, "result": {} }),
            "tools/list" => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "result": { "tools": tools_schema() }
            }),
            "tools/call" => {
                let name = params.get("name").and_then(|v| v.as_str()).unwrap_or("");
                let args = params.get("arguments").cloned().unwrap_or_else(|| json!({}));
                match call_tool(paths, name, &args) {
                    Ok(val) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "content": [{
                                "type": "text",
                                "text": serde_json::to_string_pretty(&val).unwrap_or_else(|_| val.to_string())
                            }]
                        }
                    }),
                    Err(msg) => json!({
                        "jsonrpc": "2.0",
                        "id": req_id,
                        "result": {
                            "isError": true,
                            "content": [{ "type": "text", "text": msg }]
                        }
                    }),
                }
            }
            _ => json!({
                "jsonrpc": "2.0",
                "id": req_id,
                "error": { "code": -32601, "message": format!("Method not found: {method}") }
            }),
        };

        let _ = writeln!(stdout, "{resp}");
        let _ = stdout.flush();
    }
}

fn main() {
    let paths = match Paths::resolve() {
        Ok(p) => p,
        Err(e) => {
            eprintln!("{e}");
            std::process::exit(1);
        }
    };

    if env::args().any(|a| a == "--selftest") {
        match tool_run_selftest(&paths) {
            Ok(report) => {
                println!(
                    "{}",
                    serde_json::to_string_pretty(&report).unwrap_or_else(|_| report.to_string())
                );
                let ok = report
                    .get("all_passed")
                    .and_then(|v| v.as_bool())
                    .unwrap_or(false);
                std::process::exit(if ok { 0 } else { 1 });
            }
            Err(e) => {
                eprintln!("Selftest error: {e}");
                std::process::exit(1);
            }
        }
    }

    run_mcp_stdio(&paths);
}
