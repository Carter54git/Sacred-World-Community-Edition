const hex = bytes => Array.from(bytes,b=>b.toString(16).padStart(2,'0')).join('')

// The most workers that put pages together.
const MOST_WORKERS=3

// `revision` is the world archive's SHA-256 where known. `load`, where given, waits for the bytes that `readCached` then answers.
export async function install(worldSize,readCached,revision,load) {
 const stats=globalThis.sacredAtlasStats={ready:false,begun:0,completed:0,pages:0,cold:0,mismatch:0,cancelled:0,errors:0}
 const [table,hash]=await Promise.all([
  fetch(new URL('atlas-index.bin',import.meta.url)).then(r=>r.arrayBuffer()),
  /^[a-f0-9]{64}$/.test(revision)?revision:fetch('assets/world.sha256').then(async r=>{
   if(r.status===404 && /^[a-f0-9-]+$/.test(revision)){
    r=await fetch(new URL(revision+'.sha256',import.meta.url))
   }
   if(!r.ok)throw Error('Missing world fingerprint')
   return r.text()
  })
 ])
 const view=new DataView(table)
 const digest=hex(new Uint8Array(await crypto.subtle.digest('SHA-256',table)))
 if(digest!=='bab8cf57385eb8b334502cb3bad0dfb4c561af4b3ac117761525562198d6001c' ||
    view.getUint32(40,true)!==worldSize || hex(new Uint8Array(table,8,32))!==hash)
   throw Error('Atlas index does not match local installation')
 const index=new Uint32Array(table,48+view.getUint32(44,true))
 function layout(x,y,plan) {
  if(x>=100||y>=100)return
  const start=view.getUint32(56+(y*100+x)*4,true)
  if(start===0xffffffff)return
  let at=40056+start, cursor=0
  const read=()=>{const v=view.getUint16(at,true);at+=2;return v}
  const pages=[]
  for(let n=read();n>0;n--){
   const height=read(),count=read(),entries=[]
   if(plan[cursor++]!==height||plan[cursor++]!==count)return
   for(let i=0;i<count;i++){
    const id=read()
    entries.push([id,view.getUint8(at++)*8,view.getUint8(at++)*8])
   }
   entries.sort((a,b)=>a[0]-b[0])
   let size=0
   for(const [id,x,y] of entries){
    if(plan[cursor++]!==id||plan[cursor++]!==x||plan[cursor++]!==y)return
    size+=index[id*2+1]
   }
   pages.push({height,entries,size})
  }
  if(cursor===plan.length && pages.length)return pages
 }
 // One worker decodes a page of about 20 MB for a tenth of a second: several do those of the sectors
 // of a place that the hero arrives at side by side.
 const jobs=new Map(), workers=[]
 let serial=0
 function stop(){
  stats.errors++
  stats.ready=false
  for(const worker of workers)worker.terminate()
  jobs.clear()
 }
 for(let n=0;n<Math.max(1,Math.min(MOST_WORKERS,(navigator.hardwareConcurrency||4)-2));n++){
  const worker=new Worker(new URL('worker.js?v=1',import.meta.url))
  worker.onerror=worker.onmessageerror=stop
  worker.onmessage=({data})=>{
   if(data.ready){workers.push(worker);stats.ready=true;return}
   if(data.error){stop();return}
   worker.pages--
   const job=jobs.get(data.token)
   if(!job)return
   const expected=2048*job.pages[job.page].height*4*85/64
   if(data.pixels?.length!==expected){stop();return}
   job.pixels=data.pixels
  }
  worker.pages=0
 }
 // One page of a job at a time. Never trigger a synchronous archive request.
 async function send(current){
  const {token}=current
  if(jobs.get(token)!==current)return
  try {
   const {height,entries,size}=current.pages[current.page]
   const pack=new Uint8Array(size),sprites=[]
   let pos=0
   if(load){
    await Promise.all(entries.map(([id])=>load(index[id*2],index[id*2+1])))
    if(jobs.get(token)!==current)return
    current.start=performance.now()
   }
   for(const [id,x,y] of entries){
    const length=index[id*2+1],src=readCached(index[id*2],length)
    if(!src){stats.cold++;jobs.delete(token);return}
    pack.set(src,pos)
    sprites.push([x,y,pos,length])
    pos+=length
   }
   const worker=workers.reduce((a,b)=>b.pages<a.pages?b:a)
   worker.pages++
   worker.postMessage({token,page:{width:2048,height,entries:sprites},pack:pack.buffer},[pack.buffer])
  } catch {stop()}
 }
 globalThis.sacredAtlasBegin=(x,y,plan)=>{
  if(!stats.ready)return 0
  const pages=layout(x,y,plan)
  if(!pages){stats.mismatch++;return 0}
  const token=++serial, job={token,pages,page:0,offset:0,start:performance.now()}
  jobs.set(token,job)
  stats.begun++
  setTimeout(send,0,job)
  return token
 }
 globalThis.sacredAtlasPoll=token=>{
  const job=jobs.get(token)
  if(!job)return undefined
  if(!job.pixels){
   if(performance.now()-job.start>5000){stop();return undefined}
   return null
  }
  const part=job.pixels.subarray(job.offset,job.offset+4*1024*1024)
  job.offset+=part.length
  if(job.offset===job.pixels.length){
   stats.pages++
   job.pixels=null
   job.offset=0
   if(++job.page===job.pages.length){
    stats.completed++
    jobs.delete(token)
   }else{
    job.start=performance.now()
    setTimeout(send,0,job)
   }
  }
  return part
 }
 globalThis.sacredAtlasCancel=token=>{
  if(jobs.delete(token))stats.cancelled++
 }
}
