# Playing OpenSacred

## Summary

* OpenSacred needs your own copy of Sacred Gold 2.28 in English, GOG's or Steam's, and holds none of its files.
* The releases carry a build for Windows 11 x64.
  On Linux x86-64 and on a Mac with Apple silicon a build from source runs too, unofficially until M8 (§4, §5).
* It is a version before 1.0 (§2).

## 1. Playing a release

Each release on the [Releases](https://github.com/zarcsis/OpenSacred/releases) page carries `OpenSacred-vX.Y.Z-windows-x64.7z`: unpack it into a folder of its own and run `opensacred-game.exe`.
At its first start the game finds your GOG or Steam installation of Sacred Gold 2.28 (English), or asks for its folder, and makes its assets from it once.
That takes some minutes and 11 GB of free disk space for its time; the assets stay in `%LOCALAPPDATA%\OpenSacred\assets`.
The archive holds no file of the game; its `README.txt` says the rest.

## 2. Before you play

- It is a version before 1.0: both campaigns play through to their ends in driven runs, the maintainer's own play-through is still ahead, and you will meet bugs; [report them](../CONTRIBUTING.md).
- It takes Sacred Gold 2.28 in English, GOG's or Steam's: the converter refuses other languages and versions.
  The converter checks the installation against the embedded SHA-256 manifests, `docs/manifest-gog-2.28.txt`, and `docs/manifest-steam-2.28.txt` for the four files in which the Steam release differs.
- The release archive runs on Windows 11 x64; the gamepad comes after version 1.0.
- The original's saves are not loaded.
- Multiplayer comes after version 1.0; until then there is no networking.
- Where the game departs from the original on purpose is listed in `docs/decisions/`.
- What is still missing is in the [issues](https://github.com/zarcsis/OpenSacred/issues); the plan is `PLAN.md` (§9, §10) and the [milestones](https://github.com/zarcsis/OpenSacred/milestones).

## 3. The keys

`docs/12-game-reference.md` lists the game's keys, its command line and its commands; it is generated from the code.
In the game, H lists the keys, and `controls.toml` beside the settings moves any of them.

## 4. Playing on Linux

Linux is unofficial until M8 brings it: the releases carry the Windows build alone, and CI builds and tests the game on Linux but nobody plays it there before version 1.0, so [reports](../CONTRIBUTING.md) are welcome.

Use an X11 or XWayland desktop and a Vulkan driver for your GPU.
Building requires [rustup](https://rustup.rs/), a C/C++ toolchain, CMake, pkg-config and the ALSA and libudev development files.
Install FFmpeg with the SVT-AV1 and Opus encoders for the conversion.
On CachyOS and Arch these build and media dependencies are available as `base-devel cmake pkgconf alsa-lib systemd ffmpeg`.

From the repository root, build both programs into the same directory and start the native game:

```sh
cargo build --locked --release -p opensacred-convert -p opensacred-game --features opensacred-game/packaged
./target/release/opensacred-game
```

At first launch, OpenSacred checks Steam's libraries, the native, Flatpak and Snap ones.
For a GOG copy or a moved installation, choose the folder containing `Sacred.exe` in the desktop folder picker.
To prepare the assets from a terminal before opening the game, run `./target/release/opensacred-convert install --game-dir "/path/to/Sacred Gold"`.
Both paths use the same assets under `$XDG_DATA_HOME/OpenSacred/assets` (default `~/.local/share/OpenSacred/assets`).
Allow 11 GiB free there for conversion.

## 5. Playing on macOS

macOS on Apple silicon is unofficial until M8 brings it: the releases carry no Mac build and CI builds none.
A player's build from source played natively on an Apple M1 Max under macOS 27.0 ([#3937](https://github.com/zarcsis/OpenSacred/discussions/3937)), so [reports](../CONTRIBUTING.md) are welcome.
Intel Macs are not a target.

Building requires [rustup](https://rustup.rs/), Apple's command line tools (`xcode-select --install`) and CMake; install FFmpeg with the SVT-AV1 and Opus encoders for the conversion.
Build both programs with the same `cargo build` command as on Linux (§4).
The game's first start does not yet find an installation on a Mac or ask for its folder ([#3953](https://github.com/zarcsis/OpenSacred/issues/3953), [#3955](https://github.com/zarcsis/OpenSacred/issues/3955)), so make the assets from a terminal first, then start the game:

```sh
./target/release/opensacred-convert install --game-dir "/path/to/Sacred Gold"
./target/release/opensacred-game
```

The assets go to `~/.local/share/OpenSacred/assets` until the system's directories under `~/Library` come ([#3954](https://github.com/zarcsis/OpenSacred/issues/3954)); allow 11 GiB free there for conversion.

## 6. Your converted assets

The converted assets are made from your copy of the game.
Keep them for yourself: do not publish or share them (`docs/08-risks-legal.md`).
