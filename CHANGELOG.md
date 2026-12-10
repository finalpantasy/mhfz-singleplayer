# Changelog

## [0.4.0] - 2026-12-10
### Added
- **Dark-Theme GUI Launcher & Dual Shortcuts:** Redesigned `MHF-SinglePlayer.exe` with a sleek dark theme, instant mode switching, and two dedicated Desktop shortcuts (`Monster Hunter Frontier Z — Single-Player.lnk` and `Monster Hunter Frontier Z — Multiplayer.lnk`).
- **336/336 SQLite Query Audit:** Audited and fixed all 336 SQL queries in `erupe_inproc.dll` for full pure-Go SQLite (`save.db`) compatibility.

### Fixed
- **Windows D3D9 Crash Fix:** Set `d3d9_backend=` empty by default in `mhfz-fps.ini` so the 32-bit client uses Windows' native `d3d9.dll` instead of crashing (`0xC0000005`) on 32-bit DXVK, and cleaned up unused Win32 `GetStockObject` import.

## [0.3.0] - 2026-12-10
### Added
- **Zero Separate Server or Database Process:** Added embedded pure-Go SQLite (`modernc.org/sqlite` + `common/sqlitepg` -> `save.db`) and compiled Erupe as an in-process DLL (`erupe_inproc.dll`) loaded directly by `MHF-SinglePlayer.exe` (`zero postgres.exe`, `zero erupe-ce.exe`).
- **Play Mode Selector:** Switch anytime between **Single-Player (Offline, No Server)**, **Host Co-op Lobby (LAN / Friends, Same Save)**, and **Join Friend / Public Server** using the exact same `save.db`.
- **Custom Local Port `6769`:** Moved the local API/dashboard port from `8080` to `6769`.

## [0.2.0] - 2026-12-10
### Added
- Native Windows GUI Setup & Play Launcher (`MHF-SinglePlayer.exe`) with one-click **Download / Verify / Build Release**.
- True **Windowed Borderless Fullscreen** Win32 watcher (`src/borderless.rs`) for `mhf.exe` / `mhfi.exe`.
- **4K UHD (`3840x2160`)** & **DXVK Texture Scaling** presets (`Crisp 4K: 16x AF / -0.5 LOD`, `Ultra Sharp 4K: 16x AF / -1.0 LOD`, `Performance: 4x AF`, `Native`).
- **MHFZ Plus v1.5.3** integration (60–175+ FPS frame interpolation, DXVK backend, controller trigger fix, reduced input latency, Orbit Camera toggle).
- **Solo Multiplier** selector (`1x`, `2x + Extra Carve`, `5x + Extra Carve`).
- Native stdio **MCP Server** (`mhf-mcp.exe`) with 8 tools and `--selftest` CLI mode.
- Automated GitHub Actions release workflow (`.github/workflows/release.yml`).

## [0.1.0] - 2026-12-10
### Added
- Initial Rust single-player lifecycle wrapper (`MHF-SinglePlayer.exe`) and sanitized Erupe solo max-content configuration template.
