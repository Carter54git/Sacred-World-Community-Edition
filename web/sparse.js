// Synchronous bridge for the engine's read_at. Keep whole ZIPs out of wasm memory.
export async function mount({localCache=false}={}) {
 // Optional bridge: low-memory mode and unverified worlds stay on Rust.
 globalThis.sacredAtlasBegin=()=>0
 const response = await fetch('assets/archives.json')
 if (!response.ok) throw Error('Missing archive index')
 const files = new Map(Object.entries(await response.json()))
 for (const [name,n] of files) {
   if (!/^assets\/(overlays\/)?[^/\\?#\r\n]+\.zip$/i.test(name) ||
       !Number.isSafeInteger(n) || n<=0 || n>0xffffffff) throw Error(name)
 }
 globalThis.sacredPaths = dir => [...files.keys()].filter(k=>k.slice(0,k.lastIndexOf('/'))===dir).sort().join('\n')
 globalThis.sacredLength = name => {
   if (!files.has(name)) throw Error(name)
   return files.get(name)
 }
 const fetchBytes = (name,offset,size) => {
   const length = globalThis.sacredLength(name)
   if (offset<0 || size<1 || offset+size>length) throw RangeError(name)
   const end = offset+size-1
   // XHR strips a leading UTF BOM even in x-user-defined mode. Retry
   // with preceding bytes and discard the prefix after checking the length.
   for(let pad=0;pad<=Math.min(offset,16);pad++){
     const req=new XMLHttpRequest(), start=offset-pad
     req.open('GET', name, false)
     req.overrideMimeType('text/plain; charset=x-user-defined')
     req.setRequestHeader('Range','bytes='+start+'-'+end)
     req.send()
     if(req.status!==206 || req.getResponseHeader('Content-Range')!=='bytes '+start+'-'+end+'/'+length)
       throw Error('Bad range: '+name+' '+start+'-'+end+' HTTP '+req.status)
     const raw=req.responseText
     if(raw.length!==size+pad) continue
     const bytes=new Uint8Array(size)
     for(let i=0;i<size;i++) bytes[i]=raw.charCodeAt(i+pad)&255
     return bytes
   }
   throw Error('Unable to decode '+name+' at '+offset)
 }

 // Reuse ZIP headers and adjacent entries without repeated HTTP round trips.
 const blocks = new Map(), blockSize = 256 * 1024, limit = 256
 // Keep the small tables and UI in binary form. Read the ZIP directories
 // concurrently with the module download, before Rust starts synchronous IO.
 const startup=new Map()
 await Promise.all([...files].map(async ([name,length])=>{
   const whole=/^assets\/(data|ui)\.zip$/.test(name) && length<=16*1024*1024
   const size=whole?length:Math.min(length,name==='assets/world.zip'?4*1024*1024:2*blockSize)
   const start=length-size
   const range='bytes='+start+'-'+(length-1)
   try{
     const res=await fetch(name,{headers:{Range:range}})
     if(res.status!==206 || res.headers.get('Content-Range')!=='bytes '+start+'-'+(length-1)+'/'+length) return
     const bytes=new Uint8Array(await res.arrayBuffer())
     if(bytes.length===size)startup.set(name,{start,bytes})
   }catch(err){console.warn('Archive prefetch failed',name,err)}
 }))
 // Only for the local server. Retain binary blocks outside the WASM heap.
 const hot=new Map(),chunk=65536
 if(localCache && ['127.0.0.1','localhost','[::1]'].includes(location.hostname) && typeof Worker!=='undefined'){
   const worker=new Worker(new URL('./prefetch.js?v=gpu2',import.meta.url))
   const full=navigator.deviceMemory>=8 && new URLSearchParams(location.search).has('fullcache')
   const budget=(full?2400:navigator.deviceMemory>=8?1280:512)*1024*1024
   const archives=[]
   for(const part of (budget>512*1024*1024 ? ['models','music','textures','sound','world'] : ['world','music','sound','textures'])){
     const name='assets/'+part+'.zip',length=files.get(name)
     if(!length)continue
     hot.set(name,[])
     archives.push([name,length])
   }
   worker.onmessage=({data:{name,start,data}})=>{
     const pages=hot.get(name)
     const page={start,bytes:new Uint8Array(data)}
     for(let i=0;i<data.byteLength;i+=chunk)pages[(start+i)/chunk]=page
   }
   let revisions={}
   try{revisions=JSON.parse(response.headers.get('X-Sacred-Revisions')||'{}')}catch{}
   worker.postMessage({archives,chunk,budget,full,revisions})
   const world='assets/world.zip'
   if(hot.has(world) && ![...files.keys()].some(k=>k.startsWith('assets/overlays/')) &&
      !new URLSearchParams(location.search).has('noatlas')){
     import('./atlas/stream.js?v=1').then(({install})=>
       install({start:startup.get(world).start,data:startup.get(world).bytes},(offset,size)=>globalThis.sacredRange(world,offset,size,true))
     ).catch(err=>console.warn('Using standard sprite loader',err))
   }
 }
 globalThis.sacredRange = (name,offset,size,cachedOnly=false) => {
   const length=globalThis.sacredLength(name)
   if (offset<0 || size<1 || offset+size>length) throw RangeError(name)
   const entry=startup.get(name)
   if(entry && offset>=entry.start) return entry.bytes.subarray(offset-entry.start,offset-entry.start+size)
   const pages=hot.get(name),first=Math.floor(offset/chunk),last=Math.floor((offset+size-1)/chunk)
   if(pages?.[first] && pages[last]){
     const head=pages[first]
     const begin=offset-head.start
     if(begin+size<=head.bytes.length)return head.bytes.subarray(begin,begin+size)
     // A read may cross a transfer boundary or a hole in the sparse cache.
     let cursor=offset,joined=new Uint8Array(size)
     while(cursor<offset+size){
       const page=pages[Math.floor(cursor/chunk)]
       if(!page)break
       const {bytes,start}=page
       const pos=cursor-start
       const n=Math.min(bytes.length-pos,offset+size-cursor)
       if(n<=0)break
       joined.set(bytes.subarray(pos,pos+n),cursor-offset)
       cursor+=n
     }
     if(cursor===offset+size)return joined
   }
   if (cachedOnly) return null
   if (size>2*blockSize) return fetchBytes(name,offset,size)
   let result
   for (let cursor=offset; cursor<offset+size;) {
     const start=Math.floor(cursor/blockSize)*blockSize, key=name+':'+start
     let page=blocks.get(key)
     if (!page) {
       page=fetchBytes(name,start,Math.min(length-start,blockSize))
       if(blocks.size>=limit) blocks.delete(blocks.keys().next().value)
     }
     blocks.delete(key)
     blocks.set(key,page)
     const n=Math.min(start+page.length-cursor,offset+size-cursor)
     if(n===size)return page.subarray(cursor-start,cursor-start+n)
     result??=new Uint8Array(size)
     result.set(page.subarray(cursor-start,cursor-start+n),cursor-offset)
     cursor+=n
   }
   return result
 }
 globalThis.sacredInto = (name,offset,out) => out.set(globalThis.sacredRange(name,offset,out.length))
 globalThis.sacredClips = () => undefined
}
