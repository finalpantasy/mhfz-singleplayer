<p align="center">
  <img src="assets/banner.png" alt="MHFZ Single-Player Hero Banner" width="100%">
</p>

<h1 align="center">Monster Hunter Frontier Z — Single-Player</h1>

<p align="center">
  <strong>One-click solo Monster Hunter Frontier Z (2007–2019 + Custom Content) on Windows.<br>
  Zero manual server setup · 60–175+ FPS · 4K + Texture Scaling · Windowed Borderless Fullscreen · MCP Bridge</strong>
</p>

<p align="center">
  <a href="https://github.com/finalpantasy/mhfz-singleplayer/releases/latest">
    <img src="https://img.shields.io/github/v/release/finalpantasy/mhfz-singleplayer?style=for-the-badge&color=d97706&label=Release" alt="Release">
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-0ea5e9?style=for-the-badge&logo=windows" alt="Windows x64">
  <img src="https://img.shields.io/badge/Built%20With-Rust-ea580c?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/github/license/finalpantasy/mhfz-singleplayer?style=for-the-badge&color=16a34a" alt="MIT License">
  <a href="https://ko-fi.com/finalpantasy">
    <img src="https://img.shields.io/badge/Support-Ko--fi-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi">
  </a>
</p>

---

> **Legal Notice:** This repository and its releases contain **no Capcom code, binaries, or copyrighted game assets**. It provides only the open-source Rust GUI launcher/auto-installer, Win32 borderless fullscreen manager, MCP bridge server, and sanitized server configuration template.

---

## ✨ Features

