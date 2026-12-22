"""Check playback length and browser decoding on a local installation. No media is exported."""
from base64 import b64encode
from pathlib import Path
import struct
import zipfile

from playwright.sync_api import sync_playwright


def expected_frames(data):
    last = data.rindex(b'OggS')
    head = data.index(b'OpusHead')
    return struct.unpack_from('<Q', data, last + 6)[0] - struct.unpack_from('<H', data, head + 10)[0]


with sync_playwright() as pw:
    browser = pw.chromium.launch(channel='chrome')
    page = browser.new_page()
    page.goto('http://127.0.0.1:8765/')
    page.evaluate("async()=>{await import('./audio.js?v=opus1')}")
    tone = (Path(__file__).resolve().parents[1] / 'crates/opensacred-game/tests/sound/tone.opus').read_bytes()
    with zipfile.ZipFile('conversion/assets/music.zip') as music:
        tracks = [f for f in music.infolist() if f.filename.endswith('.opus')]
        assert tracks
        for data in [tone, music.read(tracks[0]), music.read(tracks[-1])]:
            result = page.evaluate("""async input=>{
                const bytes=Uint8Array.from(atob(input), c=>c.charCodeAt(0))
                const [l,r]=await sacredDecodeOpus(bytes)
                return [l.length,r.length,l.every(Number.isFinite),r.every(Number.isFinite),
                        l.some(x=>x!==0),r.some(x=>x!==0)]
            }""", b64encode(data).decode())
            assert result == [expected_frames(data)] * 2 + [True] * 4, result
            print('Opus length and channels OK', result[0])
    browser.close()
