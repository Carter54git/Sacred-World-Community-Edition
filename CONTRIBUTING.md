# Contributing

[Русский](CONTRIBUTING.ru.md)

[Open an issue](https://github.com/Carter54git/Sacred-World-Community-Edition/issues/new/choose) in English or Russian. Describe one result someone else can verify. Good first contributions include testing a save with another hero class, improving a launcher translation or comparing frame times on the same route across two builds.

## Project layout

- web/index.html and web/launcher.js implement the launcher.
- web/vault.js connects IndexedDB to WebAssembly.
- web/game.html, web/sparse.js and web/prefetch.js start the game and load archives.
- crates/opensacred-game contains gameplay systems and saves.
- crates/opensacred-data/src/archive handles browser file access.
- crates/opensacred-convert converts a local Sacred installation.

## Local build on Windows

Use a matching WebGL 2 build for UI work. Older WebGPU binaries are incompatible with this launcher. Copy its web/staged directory into the checkout for the current game binary. Put your converted ZIPs in conversion/assets. Run `python web/serve.py conversion/assets` from the repository root. Visit http://127.0.0.1:8765/ in Chrome.

For engine work install the MSVC C++ build tools and Windows SDK, Python, CMake, Rust via rustup, and emsdk with its sysroot populated. Install wasm-bindgen-cli on PATH. In PowerShell run

```powershell
rustup toolchain install 1.100.1
rustup target add wasm32-unknown-unknown --toolchain 1.100.1
cargo +1.100.1 install wasm-bindgen-cli --version 0.2.130 --locked
./web/release.ps1 -Sdk C:/dev/emsdk
cargo +1.100.1 build --locked --release -p opensacred-convert
```

The WebAssembly build uses the Emscripten sysroot for native dependencies and emits wasm-bindgen output into web/staged. See [upstream notes](UPSTREAM.md) for native dependencies. Verify the UI with the release binary and test any engine change in an actual browser.

## Pull requests

Include reproduction steps, browser and GPU, and the before/after result. For save changes, test save → refresh → load, export → import and an occupied character slot. For a multiplayer proposal, describe authority, disconnects and how to reproduce divergence with two clients.

Do not submit game files, converted resources, personal saves, credentials or generated build directories. Keep upstream attribution and third-party notices. By contributing code you agree to license it under MIT or Apache-2.0.

## WebGL 2

Use the release script above. It runs `web/gl_bevy.py` to prepare a local Bevy 0.20.1 override in `webgl-deps`. GLES cannot create the alternate sRGB view that Bevy requests for the main framebuffer. The override leaves the default view and final color pass intact. Cargo's registry and desktop build remain unchanged.

On WebGL 2 the renderer stores shader tables in integer textures, packs four terrain sheets per array slice and samples the original shadow mask. It skips the separate depth prepass and depth copies. Check overlapping characters, transparent effects and shadow edges when changing the shaders.
