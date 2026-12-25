"""Convert a local installation, keeping game resources outside Git."""
from pathlib import Path
import os, shutil, subprocess, sys

NEEDED = ('world', 'data', 'ui', 'sound', 'music', 'models', 'textures')
# The masters and the archives at the converter's peak (`NEEDED_BYTES` of its install.rs).
ROOM = 11 << 30


def converter(root):
    places = [root/'opensacred-convert.exe', root/'target'/'release'/'opensacred-convert.exe']
    found = next((exe for exe in places if exe.is_file()), None)
    if not found:
        sys.exit('Missing converter. Download the Windows release or build opensacred-convert.')
    return found


def check_ffmpeg(exe):
    beside = exe.parent/'ffmpeg.exe'
    program = str(beside) if beside.is_file() else shutil.which(os.environ.get('FFMPEG', 'ffmpeg'))
    told = subprocess.run([program, '-hide_banner', '-encoders'], capture_output=True,
                          text=True, errors='replace').stdout if program else ''
    lacking = [name for name in ('libopus', 'libsvtav1') if name not in told]
    if lacking:
        sys.exit(f"Install FFmpeg with {' and '.join(lacking)}, or put ffmpeg.exe beside the converter.")


def main(root, game):
    if not (game/'Sacred.exe').is_file():
        sys.exit('Select the folder containing Sacred.exe.')
    out = root/'conversion'/'assets'
    masters = root/'conversion'/'masters'
    whole = all((out/(name+'.zip')).is_file() for name in NEEDED)
    # The masters tell a run broken off, which goes on from where it stopped.
    if whole and not masters.is_dir():
        sys.exit('conversion/assets already holds the archives. Move them away to convert again.')
    exe = converter(root)
    check_ffmpeg(exe)
    out.parent.mkdir(exist_ok=True)
    held = sum(f.stat().st_size for f in out.parent.rglob('*') if f.is_file())
    short = ROOM - held - shutil.disk_usage(out.parent).free
    if short > 0:
        sys.exit(f'Not enough disk space: free {short / (1 << 30):.1f} GB more.')
    # Use the converter's standard extraction pipeline for localized editions.
    # 'install' only accepts the English reference installation.
    if subprocess.run([exe, 'all', '--game-dir', game, '--assets-src', masters, '--out', out], cwd=root).returncode:
        sys.exit('Conversion failed, see the message above. Run this again to go on from where it stopped.')
    if not all((out/(name+'.zip')).is_file() for name in NEEDED):
        sys.exit('Conversion incomplete. Check the converter output.')
    from skin import install
    install(out.parent)
    print('Temporary masters can now be backed up or removed:', masters)
    print('Ready. Run: python web/launch.py')
    print('Or choose this folder in the menu of the hosted game:', out)


if __name__ == '__main__':
    named = sys.argv[1] if len(sys.argv) > 1 else input('Sacred Gold 2.28 folder: ')
    main(Path(__file__).resolve().parents[1], Path(named.strip().strip('"')).resolve())
