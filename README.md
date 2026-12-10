<p align="center">
  <img src="assets/banner.png" alt="MHFZ Single-Player Hero Banner" width="100%">
</p>

<h1 align="center">Monster Hunter Frontier Z — Single-Player &amp; Co-op</h1>

<p align="center">
  <strong>One-click solo &amp; co-op Monster Hunter Frontier Z (2007–2019 + Custom Content) on Windows.<br>
  Zero separate server or database process · 60–175+ FPS · 4K + Texture Scaling · Windowed Borderless Fullscreen · MCP Bridge</strong>
</p>

<p align="center">
  <a href="https://github.com/finalpantasy/mhfz-singleplayer/releases/latest">
    <img src="https://img.shields.io/github/v/release/finalpantasy/mhfz-singleplayer?style=for-the-badge&color=d97706&label=Release" alt="Release">
  </a>
  <img src="https://img.shields.io/badge/Platform-Windows%20x64-0ea5e9?style=for-the-badge&logo=windows" alt="Windows x64">
  <img src="https://img.shields.io/badge/Built%20With-Rust%20%2B%20Go%20%2B%20SQLite-ea580c?style=for-the-badge&logo=rust" alt="Rust">
  <img src="https://img.shields.io/github/license/finalpantasy/mhfz-singleplayer?style=for-the-badge&color=16a34a" alt="MIT License">
  <a href="https://ko-fi.com/finalpantasy">
    <img src="https://img.shields.io/badge/Support-Ko--fi-ff5e5b?style=for-the-badge&logo=ko-fi&logoColor=white" alt="Support on Ko-fi">
  </a>
</p>

---

> **Legal Notice:** This repository and its releases contain **no Capcom code, binaries, or copyrighted game assets**. It provides only the open-source Rust GUI launcher/auto-installer, Win32 borderless fullscreen manager, in-process engine bridge, MCP server, and sanitized configuration template.

---

## ✨ Features

