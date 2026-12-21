from pathlib import Path
import webbrowser,urllib.request,sys
from serve import make
base=Path(__file__).resolve().parents[1]
if not (base/'web/staged/opensacred_game_bg.wasm').is_file():
    sys.exit('Download the Windows build from GitHub Releases or build web/staged first.')
url='http://127.0.0.1:8765/'
try:
    with urllib.request.urlopen(url+'assets/archives.json',timeout=2) as r:
        if b'.zip' in r.read():
            webbrowser.open(url)
            sys.exit(0)
except OSError:
    pass
if (base/'conversion/assets/ui.zip').is_file():
    from skin import install
    install(base/'conversion')
server=make(base/'conversion/assets',8765)
if not server.archives:sys.exit('No OpenSacred archives found')
print(url,flush=True)
webbrowser.open(url)
server.serve_forever()
