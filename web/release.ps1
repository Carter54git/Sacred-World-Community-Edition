param(
    [string]$Sdk = "$PSScriptRoot/../../emsdk",
    [string]$Data = "$PSScriptRoot/..",
    [switch]$CheckOnly
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/..").Path
$Data = (Resolve-Path $Data).Path

$env:RUSTUP_TOOLCHAIN = "1.100.1"
$env:CARGO_TARGET_DIR = if ($CheckOnly) { "$Data/engine-target" } else { "$Data/web-target" }
$env:CARGO_BUILD_JOBS = "4"
$llvm = (Resolve-Path "$Sdk/upstream/bin").Path
$sys = (Resolve-Path "$Sdk/upstream/emscripten/cache/sysroot").Path.Replace('\','/')
$env:Path = "$llvm;$env:Path"
$env:CC_wasm32_unknown_unknown = "$llvm/clang.exe"
$env:CXX_wasm32_unknown_unknown = "$llvm/clang++.exe"
$env:AR_wasm32_unknown_unknown = "$llvm/llvm-ar.exe"
$env:CFLAGS_wasm32_unknown_unknown = "--sysroot=$sys"
$env:CXXFLAGS_wasm32_unknown_unknown = "--sysroot=$sys -isystem $sys/include/c++/v1"
Push-Location $root
try {
    python web/gl_bevy.py "$Data"
    if ($LASTEXITCODE) {throw "WebGL compatibility setup failed"}
    $override = "$Data/webgl-deps/config.toml"
    if ($CheckOnly) {
        cargo --config "$override" check --locked -p opensacred-game --target wasm32-unknown-unknown
        if ($LASTEXITCODE) {throw "cargo check failed"}
        return
    }
    $lib = "$sys/lib/wasm32-emscripten"
    $bindgen = (Get-Command wasm-bindgen.exe -ErrorAction Stop).Source
    $compat="$env:CARGO_TARGET_DIR/compat"
    New-Item -ItemType Directory -Force $compat | Out-Null
    Copy-Item "$lib/libc++-noexcept.a" "$compat/libstdc++.a" -Force
    & "$llvm/clang.exe" --target=wasm32-unknown-unknown "--sysroot=$sys" -fno-builtin -O2 -c web/memory.c -o "$compat/memory.o"
    if ($LASTEXITCODE) {throw "C build failed"}
    cargo --config "$override" --config web/speed.toml rustc --release -p opensacred-game --target wasm32-unknown-unknown --bin opensacred-game -- -L "native=$lib" -L "native=$env:CARGO_TARGET_DIR/compat" -l static=c++-noexcept -l static=c++abi-noexcept -l static=c -C "link-arg=$compat/memory.o" -C link-arg=--error-limit=0 -C "link-arg=--allow-undefined-file=$PWD/web/imports.txt" -C link-arg=--stack-first -C link-arg=-zstack-size=16777216
    if ($LASTEXITCODE) {throw "Rust build failed"}
    python web/bindings.py "$env:CARGO_TARGET_DIR/wasm32-unknown-unknown/release/opensacred-game.wasm" "$env:CARGO_TARGET_DIR/game.wasm"
    if ($LASTEXITCODE) {throw "CPAL metadata failed"}
    & $bindgen --target web --out-dir web/staged --out-name opensacred_game "$env:CARGO_TARGET_DIR/game.wasm"
    if ($LASTEXITCODE) {throw "wasm-bindgen failed"}
    python web/runtime.py staged
    if ($LASTEXITCODE) {throw "WASM memory bridge failed"}
} finally {
    Pop-Location
}


