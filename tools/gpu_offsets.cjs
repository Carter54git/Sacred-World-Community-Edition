const fs = require('fs'), assert=require('node:assert/strict')
const src=fs.readFileSync(__dirname+'/../web/staged/opensacred_game.js','utf8')
const mem=new WebAssembly.Memory({initial:1})
function getUint8ArrayMemory0(){return new Uint8Array(mem.buffer)}
function getUint32ArrayMemory0(){return new Uint32Array(mem.buffer)}
function getArrayU32FromWasm0(p,l){return getUint32ArrayMemory0().subarray(p/4,p/4+l)}
const gpu=new Function('getUint32ArrayMemory0','getArrayU32FromWasm0',src.slice(src.indexOf('let lastOffsets;'),src.indexOf('function getArrayU32FromWasm0('))+'return gpuOffsets')(getUint32ArrayMemory0,getArrayU32FromWasm0)
let v=gpu(40,2)
assert.equal(v,gpu(40,2))
getUint32ArrayMemory0()[10]=33
assert.equal(gpu(40,2)[0],33)
mem.grow(1)
assert.notEqual(v,gpu(40,2))
assert.equal(gpu(40,2)[0],33)
const write=new Function('arg0','arg1','arg2','arg3','arg4','arg5','arg6','getUint8ArrayMemory0',src.match(/arg0.writeBuffer\(arg1, arg2, getUint8ArrayMemory0\(\).*;/)[0])
for (let offset=0;offset<=64;offset+=4) write({writeBuffer(a,b,d,pos,n){assert.equal(pos,80+offset);assert.equal(n,64-offset)}},null,0,80,64,offset,64-offset,getUint8ArrayMemory0)
console.log("GPU offset and memory growth checks passed")
