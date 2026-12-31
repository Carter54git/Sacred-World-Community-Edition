// The most workers that put pages together.
const MOST_WORKERS=3

// Where each sprite's texture lies in the world's archive, `[offset, length]` by its number, from the
// archive's own directory in `data`, its bytes from `start` to its end. An entry's data ends where
// the next entry begins.
export function indexOf({start,data}) {
 const view=new DataView(data.buffer,data.byteOffset,data.byteLength)
 let end=data.length-22
 while(end>=0&&view.getUint32(end,true)!==0x06054b50)end--
 if(end<0)throw Error('No directory')
 const count=view.getUint16(end+10,true),directory=view.getUint32(end+16,true)
 if(directory<start)throw Error('The directory begins before the bytes at hand')
 const starts=[],index=new Map(),text=new TextDecoder()
 let at=directory-start
 for(let n=0;n<count;n++){
  if(view.getUint32(at,true)!==0x02014b50)throw Error('Archive directory format')
  const name=view.getUint16(at+28,true),local=view.getUint32(at+42,true)
  starts.push(local)
  const sprite=/^world\/sprites\/(\d+)\.ktx2$/.exec(text.decode(data.subarray(at+46,at+46+name)))
  // A deflated one is not the worker's.
  if(sprite&&!view.getUint16(at+10,true))index.set(+sprite[1],[local,view.getUint32(at+20,true)])
  at+=46+name+view.getUint16(at+30,true)+view.getUint16(at+32,true)
 }
 starts.sort((a,b)=>a-b)
 const next=new Map(starts.map((local,n)=>[local,starts[n+1]??directory]))
 for(const [id,[local,length]] of index)index.set(id,[next.get(local)-length,length])
 return index
}

// The pages of the game's `plan`: each its height and its count of sprites, then every sprite's number
// and place. Nothing where the index lacks one.
export function pagesOf(plan,index) {
 const pages=[]
 for(let at=0;at<plan.length;){
  const height=plan[at++],entries=[]
  let size=0
  for(let n=plan[at++];n>0;n--,at+=3){
   const place=index.get(plan[at])
   if(!place)return
   entries.push([plan[at],plan[at+1],plan[at+2]])
   size+=place[1]
  }
  pages.push({height,entries,size})
 }
 return pages.length?pages:undefined
}

// `tail` is the end of the world's archive ([`indexOf`]). `load`, where given, waits for the bytes that
// `readCached` then answers.
export async function install(tail,readCached,load) {
 const stats=globalThis.sacredAtlasStats={ready:false,begun:0,completed:0,pages:0,cold:0,mismatch:0,cancelled:0,errors:0}
 const index=indexOf(tail)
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
    await Promise.all(entries.map(([id])=>load(...index.get(id))))
    if(jobs.get(token)!==current)return
    current.start=performance.now()
   }
   for(const [id,x,y] of entries){
    const [offset,length]=index.get(id),src=readCached(offset,length)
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
  const pages=pagesOf(plan,index)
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
