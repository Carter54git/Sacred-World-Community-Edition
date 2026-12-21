"""Convert a local installation, keeping game resources outside Git."""
from pathlib import Path
import os, shutil, subprocess, sys
root = Path(__file__).resolve().parents[1]
game = Path(sys.argv[1] if len(sys.argv)>1 else input('Sacred Gold 2.28 folder: ').strip().strip('"')).resolve()
if not game.is_dir() or not (game/'Sacred.exe').is_file():
    sys.exit('Select the folder containing Sacred.exe.')
out = root/'conversion'/'assets'
if out.exists() and any(out.iterdir()):
    sys.exit('conversion/assets is not empty. Back up the previous conversion first.')
exe = root/'opensacred-convert.exe'
if not exe.exists():
    exe = root/'target'/'release'/'opensacred-convert.exe'
if not exe.exists():
    sys.exit('Missing converter. Download the Windows release or build opensacred-convert.')
if not ((exe.parent/'ffmpeg.exe').exists() or shutil.which(os.environ.get('FFMPEG','ffmpeg'))):
    sys.exit('Install FFmpeg with libopus and libsvtav1, or put ffmpeg.exe beside the converter.')
out.parent.mkdir(exist_ok=True)
# Use the converter's standard extraction pipeline for localized editions.
# 'install' only accepts the English reference installation.
masters = out.parent/'masters'
subprocess.run([exe,'all','--game-dir',game,'--assets-src',masters,'--out',out],cwd=root,check=True)
if not all((out/(n+'.zip')).is_file() for n in ('world','data','ui','sound','music','models','textures')):
    sys.exit('Conversion incomplete. Check the converter output.')
from skin import install
install(out.parent)
print('Temporary masters can now be backed up or removed:', masters)
print('Ready. Run Start.cmd.')