| Feature | What You Get |
|---|---|
| **Zero Manual Server Setup** | Silently starts local PostgreSQL (`127.0.0.1:5432`) and Erupe v9.4.1 (`127.0.0.1:8080`) with `CREATE_NO_WINDOW`, then shuts both down cleanly when you close the game. |
| **One-Click Release Builder** | Click **Download / Verify / Build Release** in the GUI to automatically download, extract, and initialize Erupe, 2007–2019 quest/event binaries, PostgreSQL 16.8, MHFZ Plus, `mhf-outpost`, and the MHF-ZZ client. |
| **60–175+ FPS Interpolation** | Integrates [MHFZ Plus](https://github.com/Sushii-dev/mhfz-plus) + DXVK (`d3d9.dll`) so game logic stays at its native 30 ticks/sec while visuals render smoothly up to your monitor's refresh rate. |
| **4K & Texture Scaling** | Native `3840x2160` (`mhf.ini`) + DXVK texture filtering presets (`Crisp 4K: 16x AF / -0.5 LOD`, `Ultra Sharp 4K: 16x AF / -1.0 LOD`, `Performance: 4x AF`, `Native`) in `dxvk.conf`. |
| **Windowed Borderless Fullscreen** | Live Win32 window-chrome stripper (`src/borderless.rs`) snaps `mhf.exe` borderless to `(0, 0, screen_w, screen_h)`. |
| **2007–2019 + Custom Content** | Preconfigured for all 11 server courses, Hunting Road, Raviente, Sky Corridor, Diva Defense, MezFes, Kaiji/Higanjima/NieR collabs, custom quests, and `1x` / `2x` / `5x` solo multipliers. |
| **Native MCP Bridge (`mhf-mcp.exe`)** | 8 JSON-RPC 2.0 stdio tools for AI agents + `--selftest` automated bug-test CLI. |

---

## 📸 Screenshots & Step-by-Step Setup

### 1. Double-click `MHF-SinglePlayer.exe` (Setup & Graphics Launcher)

<p align="center">
  <img src="assets/screenshot-launcher.png" alt="MHF-SinglePlayer GUI Launcher" width="520">
</p>

1. Download **`MHFZ-SinglePlayer-v0.2.0-windows-x64.zip`** from the [Latest Release](https://github.com/finalpantasy/mhfz-singleplayer/releases/latest) and extract it to a folder with ~20 GB free (e.g., `C:\Games\MHF` or `F:\Games\MHF`).
2. Run **`MHF-SinglePlayer.exe`**.
   - **First time on a fresh PC:** Click **Download / Verify / Build Release** to automatically download and initialize all required components.
   - Choose your **Resolution** (`3840x2160 4K UHD`, `2560x1440`, `1920x1080`), **Window Mode** (**Windowed Borderless Fullscreen**), **4K Texture Scale**, **FPS Cap**, **Solo Multiplier**, and **Orbit Camera**.
3. Click **Play MHFZ (Single-Player)**. Our window hides itself, starts the local database and Erupe server invisibly, and opens **mhf-outpost**.

### 2. Sign In & Launch (`mhf-outpost`)

<p align="center">
  <img src="assets/screenshot-outpost.png" alt="mhf-outpost Launcher" width="720">
</p>

1. **First time only:** Point `mhf-outpost` to `http://127.0.0.1:8080`, select your `client\` folder, and click **Translate** to apply the community English patch.
2. Enter **any username and password** to auto-create your local save, pick your hunter, and click **Play**.
3. `MHF-SinglePlayer.exe` automatically snaps the game into **Windowed Borderless Fullscreen** and shuts down the hidden server & database the moment you exit the game.

---

## ⚙️ How It Works

```mermaid
flowchart LR
    A["Desktop Shortcut / MHF-SinglePlayer.exe"] --> B["Apply 4K, DXVK, FPS & Solo Config"]
    B --> C["Start Hidden PostgreSQL :5432 & Erupe :8080"]
    C --> D["Launch mhf-outpost"]
    D --> E["Boot mhf.exe (MHFZ Plus 60-175+ FPS + Borderless Watcher)"]
    E -->|Game Exits| F["Cleanly Stop Erupe & PostgreSQL"]
```

<details>
<summary><strong>In-Game Hotkeys & CLI Flags</strong></summary>

### MHFZ Plus Hotkeys
- `Insert` — Toggle FPS counter / frame-time graph
- `Pause` — Toggle 60+ FPS interpolation on/off
- `Ctrl + Shift + C` — Toggle Orbit Camera
- `Delete` — Save a 1-second diagnostic clip

### CLI Flags (`MHF-SinglePlayer.exe`)
- `--play` — Skip the settings GUI and launch straight into `mhf-outpost` (ideal for daily play shortcuts)
- `--install` — Non-interactive download, extract, and initialize of all release components
- `--verify-release` — Verify all 11 required components exist on disk
- `--test-backend` — Boot PostgreSQL + Erupe, verify HTTP `200` on `:8080`, and shut down cleanly

</details>

---

## 🤖 MCP Bridge & Dev Tools (`mhf-mcp.exe`)

Run `mhf-mcp.exe --selftest` from a terminal for a full automated check of files, 4K/borderless config, 12 TCP ports, HTTP endpoints, auth roundtrip, DB cleanup, and server logs — or connect `mhf-mcp.exe` as a stdio MCP server:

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

| Tool | Purpose |
|---|---|
| `mhf_status` | Live status of Postgres, Erupe API/Sign/Entrance/Channels, processes, and FPS log tail |
| `mhf_server_control` | `start`, `stop`, `restart`, or `logs` for PostgreSQL & Erupe |
| `mhf_run_selftest` | Run full end-to-end automated bug-test suite |
| `mhf_db_query` | Run read-only SQL (`SELECT`, `WITH`, `EXPLAIN`, `\dt`) against `erupe` |
| `mhf_config_get` | Read `server` (`config.json`), `fps` (`mhfz-fps.ini`), `display` (`mhf.ini`), or `dxvk` (`dxvk.conf`) |
| `mhf_config_set` | Safely update `server`, `fps`, `display`, or `dxvk` (creates `.bak` backup first) |
| `mhf_quests_list` | Count and search installed quests, events, custom quests, and scenarios |
| `mhf_save_backup` | Create a timestamped `pg_dump` SQL backup of `erupe` and list backups |

---

## ☕ Support

If this saved you hours of server setup and got you hunting at 60+ FPS in 4K:

<p>
  <a href="https://ko-fi.com/finalpantasy">
    <img src="https://img.shields.io/badge/Buy%20Me%20a%20Coffee-ko--fi.com%2Ffinalpantasy-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi">
  </a>
</p>

## 🙏 Credits

- [Mezeporta/Erupe](https://github.com/Mezeporta/Erupe) — Open-source server emulator
- [Sushii-dev/mhfz-plus](https://github.com/Sushii-dev/mhfz-plus) — High frame rate (60–175+ FPS) D3D9 interpolation
- [Mogapedia/mhf-outpost](https://github.com/Mogapedia/mhf-outpost) — Modern launcher
- [Mogapedia/MHFrontier-Translation](https://github.com/Mogapedia/MHFrontier-Translation) — Community English translation
- [Malckyor/MHF-Z-Custom-Quests](https://github.com/Malckyor/MHF-Z-Custom-Quests) — Community custom quests
