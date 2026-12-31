import {S3} from './release.js'
const assetURL=name => S3+name
const BLOCK = 256 * 1024
// 256 MB of the archives' bytes, the least recently used dropped first.
const MOST = 1024
const sleep=ms=>new Promise(resolve=>setTimeout(resolve,ms))
async function metadata(path){
 for(let attempt=0;;attempt++){
  try{
   const r=await fetch(assetURL(path),{signal:AbortSignal.timeout(20000)})
   if(!r.ok)throw Error(path+' HTTP '+r.status)
   return await r.json()
  }catch(e){if(attempt>=5)throw e;await sleep(600*(attempt+1))}
 }
}
export async function download(path,start,end,total,fallback){
 const out=new Uint8Array(end-start+1)
 let pos=start,failures=0
 while(pos<=end){
  const before=pos,stop=Math.min(end,pos+1048575)
  const controller=new AbortController()
  let timer
  function reset(){
   clearTimeout(timer)
   timer=setTimeout(()=>controller.abort(),30000)
  }
  try{
   reset()
   const url=fallback&&failures%3===2?fallback:assetURL(path)
   const r=await fetch(url,{headers:{Range:'bytes='+pos+'-'+stop},signal:controller.signal,cache:'no-store'})
   const range=r.headers.get('Content-Range')
   if(r.status!==206 || range && range!=='bytes '+pos+'-'+stop+'/'+total ||
      r.headers.has('Content-Length') && Number(r.headers.get('Content-Length'))!==stop-pos+1)
    throw Error(path+' HTTP '+r.status)
   const reader=r.body.getReader()
   for(;;){
    reset()
    const {value,done}=await reader.read()
    if(done)break
    if(pos+value.length>stop+1){pos=before;throw Error('Oversized response')}
    out.set(value,pos-start)
    pos+=value.length
   }
   if(pos!==stop+1)throw Error('Incomplete response')
   failures=0
  }catch(e){
   controller.abort()
   if(pos===stop+1)pos=before
   if(pos>before)failures=0
   if(++failures>=9)throw e
   await sleep(Math.min(8000,400*2**(failures-1))+Math.random()*300)
  }finally{clearTimeout(timer)}
 }
 return out.buffer
}
export async function mount({localCache=true}={}) {
  const lengths=new Map(Object.entries(await metadata('assets/archives.json')))
  const stats = globalThis.sacredArchiveStats = {source: 'server', loads: 0, bytes: 0, waits: 0, waitMs: 0, slowest: 0}
  const length = name => {
    const n = lengths.get(name)
    if (n === undefined) throw Error('No archive ' + name)
    return n
  }
  async function bytes(name, start, end) {
    stats.loads++
    stats.bytes += end - start
    return new Uint8Array(await download(name,start,end-1,length(name)))
  }
  // The same, the page standing meanwhile.
  function bytesNow(name, start, end) {
    const began = performance.now()
    const request = new XMLHttpRequest()
    request.open('GET', assetURL(name), false)
    request.overrideMimeType('text/plain; charset=x-user-defined')
    request.setRequestHeader('Range', `bytes=${start}-${end - 1}`)
    request.send()
    const text = request.responseText, data = new Uint8Array(end - start)
    if (text.length !== data.length) {
      // Bytes that begin as a byte order mark are decoded by it, whatever the charset asked for:
      // the first byte apart is no mark.
      if (request.status >= 300 || data.length < 2) throw Error(`${name}: ${text.length} bytes for ${data.length}`)
      data.set(bytesNow(name, start, start + 1))
      data.set(bytesNow(name, start + 1, end), 1)
      return data
    }
    for (let i = 0; i < data.length; i++) data[i] = text.charCodeAt(i)
    const took = performance.now() - began
    stats.waits++
    stats.waitMs += took
    stats.slowest = Math.max(stats.slowest, took)
    return data
  }

  // The archives' directories and the small archives whole, held for good.
  const held = new Map()
  const pending=[...lengths].values();async function tails(){for(const [name,size] of pending){
    const tail = size <= 16 << 20 ? size : 4 << 20
    held.set(name, {start: size - tail, data: await bytes(name, size - tail, size)})
  }}
  await Promise.all([tails(),tails(),tails()])

  const hot=new Map(), chunk=65536
  await (await import('./host-cache2.js')).preload(lengths,hot,chunk,localCache,download,metadata)
  function warm(name,offset,size,out){
    const pages=hot.get(name)
    if(!pages || !size)return false
    const end=offset+size
    for(let pos=offset;pos<end;){
      const i=Math.floor(pos/chunk),data=pages[i]
      if(!data)return false
      let first=i
      while(first>0 && pages[first-1]===data)first--
      const relative=pos-first*chunk
      const count=Math.min(end-pos,data.length-relative)
      if(count<=0)return false
      if(out)out.set(data.subarray(relative,relative+count),pos-offset)
      pos+=count
    }
    return true
  }
  const blocks = new Map(), coming = new Map()
  const key = (name, block) => name + ':' + block
  function keep(id, data) {
    blocks.delete(id)
    blocks.set(id, data)
    if (blocks.size > MOST) blocks.delete(blocks.keys().next().value)
  }
  function fetchBlock(name, block) {
    const id = key(name, block)
    let load = coming.get(id)
    if (!load) {
      const start = block * BLOCK
      load = bytes(name, start, Math.min(start + BLOCK, length(name)))
        .then(data => { keep(id, data); return data })
        .finally(() => coming.delete(id))
      coming.set(id, load)
    }
    return load
  }
  const inHeld = (name, offset) => offset >= held.get(name).start
  function missing(name, offset, size) {
    const list = []
    if (size && !inHeld(name, offset) && !warm(name,offset,size))
      for (let block = Math.floor(offset / BLOCK); block * BLOCK < offset + size; block++)
        if (!blocks.has(key(name, block))) list.push(block)
    return list
  }

  globalThis.sacredPaths = dir => [...lengths.keys()].filter(name => name.slice(0, name.lastIndexOf('/')) === dir).sort().join('\n')
  globalThis.sacredLength = length
  globalThis.sacredReady = (name, offset, size) => {
    const list = missing(name, offset, size)
    for (const block of list) fetchBlock(name, block).catch(() => {})
    return !list.length
  }
  globalThis.sacredLoad = async (name, offset, size) => {
    // Again where a block was dropped while another came; the read after it loads what is left.
    for (let tries = 0; tries < 3; tries++) {
      const list = missing(name, offset, size)
      if (!list.length) return
      await Promise.all(list.map(block => fetchBlock(name, block)))
    }
  }
  globalThis.sacredRange = (name, offset, size) => {
    const out = new Uint8Array(size)
    globalThis.sacredInto(name, offset, out)
    return out
  }
  // The same, written where the game wants them.
  globalThis.sacredInto = (name, offset, out) => {
    const size = out.length
    if (offset + size > length(name)) throw RangeError(name)
    if (inHeld(name, offset)) {
      const {start, data} = held.get(name)
      out.set(data.subarray(offset - start, offset - start + size))
      return
    }
    if(warm(name,offset,size,out))return
    // The blocks that are not here, in as few requests as their runs.
    const list = missing(name, offset, size), here = new Map()
    // Those that are here, held first: keeping the new ones may drop them.
    for (let block = Math.floor(offset / BLOCK); block * BLOCK < offset + size; block++) {
      const id = key(name, block), data = blocks.get(id)
      if (data) { keep(id, data); here.set(block, data) }
    }
    for (let i = 0; i < list.length;) {
      let j = i + 1
      while (j < list.length && list[j] === list[j - 1] + 1) j++
      const start = list[i] * BLOCK
      const data = bytesNow(name, start, Math.min((list[j - 1] + 1) * BLOCK, length(name)))
      for (let k = i; k < j; k++) {
        const part = data.slice((k - i) * BLOCK, (k - i + 1) * BLOCK)
        here.set(list[k], part)
        keep(key(name, list[k]), part)
      }
      i = j
    }
    for (let block = Math.floor(offset / BLOCK); block * BLOCK < offset + size; block++) {
      const start = block * BLOCK, data = here.get(block)
      const from = Math.max(offset, start), to = Math.min(offset + size, start + data.length)
      out.set(data.subarray(from - start, to - start), from - offset)
    }
  }
  // The models' clips by the models' paths, where they are here and no overlay changes a model.
  const plain = ![...lengths.keys()].some(name => name.startsWith('assets/overlays/'))
  let clips
  globalThis.sacredClips = model => clips?.[model]
  globalThis.sacredAtlasBegin = () => 0
  globalThis.sacredAtlasPoll = () => undefined
  globalThis.sacredAtlasCancel = () => {}
  // The sprites' pages decoded by a worker, where the index fits the world's archive.
  const world = 'assets/world.zip'
  if (plain)
    import('./atlas/stream.js')
      .then(({install}) => install(held.get(world),
        (offset, size) => missing(world, offset, size).length ? null : globalThis.sacredRange(world, offset, size),
        (offset, size) => globalThis.sacredLoad(world, offset, size)))
      .catch(error => console.warn('The sprites are decoded without the worker:', error.message))
}
