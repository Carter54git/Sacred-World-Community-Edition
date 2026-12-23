async function createZstd(){
 const {instance}=await WebAssembly.instantiateStreaming(fetch('zstd.wasm'),{env:{emscripten_resize_heap:()=>0}})
 const e=instance.exports
 return {_malloc:e.malloc,_free:e.free,HEAPU8:new Uint8Array(e.memory.buffer),
         _ZSTD_isError:e.ZSTD_isError,_ZSTD_decompress:e.ZSTD_decompress}
}
