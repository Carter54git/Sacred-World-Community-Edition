![Sacred World Community Edition launcher](docs/launcher.png)

# Sacred · World Community Edition

[Windows alpha](https://github.com/Carter54git/Sacred-World-Community-Edition/releases/latest) · [Contribute](CONTRIBUTING.md) · [Report a bug](https://github.com/Carter54git/Sacred-World-Community-Edition/issues/new/choose) · [Community](https://t.me/doszonemp/47267) · [Русский](README.ru.md)

An unofficial community port of [OpenSacred](https://github.com/zarcsis/OpenSacred) running locally in Chrome with WebAssembly and WebGL 2. Single-player campaign, browser saves, eight character slots and basic settings are available. [Experimental co-op](party/README.md) supports 2–4 players. The host saves the world and each player saves their character locally. Quests, enemies and loot can diverge between clients. We welcome help with co-op design, performance, testing and localization.

## Play

1. Extract the Windows x64 release ZIP. Bring your own Sacred Gold 2.28 installation. No game assets are included.
2. Install Python 3.11+ on PATH and FFmpeg with libopus and libsvtav1. You can also put ffmpeg.exe beside the converter. Allow at least 11 GiB for conversion.
3. Run Prepare.cmd and select the directory containing Sacred.exe. Alternatively place compatible converted ZIPs directly in conversion/assets.
4. Run Start.cmd and leave the local server open. Open http://127.0.0.1:8765/ in Chrome with hardware acceleration enabled. Choose **EN** in the launcher and click **Play**. In-game text depends on your installation.

## Saves and characters

Press **F9** to save and **F8** to load. Save before returning to the launcher with **Alt+L**.

- **Saved Games** manages campaign saves (.sav). Copy a hero to a free character slot to start another campaign with that hero.
- **Characters** manages exported heroes (.ron). There are eight slots.
- **Settings** controls volume, fullscreen and background loading.

Use the same browser profile, hostname and port each time. Export backups before clearing site data.

This is an alpha with known stalls in busy areas. See the [upstream project](UPSTREAM.md), [licenses](LICENSE-MIT), [Apache terms](LICENSE-APACHE) and [third-party notices](THIRD-PARTY-NOTICES.md). Sacred and its assets belong to their respective owners.

Vampiress artwork in the launcher screenshot © Anna Ignatieva, magnetica.ru, 2004.
