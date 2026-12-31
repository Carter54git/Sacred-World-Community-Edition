"""A copy of bevy_render for the WebGL build, put in place by a path override (`release.ps1 -WebGL`).

python web/webgl.py <folder for the copy>
Bevy 0.20 asks for the frame's texture to be seen by a second format, which no pass of the game does
and WebGL cannot give: the copy does not ask. The crate itself is taken from cargo's registry.
"""
import json
import shutil
import subprocess
import sys
from pathlib import Path

CHANGES = {
    'src/view/mod.rs': [
        ('TextureFormat::Bgra8Unorm => &[TextureFormat::Bgra8UnormSrgb],\n', ''),
        ('TextureFormat::Rgba8Unorm => &[TextureFormat::Rgba8UnormSrgb],\n', ''),
    ],
}


def main(to):
    told = subprocess.run(['cargo', 'metadata', '--format-version', '1', '--locked'],
                          capture_output=True, encoding='utf-8', check=True).stdout
    crate = next(p for p in json.loads(told)['packages'] if p['name'] == 'bevy_render')
    source = Path(crate['manifest_path']).parent
    for file in source.rglob('*'):
        name = file.relative_to(source)
        if not file.is_file():
            continue
        data = file.read_bytes()
        for old, new in CHANGES.get(name.as_posix(), ()):
            if data.count(old.encode()) != 1:
                sys.exit(f'{crate["id"]}: {name} is not as expected: {old!r}')
            data = data.replace(old.encode(), new.encode())
        # Left alone where it is the same, so that cargo does not build it again.
        copy = to / name
        if not copy.is_file() or copy.read_bytes() != data:
            copy.parent.mkdir(parents=True, exist_ok=True)
            shutil.copyfile(file, copy)
            copy.write_bytes(data)


if __name__ == '__main__':
    main(Path(sys.argv[1]).resolve())
