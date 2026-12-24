"""Local server of a page and its asset archives, with byte ranges, for the frame measurements.

python -I web/bench/serve.py <page dir> <assets dir> <port> [--bench]
With --bench the page game.html gets frames.js as its first script. Listens on this computer alone.
"""
import functools
import hashlib
import json
import re
import sys
from http.server import SimpleHTTPRequestHandler, ThreadingHTTPServer
from pathlib import Path

PAGE, ASSETS = Path(sys.argv[1]).resolve(), Path(sys.argv[2]).resolve()
BENCH = "--bench" in sys.argv


@functools.cache
def world_hash():
    with (ASSETS / "world.zip").open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


class Handler(SimpleHTTPRequestHandler):
    protocol_version = "HTTP/1.1"

    def __init__(self, *args, **kwargs):
        super().__init__(*args, directory=str(PAGE), **kwargs)

    def log_message(self, *args):
        pass

    def end_headers(self):
        self.send_header("Cross-Origin-Opener-Policy", "same-origin")
        self.send_header("Cross-Origin-Embedder-Policy", "require-corp")
        self.send_header("Cache-Control", "no-cache")
        super().end_headers()

    def body(self, data, kind):
        self.send_response(200)
        self.send_header("Content-Type", kind)
        self.send_header("Content-Length", str(len(data)))
        self.end_headers()
        self.wfile.write(data)

    def do_GET(self):
        path = self.path.split("?")[0].lstrip("/")
        if path == "frames.js":
            data = Path(__file__).with_name("frames.js").read_bytes()
            return self.body(data, "text/javascript")
        if path == "assets/archives.json":
            sizes = {f"assets/{p.name}": p.stat().st_size for p in sorted(ASSETS.glob("*.zip"))}
            return self.body(json.dumps(sizes).encode(), "application/json")
        if path == "assets/world.sha256":
            return self.body(world_hash().encode(), "text/plain")
        if path == "game.html" and BENCH:
            page = (PAGE / path).read_text(encoding="utf-8")
            page = page.replace("<script", '<script src="frames.js"></script><script', 1)
            return self.body(page.encode(), "text/html; charset=utf-8")
        named = re.fullmatch(r"assets/([\w-]+\.zip)", path)
        file = ASSETS / named[1] if named else (PAGE / path).resolve()
        span = re.fullmatch(r"bytes=(\d+)-(\d+)", self.headers.get("Range", ""))
        if not span and not named:
            return super().do_GET()
        if not named and PAGE not in file.parents or not file.is_file():
            return self.send_error(404)
        total = file.stat().st_size
        start, end = (int(span[1]), int(span[2])) if span else (0, total - 1)
        if not start <= end < total:
            return self.send_error(416)
        self.send_response(206 if span else 200)
        self.send_header("Content-Type", "application/octet-stream")
        if span:
            self.send_header("Content-Range", f"bytes {start}-{end}/{total}")
        self.send_header("Content-Length", str(end - start + 1))
        self.end_headers()
        with file.open("rb") as f:
            f.seek(start)
            left = end - start + 1
            while left and (part := f.read(min(left, 1 << 20))):
                self.wfile.write(part)
                left -= len(part)


ThreadingHTTPServer(("127.0.0.1", int(sys.argv[3])), Handler).serve_forever()
