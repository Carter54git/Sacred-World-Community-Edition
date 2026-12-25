"""Loopback byte-range server for the unmodified OpenSacred asset ZIPs."""
from http.server import SimpleHTTPRequestHandler,ThreadingHTTPServer
from pathlib import Path
from urllib.parse import urlsplit,unquote
import json,re,sys,hashlib,functools

WEB=Path(__file__).parent.resolve()
@functools.lru_cache(maxsize=2)
def world_hash(path,revision):
    digest=hashlib.sha256()
    with path.open('rb') as stream:
        for block in iter(lambda:stream.read(1024*1024),b''):
            digest.update(block)
    return digest.hexdigest().encode()

class Handler(SimpleHTTPRequestHandler):
    # Reuse connections for parallel archive ranges across multiple game clients.
    protocol_version = 'HTTP/1.1'
    timeout = 30
    def __init__(self,*args,**kwargs):
        super().__init__(*args,directory=str(WEB),**kwargs)
    def do_GET(self):
        path=unquote(urlsplit(self.path).path).lstrip('/')
        if path=='assets/world.sha256' and 'assets/world.zip' in self.server.archives:
            file=self.server.archives['assets/world.zip']
            st=file.stat()
            data=world_hash(file,(st.st_ino,st.st_size,st.st_mtime_ns))
            self.send_response(200)
            self.send_header('Cache-Control','no-store')
            self.send_header('Content-Length',str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        if path=='assets/archives.json':
            stats={k:v.stat() for k,v in self.server.archives.items()}
            data=json.dumps({k:v.st_size for k,v in stats.items()}).encode()
            self.send_response(200)
            versions={k:f'{v.st_ino:x}-{v.st_mtime_ns:x}-{v.st_size:x}' for k,v in stats.items() if k.count('/')==1}
            self.send_header('X-Sacred-Revisions',json.dumps(versions))
            self.send_header('Cache-Control','no-store')
            self.send_header('Content-Type','application/json')
            self.send_header('Content-Length',str(len(data)))
            self.end_headers()
            self.wfile.write(data)
            return
        if not path.startswith('assets/'):
            return super().do_GET()
        file=self.server.archives.get(path)
        if file is None:return self.send_error(404)
        total=file.stat().st_size
        # Without a range the whole archive: the menu copies it into the browser.
        span=self.headers.get('Range')
        match=re.fullmatch(r'bytes=(\d+)-(\d+)',span or f'bytes=0-{total-1}')
        if not match:return self.send_error(416)
        start,end=map(int,match.groups())
        if not 0<=start<=end<total:return self.send_error(416)
        self.send_response(206 if span else 200)
        self.send_header('Content-Type','application/octet-stream')
        self.send_header('Accept-Ranges','bytes')
        self.send_header('Content-Length',str(end-start+1))
        if span:self.send_header('Content-Range',f'bytes {start}-{end}/{total}')
        self.end_headers()
        with file.open('rb') as f:
            f.seek(start)
            left=end-start+1
            while left:
                chunk=f.read(min(left,1024*1024))
                if not chunk:break
                self.wfile.write(chunk)
                left-=len(chunk)

def make(root,port):
    server=ThreadingHTTPServer(('127.0.0.1',port),Handler)
    server.archives={'assets/'+f.relative_to(root).as_posix():f for d in [root,root/'overlays'] for f in d.glob('*.zip') if f.is_file()}
    return server
if __name__=='__main__':
    make(Path(sys.argv[1]).resolve(),8765).serve_forever()
