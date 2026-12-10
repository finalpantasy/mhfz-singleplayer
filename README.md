# MHFZ Single-Player Launcher, Auto-Builder & MCP Bridge

All-in-one single-player GUI launcher, auto-downloader/release builder, Windowed Borderless Fullscreen + 4K texture scaling configurator, automated self-test suite, and native **MCP (Model Context Protocol)** server for **Monster Hunter Frontier Z (MHF-ZZ)** on Windows.

> **Legal Notice:** This repository contains **no Capcom code, binaries, or game assets**. It provides only the open-source Rust launcher/installer, Win32 borderless fullscreen manager, MCP bridge server, and sanitized server configuration template.

## Binaries Included

1. **`MHF-SinglePlayer.exe`** — Native Windows GUI Setup & Play Launcher:
   - **Resolution & Windowed Borderless Fullscreen:** `3840x2160 (4K UHD)`, `2560x1440`, `1920x1080`, with a live Win32 borderless fullscreen watcher (`src/borderless.rs`) that strips window chrome and snaps `mhf.exe` / `mhfi.exe` cleanly to `(0, 0, screen_w, screen_h)`.
   - **4K Texture Scaling & DXVK Tuning:** Presets (`Crisp 4K: 16x AF / -0.5 LOD`, `Ultra Sharp 4K: 16x AF / -1.0 LOD`, `Performance: 4x AF`, `Native`) written to `client/dxvk.conf`.
   - **60–175+ FPS & QoL:** Configures **MHFZ Plus** (`d3d9.dll` + `mhfz-fps.ini`) for monitor refresh rate or fixed FPS cap + Orbit Camera (`Ctrl+Shift+C`).
   - **Solo Multiplier:** `1x`, `2x + Extra Carve`, or `5x + Extra Carve` in `server/config.json`.
   - **Download / Verify / Build Release:** Checks all 12 required components and automatically downloads/extracts any missing pieces (`Erupe v9.4.1`, quest/scenario binaries, `MHFZ Plus v1.5.3`, `PostgreSQL 16.8`, `MHF-ZZ` client).
   - **Zero-trace lifecycle:** Silently starts PostgreSQL (`127.0.0.1:5432`) and `erupe-ce.exe` (`127.0.0.1:8080`) with `CREATE_NO_WINDOW`, and shuts both down cleanly when the game exits.
   - **CLI flags:** `--verify-release`, `--install`, `--test-backend`, `--play`.
2. **`mhf-mcp.exe`** — Native stdio MCP server (`2024-11-05`) and CLI self-test runner (`--selftest`).

## MCP Tools (`mhf-mcp.exe`)

| Tool | Purpose |
|---|---|
| `mhf_status` | Live status of Postgres, Erupe API/Sign/Entrance/Channels, processes, and FPS log tail |
| `mhf_server_control` | `start`, `stop`, `restart`, or `logs` for PostgreSQL & Erupe |
| `mhf_run_selftest` | Run full end-to-end automated bug-test suite (files, 4K/borderless config, 12 ports, HTTP endpoints, auth roundtrip, DB cleanup, logs) |
| `mhf_db_query` | Run read-only SQL (`SELECT`, `WITH`, `EXPLAIN`, `\dt`) against `erupe` |
| `mhf_config_get` | Read `server` (`config.json`), `fps` (`mhfz-fps.ini`), `display` (`mhf.ini`), or `dxvk` (`dxvk.conf`) |
| `mhf_config_set` | Safely update `server`, `fps`, `display`, or `dxvk` (creates `.bak` backup first) |
| `mhf_quests_list` | Count and search installed quests, events, custom quests, and scenarios |
| `mhf_save_backup` | Create a timestamped `pg_dump` SQL backup of `erupe` and list backups |

## MCP Client Config

```json
{
  "mcpServers": {
    "mhf-singleplayer": {
      "command": "F:\\Games\\MHF\\mhf-mcp.exe",
      "args": []
    }
  }
}
```

## Build

```powershell
cargo build --release
```

## Credits

- [Mezeporta/Erupe](https://github.com/Mezeporta/Erupe) — Open-source server emulator
- [Sushii-dev/mhfz-plus](https://github.com/Sushii-dev/mhfz-plus) — High frame rate (60–175+ FPS) D3D9 interpolation
- [Mogapedia/mhf-outpost](https://github.com/Mogapedia/mhf-outpost) — Modern launcher
- [Mogapedia/MHFrontier-Translation](https://github.com/Mogapedia/MHFrontier-Translation) — Community English translation
- [Malckyor/MHF-Z-Custom-Quests](https://github.com/Malckyor/MHF-Z-Custom-Quests) — Community custom quests
