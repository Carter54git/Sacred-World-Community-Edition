const english=localStorage.getItem('sacred-language')==='en'
const tr=(ru,en)=>english?en:ru
// IndexedDB is the durable store. Rust needs synchronous reads while playing.
const db = await new Promise((resolve,reject)=>{
 const q=indexedDB.open('sacred-world',1)
 q.onupgradeneeded=()=>q.result.createObjectStore('files',{keyPath:'path'})
 q.onsuccess=()=>resolve(q.result)
 q.onerror=()=>reject(q.error)
})
function transaction(fn,mode='readonly'){
 return new Promise((resolve,reject)=>{
  const t=db.transaction('files',mode,{durability:'strict'})
  const r=fn(t.objectStore('files'))
  t.oncomplete=()=>resolve(r?.result)
  t.onabort=()=>reject(t.error || Error(tr('Запись отменена',"Write cancelled")))
 })
}
export const list=()=>transaction(s=>s.getAll())
const put=f=>transaction(s=>s.put(f),'readwrite')
const remove=p=>transaction(s=>s.delete(p),'readwrite')
export const exclusive=fn=>navigator.locks.request('sacred-world-profile',{ifAvailable:true},lock=>{
 if(!lock)throw Error(tr('Закройте игру в другой вкладке, чтобы изменить файлы.',"Close the game in the other tab before editing files."))
 return fn()
})
export async function edit(path,data,previous){
 return exclusive(async()=>{
  const old=await transaction(s=>s.get(path))
  if(old?.time!==previous)throw Error(tr('Список изменился. Откройте раздел заново.',"The list changed. Reopen this section."))
  return data?put({path,data,time:Date.now()}):remove(path)
 })
}
export async function mountProfile(){
 let unlock
 await new Promise((resolve,reject)=>exclusive(()=>new Promise(done=>{
  unlock=done;resolve()
 })).catch(reject))
 addEventListener('pagehide',()=>unlock(),{once:true})
 addEventListener('pageshow',e=>{if(e.persisted)location.reload()})
 const map=new Map((await list()).map(f=>[f.path,f.data]))
 const {sacredRange:range,sacredInto:into,sacredPaths:paths,sacredLength:length}=globalThis
 const profile=p=>p.startsWith('profile/')
 const get=p=>{if(!map.has(p))throw Error('Missing '+p);return map.get(p)}
 globalThis.sacredPaths=p=>profile(p)?[...map.keys()].filter(k=>k.startsWith(p+'/')&&!k.endsWith('.partial')).join('\n'):paths(p)
 globalThis.sacredLength=p=>p==='profile/heroes'||p==='profile/saves'?0:profile(p)?get(p).length:length(p)
 globalThis.sacredRange=(p,a,n)=>profile(p)?get(p).subarray(a,a+n):range(p,a,n)
 globalThis.sacredInto=(p,a,out)=>profile(p)?out.set(get(p).subarray(a,a+out.length)):into(p,a,out)
 globalThis.sacredPartySelect=path=>{
  if(!/^profile\/party\/NET[0-9]+\.ron$/.test(path))throw Error('Invalid character')
  map.set('profile/heroes/hero08.ron',get(path))
 }
 // Rust produces a world plus a character synchronously. Commit both or neither.
 const batch=new Map()
 globalThis.sacredPartyCommit=(ok,silver)=>{
  const files=[...batch.values()]
  batch.clear()
  if(!ok||!files.length)return
  persist(transaction(store=>{
   for(const f of files)store.put({...f,silver})
  },'readwrite').then(()=>{for(const f of files)map.set(f.path,f.data)}))
 }
 const pending=new Set()
 let failed=false
 addEventListener('beforeunload',e=>{if(pending.size||failed){e.preventDefault();e.returnValue=true}})
 function persist(task){
  pending.add(task)
  task.catch(err=>{
   failed=true
   console.error(err)
   alert(tr('Ошибка записи в браузер. Не закрывайте игру. Освободите место и сохранитесь снова.',"Could not save. Keep the game open, free up storage and save again."))
  }).finally(()=>pending.delete(task))
 }
 globalThis.sacredStore=(p,data)=>{
  if(!profile(p)||!p.endsWith('.partial'))throw Error(p)
  map.set(p,data.slice())
 }
 globalThis.sacredMove=(p,dest)=>{
  if(!profile(p))throw Error(p)
  const data=get(p)
  if(dest){
   if(!profile(dest))throw Error(dest)
   const file={path:dest,data,time:Date.now()}
   if(/^profile\/(?:saves\/NET[0-9]+\.sav|party\/NET[0-9]+\.ron)$/.test(dest))batch.set(dest,file)
   else{map.set(dest,data);persist(put(file))}
  }else if(!p.endsWith('.partial'))persist(remove(p))
  map.delete(p)
 }
 return async function flushProfile(){
  while(pending.size)await Promise.allSettled([...pending])
  return !failed
 }
}
// Read only the small RON header for previews. Reject oversized ZIP members.
const decoder=new TextDecoder('utf-8',{fatal:true})
export async function describe(data,hero=false){
 let text,picture,character
 if(hero)text=decoder.decode(data)
 else{
  const v=new DataView(data.buffer,data.byteOffset,data.length)
  const u=i=>v.getUint32(i,true),w=i=>v.getUint16(i,true)
  const files=new Map()
  let i=0,total=0
  while(u(i)===0x04034b50){
   const name=decoder.decode(data.subarray(i+30,i+30+w(i+26)))
   const a=i+30+w(i+26)+w(i+28),b=a+u(i+18),size=u(i+22),method=w(i+8)
   total+=size
   if(total>128*1024*1024||b>data.length||files.size>16||![0,8].includes(method))throw Error(tr('Некорректный архив',"Invalid archive"))
   files.set(name,{bytes:data.subarray(a,b),method,size})
   i=b
  }
  if(u(i)!==0x02014b50||u(data.length-22)!==0x06054b50||!['header','hero','character','scripts','world','live'].every(n=>files.has(n+'.ron')))throw Error(tr('Нужен файл OpenSacred .sav',"An OpenSacred .sav file is required"))
  async function read(name,limit){
   const {bytes,method,size}=files.get(name)
   if(size>limit)throw Error(tr('Слишком большой файл',"File too large"))
   if(!method)return bytes
   const reader=new Blob([bytes]).stream().pipeThrough(new DecompressionStream('deflate-raw')).getReader()
   const out=new Uint8Array(size)
   let pos=0
   for(;;){
    const {done,value}=await reader.read()
    if(done)break
    out.set(value,pos);pos+=value.length
   }
   if(pos!==size)throw Error(tr('Повреждённый архив',"Damaged archive"))
   return out
  }
  text=decoder.decode(await read('header.ron',65536))
  if(files.has('picture.png'))picture=await read('picture.png',4194304)
  character=()=>read('character.ron',8388608)
 }
 const field=k=>text.match(new RegExp('\\b'+k+'\\s*:\\s*"?([^",)\\n]+)'))?.[1]
 if(!field('name')||!field('class')||(hero&&!/\bpack\s*:/.test(text)))throw Error(tr('Неизвестный формат OpenSacred',"Unknown OpenSacred format"))
 return {name:field('name'),hero:field('hero'),type:field('class'),level:field('level'),picture,character}
}
