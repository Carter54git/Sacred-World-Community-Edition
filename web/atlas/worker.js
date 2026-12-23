importScripts('zstd.js')
let decoder,pack,input,output,capacity=0
function decompress(src,expected) {
 if(expected>capacity || src.length>capacity) {
  decoder._free(input); decoder._free(output)
  capacity=Math.max(src.length,expected)
  input=decoder._malloc(capacity); output=decoder._malloc(capacity)
  if(!input||!output)throw Error('Insufficient memory')
 }
 decoder.HEAPU8.set(src,input)
 const size=decoder._ZSTD_decompress(output,expected,input,src.length)
 if(decoder._ZSTD_isError(size)||size!==expected)throw Error('Invalid compressed texture')
 return decoder.HEAPU8.subarray(output,output+size)
}
function assemble(page) {
 const result=new Uint8Array(page.width*page.height*4*85/64)
 for(const [x,y,offset,length] of page.entries) {

  const header=new DataView(pack,offset,length)
  const u32=n=>header.getUint32(n,true)
  const u64=n=>Number(header.getBigUint64(n,true))
  if(!u32(20)||!u32(24)||x+u32(20)>page.width||y+u32(24)>page.height||u32(12)!==43 || u32(40)!==4 || u32(44)!==2)throw Error('KTX2 format')
  let base=0
  for(let m=0;m<4;m++) {
   const entry=80+24*m
   const begin=u64(entry),size=u64(entry+8),expected=u64(entry+16)
   const pitch=(page.width>>m)*4, width=(u32(20)>>m)*4, height=u32(24)>>m
   if(begin+size>length||width*height!==expected)throw Error('KTX2 layout')
   const pixels=decompress(new Uint8Array(pack,offset+begin,size),expected)
   let dst=base+pitch*(y>>m)+4*(x>>m)
   for(let pos=0;pos<expected;pos+=width,dst+=pitch)result.set(pixels.subarray(pos,pos+width),dst)
   base+=pitch*(page.height>>m)
  }
 }
 return result
}

createZstd().then(value=>{
 decoder=value
 postMessage({ready:true})
}).catch(error=>postMessage({error:String(error)}))
self.onmessage=({data})=>{
 const {token,page}=data
 try {
  pack=data.pack
  const pixels=assemble(page)
  postMessage({token,pixels},[pixels.buffer])
 } catch(error) {
  postMessage({token,error:String(error)})
 } finally {
  pack=null
 }
}
