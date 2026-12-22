"""Prepare the Bevy 0.20.1 WebGL compatibility override outside the source tree."""
from pathlib import Path
import json
import shutil
import subprocess
import sys

def prepare(data):
    meta = json.loads(subprocess.check_output([
        'cargo', 'metadata', '--format-version', '1', '--locked',
        '--filter-platform', 'wasm32-unknown-unknown'
    ]))
    render = next(p for p in meta['packages'] if p['name'] == 'bevy_render')
    if render['version'] != '0.20.1':
        raise RuntimeError('Review the WebGL framebuffer workaround for this Bevy version')
    source = Path(render['manifest_path']).parent
    dest = data / 'webgl-deps' / 'bevy_render-0.20.1'
    if not (dest / 'Cargo.toml').exists():
        shutil.copytree(source, dest, dirs_exist_ok=True)
    view = Path('src/view/mod.rs')
    raw = (source / view).read_bytes()
    marker = b'view_formats: match main_texture_format {'
    assert raw.count(marker) == 1
    patched = raw.replace(marker, b'''view_formats: match main_texture_format {
                    // GLES does not support alternate views. The game samples the
                    // default view and handles the sRGB conversion in its final pass.
                    _ if cfg!(all(target_arch = "wasm32", feature = "webgl", not(feature = "webgpu"))) => &[],''')
    if (dest / view).read_bytes() != patched:
        (dest / view).write_bytes(patched)
    # Cargo path overrides leave the lock file and the desktop build untouched.
    cfg = data / 'webgl-deps' / 'config.toml'
    cfg.write_text('paths = [' + json.dumps(dest.resolve().as_posix()) + ']\n', encoding='utf8')

if __name__ == '__main__':
    prepare(Path(sys.argv[1]).resolve())
