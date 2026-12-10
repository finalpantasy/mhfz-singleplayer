# MHFZ Single-Player Wrapper

All-in-one single-player launcher wrapper for **Monster Hunter Frontier Z (MHF-ZZ)** on Windows.

> **Legal Notice:** This repository contains **no Capcom code, binaries, or game assets**. It provides only the open-source Rust lifecycle wrapper and sanitized server configuration template.

## What It Does

- **Zero manual server setup:** Silently starts local PostgreSQL (`127.0.0.1:5432`) and `erupe-ce.exe` (`127.0.0.1:8080`) in the background (`CREATE_NO_WINDOW`).
- **Clean shutdown:** Waits until both the launcher and `mhf.exe` / `mhfi.exe` exit, then cleanly stops Erupe and PostgreSQL so nothing stays running.
- **Max-content solo config (`config/erupe-solo-max-content.example.json`):** Enables all 11 courses, Kaiji/Higanjima/NieR collab events, Hunting Road, Raviente, Sky Corridor, Diva Defense, MezFes, and English default language.
- **High frame rate & translation ready:** Designed to pair with [MHFZ Plus](https://github.com/Sushii-dev/mhfz-plus) (60–175+ FPS D3D9/DXVK frame interpolation) and [mhf-outpost](https://github.com/Mogapedia/mhf-outpost) + [MHFrontier-Translation](https://github.com/Mogapedia/MHFrontier-Translation).

## Expected Folder Layout

Place `MHF-SinglePlayer.exe` in the root folder alongside:

```text
MHF/
├── MHF-SinglePlayer.exe
├── postgres/pgsql/bin/pg_ctl.exe & postgres/data/
├── server/erupe-ce.exe, config.json, bin/
├── client/mhf.exe, d3d9.dll, mhfz-fps.ini, dxvk/
└── launcher/PFiles/MHF Launcher/mhf-launcher-app.exe
```

## Build

```powershell
cargo build --release
```

Run `MHF-SinglePlayer.exe --test-backend` to verify PostgreSQL and Erupe start and respond with HTTP 200, then shut down cleanly.

## Credits

- [Mezeporta/Erupe](https://github.com/Mezeporta/Erupe) — Open-source server emulator
- [Sushii-dev/mhfz-plus](https://github.com/Sushii-dev/mhfz-plus) — High frame rate (60–175+ FPS) D3D9 interpolation
- [Mogapedia/mhf-outpost](https://github.com/Mogapedia/mhf-outpost) — Modern launcher
- [Mogapedia/MHFrontier-Translation](https://github.com/Mogapedia/MHFrontier-Translation) — Community English translation
- [Malckyor/MHF-Z-Custom-Quests](https://github.com/Malckyor/MHF-Z-Custom-Quests) — Community custom quests
