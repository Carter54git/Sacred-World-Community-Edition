param(
    [string]$Sdk = "$PSScriptRoot/../../emsdk",
    [string]$Data = "$PSScriptRoot/..",
    [switch]$CheckOnly,
    [switch]$Optimize,
    # The build for the browsers without WebGPU, into web/staged-gl.
    [switch]$WebGL
)
$ErrorActionPreference = 'Stop'
$root = (Resolve-Path "$PSScriptRoot/..").Path
$Data = (Resolve-Path $Data).Path

$env:RUSTUP_TOOLCHAIN = "1.101.0"
$env:CARGO_TARGET_DIR = if ($CheckOnly) { "$Data/engine-target" } else { "$Data/web-target" }
$env:CARGO_BUILD_JOBS = if ($env:WEB_JOBS) { $env:WEB_JOBS } else { "8" }
$llvm = (Resolve-Path "$Sdk/upstream/bin").Path
$sys = (Resolve-Path "$Sdk/upstream/emscripten/cache/sysroot").Path.Replace('\','/')
$env:Path = "$llvm;$env:Path"
$env:CC_wasm32_unknown_unknown = "$llvm/clang.exe"
$env:CXX_wasm32_unknown_unknown = "$llvm/clang++.exe"
$env:AR_wasm32_unknown_unknown = "$llvm/llvm-ar.exe"
$env:CFLAGS_wasm32_unknown_unknown = "--sysroot=$sys -msimd128"
$env:CXXFLAGS_wasm32_unknown_unknown = "--sysroot=$sys -isystem $sys/include/c++/v1 -msimd128"
$env:CARGO_TARGET_WASM32_UNKNOWN_UNKNOWN_RUSTFLAGS = "-C target-feature=+simd128"
$api = if ($WebGL) { "webgl" } else { "webgpu" }
$out = if ($WebGL) { "staged-gl" } else { "staged" }
Push-Location $root
try {
    $over = @()
    if ($WebGL) {
        $copy = "$env:CARGO_TARGET_DIR/bevy_render"
        python web/webgl.py $copy
        if ($LASTEXITCODE) {throw "The copy of bevy_render failed"}
        $over = @("--config", "paths=['$($copy.Replace('\','/'))']")
    }
    if ($CheckOnly) {
        cargo @over check --locked -p opensacred-game --target wasm32-unknown-unknown --features $api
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
    cargo @over --config web/speed.toml rustc --release -p opensacred-game --target wasm32-unknown-unknown --features $api --bin opensacred-game -- -L "native=$lib" -L "native=$env:CARGO_TARGET_DIR/compat" -l static=c++-noexcept -l static=c++abi-noexcept -l static=c -C "link-arg=$compat/memory.o" -C link-arg=--error-limit=0 -C "link-arg=--allow-undefined-file=$PWD/web/imports.txt" -C link-arg=--stack-first -C link-arg=-zstack-size=16777216
    if ($LASTEXITCODE) {throw "Rust build failed"}
    python web/bindings.py "$env:CARGO_TARGET_DIR/wasm32-unknown-unknown/release/opensacred-game.wasm" "$env:CARGO_TARGET_DIR/game.wasm"
    if ($LASTEXITCODE) {throw "CPAL metadata failed"}
    & $bindgen --target web --out-dir "web/$out" --out-name opensacred_game "$env:CARGO_TARGET_DIR/game.wasm"
    if ($LASTEXITCODE) {throw "wasm-bindgen failed"}
    $wasm = "web/$out/opensacred_game_bg.wasm"
    # For a release alone: it takes longer than the build.
    if ($Optimize) {
        & "$llvm/wasm-opt.exe" $wasm -o "$wasm.opt" -O3 --enable-simd --enable-bulk-memory --enable-bulk-memory-opt --enable-nontrapping-float-to-int --enable-sign-ext --enable-mutable-globals --enable-reference-types --enable-multivalue --enable-call-indirect-overlong
        if ($LASTEXITCODE) {throw "wasm-opt failed"}
        Move-Item -Force "$wasm.opt" $wasm
    }
    python web/runtime.py $out
    if ($LASTEXITCODE) {throw "WASM memory bridge failed"}
} finally {
    Pop-Location
}


