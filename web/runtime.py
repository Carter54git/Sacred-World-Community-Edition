from pathlib import Path
import sys
p=Path(__file__).parent/(sys.argv[1] if len(sys.argv)>1 else 'pkg')/'opensacred_game.js'
s=p.read_text(encoding="utf-8")
if "new lAudioContext(arg0);" in s:
 s="import {gameAudio} from '../audio.js?v=opus1';\n"+s.replace("new lAudioContext(arg0);","gameAudio(new lAudioContext(arg0));")
 p.write_text(s,encoding="utf-8")
if 'function gpuOffsets(' not in s:
 # Cache only the view, never the offset values. WebGPU reads these immediately.
 # Invalidate on memory growth even when a zero-length view still looks valid.
 s=s.replace('function getArrayU32FromWasm0(ptr, len) {', """let lastOffsets;
function gpuOffsets(ptr, len) {
    const memory = getUint32ArrayMemory0();
    const offset = ptr >>> 0;
    if (lastOffsets && lastOffsets.buffer === memory.buffer &&
        lastOffsets.byteOffset === offset && lastOffsets.length === len) return lastOffsets;
    return lastOffsets = getArrayU32FromWasm0(ptr, len);
}
function getArrayU32FromWasm0(ptr, len) {""",1)
 s=s.replace('arg2, getArrayU32FromWasm0(arg3, arg4), arg5, arg6 >>> 0);','arg2, gpuOffsets(arg3, arg4), arg5, arg6 >>> 0);')
 # writeBuffer takes byte offsets for Uint8Array. Keep slice bounds on malformed calls.
 s=s.replace('arg0.writeBuffer(arg1, arg2, getArrayU8FromWasm0(arg3, arg4), arg5, arg6);', """if (arg5 >= 0 && arg6 >= 0 && arg5 + arg6 <= arg4) {
                arg0.writeBuffer(arg1, arg2, getUint8ArrayMemory0(), (arg3 >>> 0) + arg5, arg6);
            } else {
                arg0.writeBuffer(arg1, arg2, getArrayU8FromWasm0(arg3, arg4), arg5, arg6);
            }""")

# Only pace the engine's RAF loop. Do not intercept audio or the launcher.
if 'function sacredFrame(' not in s:
 s=s.replace('arg0.requestAnimationFrame(arg1);','sacredFrame(arg0,arg1);').replace('arg0.cancelAnimationFrame(arg1);','cancelSacredFrame(arg0,arg1);')
 s+='''
const frameLimit=JSON.parse(localStorage.getItem('sacred-options')||'{}').fps ?? 60
const pendingFrames=new Map()
let deadline=0, previousLimit=0
function sacredFrame(win,callback){
    if(frameLimit!==60 && frameLimit!==30)return win.requestAnimationFrame(callback)
    const tick=time=>{
        // Avoid drawing a full-rate second window when the user switches apps.
        const background=win.document?.hasFocus()===false &&
            !new URLSearchParams(win.location.search).has('online')
        const limit=background ? 30 : frameLimit
        if(limit!==previousLimit){deadline=0;previousLimit=limit}
        const interval=1000/limit
        if(time+0.75<deadline){
            pendingFrames.set(id,win.requestAnimationFrame(tick))
            return
        }
        pendingFrames.delete(id)
        deadline=(deadline && time-deadline<interval ? deadline : time)+interval
        callback(time)
    }
    const id=win.requestAnimationFrame(tick)
    pendingFrames.set(id,id)
    return id
}
function cancelSacredFrame(win,id){
    win.cancelAnimationFrame(pendingFrames.get(id)??id)
    pendingFrames.delete(id)
}
'''
p.write_bytes(s.encode('utf8'))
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
