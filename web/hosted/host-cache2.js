import {S3} from './release.js'
// Only original archive bytes enter the cache. Save files stay in IndexedDB.
export async function preload(files,hot,chunk,localCache,download,metadata){
const assetURL=name=>S3+name
const params=new URLSearchParams(location.search)
 const full=localCache&&params.has('fullcache')&&navigator.deviceMemory>=8
 const light=!localCache||navigator.deviceMemory<8
 const hints=await metadata('hints.json').catch(()=>({}))
 const menu={"assets/models.zip": [[11197, 11200]], "assets/music.zip": [[1716, 1757], [6345, 6347]], "assets/sound.zip": [[154, 155], [526, 533], [3100, 3107]], "assets/textures.zip": [[187, 244], [493, 494], [8912, 8913], [8921, 8945]], "assets/world.zip": [[1189, 1191], [7643, 7666]]}
 const jobs=[],background=[]
 for(const part of ['models','textures','music','sound','world']){
  const name='assets/'+part+'.zip',length=files.get(name)
  if(!length)continue
  hot.set(name,[])
  let runs=full||part==='world'?[[0,Math.ceil(length/chunk)]]:hints[name]?.[0]===length?hints[name][1]:[]
  if(light)runs=part==='world'?[]:runs.filter(([a,b])=>part!=='models'||b-a<=128)
  // Keep fragments disjoint. Sparse reads locate the base of a transfer by page identity.
  if(!full){
   const pending=[]
   for(const [a,b] of runs){
    let cursor=a
    for(const [x,y] of menu[name]||[]){
     if(x>=b)break
     if(cursor<x)pending.push([cursor,x])
     cursor=Math.max(cursor,y)
    }
    if(cursor<b)pending.push([cursor,b])
   }
   for(const [a,b] of pending){
    const limit=Math.min(b*chunk,length)
    for(let start=a*chunk;start<limit;start+=128*chunk)background.push({name,start,end:Math.min(start+128*chunk,limit)-1,length})
   }
   runs=menu[name]||[]
  }
  for(const [a,b] of runs){
   const limit=Math.min(b*chunk,length)
   for(let start=a*chunk;start<limit;start+=128*chunk)jobs.push({name,start,end:Math.min(start+128*chunk,limit)-1,length})
  }
 }
 let cache, remaining=0
 // Reserve storage for browser saves. A missing quota estimate only disables writes.
 try{
  const {usage,quota}=await navigator.storage.estimate()
  remaining=Math.max(0,quota-usage-256*1024*1024)
 }catch{}
 try{cache=await caches.open('rgc-sacred-archives-018')}catch{}
 const progress=document.querySelector('aside progress'),label=document.querySelector('aside div')
 const en=document.documentElement.lang==='en'
 const total=jobs.reduce((n,j)=>n+j.end-j.start+1,0)
 let done=0
 const mb=n=>Math.round(n/1048576)
 function report(){
  progress.max=total;progress.value=done
  label.textContent=(en?'Loading Ancaria':'Загрузка Анкарии')+' · '+mb(done)+' / '+mb(total)+(en?' MB':' МБ')
 }
 report()
 async function load({name,start,end,length}){
  const url=new URL(assetURL(name))
  url.search='?bytes='+start+'-'+end+'&size='+length
  const size=end-start+1
  let body
  try{body=await (await cache?.match(url))?.arrayBuffer()}catch{}
  if(body?.byteLength!==size){
   body=await download(name,start,end,length)
   if(cache && remaining>=size){
    remaining-=size
    try{await cache.put(url,new Response(body))}
    catch(error){
     // Private profiles can enforce a lower limit than the advertised quota.
     const first=remaining>0
     remaining=0
     if(first && error.name==='QuotaExceededError'){
      try{
       const tail=(await cache.keys()).slice(-16)
       await Promise.all(tail.map(key=>cache.delete(key)))
      }catch{}
     }
    }
   }
  }
  const bytes=new Uint8Array(body),pages=hot.get(name)
  for(let i=0;i<size;i+=chunk)pages[(start+i)/chunk]=bytes
  if(done<total){done+=size;report()}
 }
 let next=0
 async function lane(){while(next<jobs.length)await load(jobs[next++])}
 await Promise.all([lane(),lane(),lane(),lane()])
 label.textContent=en?'Starting Sacred…':'Запуск Sacred…'
 progress.removeAttribute('value')
 if(background.length){
  let index=0
  async function warm(){
   while(index<background.length){
    try{await load(background[index++])}catch(e){console.warn('Optional prefetch',e)}
   }
  }
  window.addEventListener('sacredStarted',()=>{warm();warm()},{once:true})
 }
}