| Feature | What You Get |
|---|---|
| **Zero Separate Server or Database** | `MHF-SinglePlayer.exe` loads `erupe_inproc.dll` + embedded pure-Go SQLite (`save.db`) **in-process** — zero `postgres.exe`, zero `erupe-ce.exe`, zero terminal windows. |
| **Solo &amp; Co-op Using the Same Save** | Switch **Play Mode** between **Single-Player**, **Host Co-op Lobby (LAN / Friends)**, and **Join Friend / Public Server** without losing or migrating your `save.db` hunter. |
| **One-Click Release Builder** | Click **Download / Verify / Build Release** in the GUI to automatically download, extract, and configure all required components. |
| **60–175+ FPS Interpolation** | Integrates [MHFZ Plus](https://github.com/Sushii-dev/mhfz-plus) + DXVK (`d3d9.dll`) so game logic stays at its native 30 ticks/sec while visuals render smoothly up to your monitor's refresh rate. |
| **4K &amp; Texture Scaling** | Native `3840x2160` (`mhf.ini`) + DXVK texture filtering presets (`Crisp 4K: 16x AF / -0.5 LOD`, `Ultra Sharp 4K: 16x AF / -1.0 LOD`, `Performance: 4x AF`, `Native`) in `dxvk.conf`. |
| **Windowed Borderless Fullscreen** | Live Win32 window-chrome stripper (`src/borderless.rs`) snaps `mhf.exe` borderless to `(0, 0, screen_w, screen_h)`. |
| **2007–2019 + Custom Content** | Preconfigured for all 11 server courses, Hunting Road, Raviente, Sky Corridor, Diva Defense, MezFes, Kaiji/Higanjima/NieR collabs, custom quests, and `1x` / `2x` / `5x` solo multipliers. |
| **Native MCP Bridge (`mhf-mcp.exe`)** | 8 JSON-RPC 2.0 stdio tools for AI agents + `--selftest` automated bug-test CLI. |

---

## 📸 Screenshots &amp; Step-by-Step Setup

### 1. Double-click `MHF-SinglePlayer.exe` (Setup &amp; Graphics Launcher)

<p align="center">
  <img src="assets/screenshot-launcher.png" alt="MHF-SinglePlayer GUI Launcher" width="520">
</p>

1. Download **`MHFZ-SinglePlayer-v0.3.0-windows-x64.zip`** and **`erupe_inproc.dll`** from the [Latest Release](https://github.com/finalpantasy/mhfz-singleplayer/releases/latest) and extract them into a folder with ~20 GB free (e.g., `C:\Games\MHF` or `F:\Games\MHF`).
2. Run **`MHF-SinglePlayer.exe`**.
   - **First time on a fresh PC:** Click **Download / Verify / Build Release** to automatically download and set up all required files.
   - Pick **Play Mode**, **Resolution** (`3840x2160 4K UHD`, `2560x1440`, `1920x1080`), **Window Mode** (**Windowed Borderless Fullscreen**), **4K Texture Scale**, **FPS Cap**, **Solo Multiplier**, and **Orbit Camera**.
3. Click **Play MHFZ**. Our window hides itself, starts the in-process engine + `save.db`, and opens **mhf-outpost**.

### 2. Sign In &amp; Launch (`mhf-outpost`)

<p align="center">
  <img src="assets/screenshot-outpost.png" alt="mhf-outpost Launcher" width="720">
</p>

1. **First time only:** Point `mhf-outpost` to `http://127.0.0.1:6769`, select your `client\` folder, and click **Translate** to apply the community English patch.
2. Enter **any username and password** to auto-create your local save, pick your hunter, and click **Play**.
3. `MHF-SinglePlayer.exe` automatically snaps the game into **Windowed Borderless Fullscreen** and unloads the in-process engine cleanly the moment you exit the game.

---

## 🤝 Co-op &amp; Playing with Friends (How Lobbies Work)

Monster Hunter Frontier uses a **Lobby / Town** system (Mezeporta Plaza / Guild Halls) where up to 4 hunters join the same quest board:

- **Host with your exact same single-player save:**
  1. Switch **Play Mode** to **Host Co-op Lobby (LAN / Friends, Same Save)** and click **Play MHFZ**. Your `save.db` hunter, gear, and progress are all right there.
  2. Share your LAN IP — or for online friends without router port-forwarding, use a free virtual LAN like **Tailscale**, **ZeroTier**, or **Radmin VPN** and share your virtual LAN IP.
  3. Friends select **Join Friend / Public Server** in `MHF-SinglePlayer.exe`, enter `http://<Host-IP>:6769` in `mhf-outpost`, and meet you in the same World/Land in Mezeporta!
- **Public Servers &amp; Mod Compatibility:**
  - Mod-friendly servers (such as **MezeLounge**) work with MHFZ Plus 60+ FPS.
  - **Warning:** Do **not** join strict anti-cheat servers (such as **Rain**) with client DLL mods (`d3d9.dll` / MHFZ Plus) enabled without checking their staff rules first.
- **Transferring a Character to Another Server:** Use `server/saveutil.exe` or `mhf-outpost`'s character export/import tools to move a hunter between servers.

---

## ⚙️ How It Works

```mermaid
flowchart LR
    A["Desktop Shortcut / MHF-SinglePlayer.exe"] --> B["Apply 4K, DXVK, FPS & Solo Config"]
    B --> C["Load erupe_inproc.dll + save.db In-Process (:6769)"]
    C --> D["Launch mhf-outpost"]
    D --> E["Boot mhf.exe (MHFZ Plus 60-175+ FPS + Borderless Watcher)"]
    E -->|Game Exits| F["Unload erupe_inproc.dll & Close save.db"]
```

<details>
<summary><strong>In-Game Hotkeys &amp; CLI Flags</strong></summary>

### MHFZ Plus Hotkeys
- `Insert` — Toggle FPS counter / frame-time graph
- `Pause` — Toggle 60+ FPS interpolation on/off
- `Ctrl + Shift + C` — Toggle Orbit Camera
- `Delete` — Save a 1-second diagnostic clip

### CLI Flags (`MHF-SinglePlayer.exe`)
- `--play` — Skip the settings GUI and launch straight into `mhf-outpost` (ideal for daily play shortcuts)
- `--install` — Non-interactive download, extract, and initialize of all release components
- `--verify-release` — Verify all required components exist on disk
- `--test-backend` — Load `erupe_inproc.dll` in-process, verify HTTP `200` on `127.0.0.1:6769` with zero external server processes, and shut down cleanly

</details>

---

## 🤖 MCP Bridge &amp; Dev Tools (`mhf-mcp.exe`)

Run `mhf-mcp.exe --selftest` from a terminal for a full automated check of files, 4K/borderless config, TCP ports, HTTP endpoints, auth roundtrip, and logs — or connect `mhf-mcp.exe` as a stdio MCP server:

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
| `mhf_status` | Live status of `save.db`, Erupe API/Sign/Entrance/Channels, processes, and FPS log tail |
| `mhf_server_control` | `start`, `stop`, `restart`, or `logs` |
| `mhf_run_selftest` | Run full end-to-end automated bug-test suite |
| `mhf_db_query` | Run read-only SQL against `erupe` (when using PostgreSQL mode) |
| `mhf_config_get` | Read `server` (`config.json`), `fps` (`mhfz-fps.ini`), `display` (`mhf.ini`), or `dxvk` (`dxvk.conf`) |
| `mhf_config_set` | Safely update `server`, `fps`, `display`, or `dxvk` (creates `.bak` backup first) |
| `mhf_quests_list` | Count and search installed quests, events, custom quests, and scenarios |
| `mhf_save_backup` | Copy `save.db` (or `pg_dump` in PG mode) to `backups/saves/` and list backups |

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
