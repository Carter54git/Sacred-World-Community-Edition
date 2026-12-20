from pathlib import Path
import sys
p=Path(__file__).parent/(sys.argv[1] if len(sys.argv)>1 else 'pkg')/'opensacred_game.js'
s=p.read_text(encoding="utf-8")
if "new lAudioContext(arg0);" in s:
 s="import {gameAudio} from '../audio.js';\n"+s.replace("new lAudioContext(arg0);","gameAudio(new lAudioContext(arg0));")
 p.write_text(s,encoding="utf-8")
key="wasm = instance.exports;"
assert key in s
if 'globalThis.sacredMemory' not in s:
 p.write_text(s.replace(key,key+"\n    globalThis.sacredMemory = () => wasm.memory;"),encoding="utf-8")

# Omit debug names from the HTTP payload, retain an unstripped copy for diagnosis.
import shutil
def leb(f):
    n=0
    for shift in range(0,35,7):
        byte=f.read(1)[0]
        n|=(byte&127)<<shift
        if byte<128:return n
    raise ValueError('bad section length')
wasm=p.with_name('opensacred_game_bg.wasm')
tmp=wasm.with_suffix('.tmp')
with wasm.open('rb') as f,tmp.open('wb') as out:
    out.write(f.read(8))
    while kind:=f.read(1):
        start=f.tell()-1
        length=leb(f)
        end=f.tell()+length
        if kind==b'\0' and f.read(leb(f))==b'name':
            f.seek(end)
            continue
        f.seek(start)
        out.write(f.read(end-start))
tmp.replace(wasm)
