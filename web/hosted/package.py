from pathlib import Path
import gzip, hashlib, json, re, shutil, sys

# Usage: python web/hosted/package.py OUT VERSION CDN_BASE
# OUT contains the static site. Upload the archives and compressed engines under CDN_BASE/VERSION/.
src = Path(__file__).resolve().parents[1]
out, ver, cdn = Path(sys.argv[1]), sys.argv[2], sys.argv[3].rstrip('/')
assert re.fullmatch('[a-z0-9-]+', ver)
dst = out/ver
dst.mkdir(parents=True,exist_ok=True)
def write(path, s):
    path.write_bytes(s.encode('utf8'))
def read(name):
    return (src/name).read_text('utf8')

engines={}
for build, shader in [('staged','pipelines.json'), ('staged-gl','programs.json')]:
    folder=src/build
    assert json.loads((folder/shader).read_bytes())
    shutil.copytree(folder,dst/build,dirs_exist_ok=True)
    wasm=folder/'opensacred_game_bg.wasm'
    compressed=dst/build/'engine.bin'
    if not compressed.exists() or compressed.stat().st_mtime < wasm.stat().st_mtime:
        compressed.write_bytes(gzip.compress(wasm.read_bytes(),compresslevel=5,mtime=0))
    data=compressed.read_bytes()
    assert gzip.decompress(data)==wasm.read_bytes()
    engines[build+'/engine.bin']=dict(size=len(data),sha256=hashlib.sha256(data).hexdigest())
    print(build,wasm.stat().st_size,len(data),flush=True)

assets=src.parent/'conversion/assets'
sizes={'assets/'+f.name:f.stat().st_size for f in assets.glob('*.zip')}
assert len(sizes)==8 and not list(assets.glob('*.part'))
(dst/'assets').mkdir(exist_ok=True)
write(dst/'assets/archives.json',json.dumps(sizes))
write(dst/'release.js',"""export const S3 = ['localhost','127.0.0.1'].includes(location.hostname)
 ? new URL('./',import.meta.url).href : """+json.dumps(cdn+'/'+ver+'/')+'\nexport const engines='+json.dumps(engines)+'\n')
for name in 'menu.css party.css hints.json env.js audio.js opus-worker.js pcm.js pipelines.js programs.js webgl.js reserve.js pace.js turns.js party.js vault.js prefetch.js'.split():
    shutil.copy2(src/name,dst/name)
for name in ['archives.js','engine.js','host-cache2.js']:
    shutil.copy2(src/'hosted'/name,dst/name)
shutil.copytree(src/'atlas',dst/'atlas',ignore=shutil.ignore_patterns('*.bin'),dirs_exist_ok=True)
shutil.copytree(src/'skin',out/'skin',dirs_exist_ok=True)
shutil.copytree(out/'skin',dst/'skin',dirs_exist_ok=True)
s=read('index.html')
s=re.sub('<button id="files".*?</button>|<template id="storage">.*?</template>','',s,flags=re.S)
s=s.replace('./launcher.js?v=014','./'+ver+'/launcher.js').replace('./menu.css?v=log011','./'+ver+'/menu.css')
assert 'id="files"' not in s and ver+'/launcher.js' in s
write(out/'index.html',s)
s=read('launcher.js').replace(",$('#storage').content",'').replace("cache:'',volume:", "cache:'fullcache',volume:")
s=s[:s.index('// Why the game')]+s[s.index("$('#changelog').onclick"):]
s=s[:s.index('// Whether the browser')]+s[s.index('const sheet=new Image()'):]
s=s.replace("location.href='game.html'","location.href='./"+ver+"/game.html'")
write(dst/'launcher.js',s)
s=read('game.html').replace('href="./"','href="../"').replace("location.replace('./')","location.replace('../')")
s=s.replace('<title>','<link rel="stylesheet" href="./party.css"><title>')
s=s.replace("new URLSearchParams(location.search).has('oldreads')?'./sparse.js':'./archives.js'","'./archives.js'")
s=s[:s.index(' const [module_or_path]')]+""" const {engine}=await import('./engine.js')
 const module_or_path=await engine(build,tr)
 await mount({localCache:!query.has('lowmem')})
"""+s[s.index(' flushProfile=await'):]
s=s.replace(' await init({module_or_path})',""" const {setupParty}=await import('./party.js')
 setupParty(flushProfile,tr)
 await init({module_or_path})""").replace('splash.remove()',"{splash.remove();window.dispatchEvent(new Event('sacredStarted'))}")
write(dst/'game.html',s)
write(out/'game.html',f'<!doctype html><meta charset="utf-8"><script>location.replace("./{ver}/game.html"+location.search)</script>')
