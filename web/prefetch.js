// Only persist the warm set. Cold fill would duplicate the full installation.
async function openCache(revisions){
 if(!Object.keys(revisions).length)return
 try{
  const {quota,usage}=await navigator.storage.estimate()
  if(quota-usage<2**31)return
  return await (await navigator.storage.getDirectory()).getDirectoryHandle('sacred-ranges-v1',{create:true})
 }catch{}
}
async function loadRange(dir,key,name,start,end,length){
 const size=end-start+1
 if(dir)try{
  const file=await (await dir.getFileHandle(key)).getFile()
  if(file.size===size)return await file.arrayBuffer()
 }catch{}
 const r=await fetch(name,{headers:{Range:'bytes='+start+'-'+end}})
 if(r.status!==206 || r.headers.get('Content-Range')!=='bytes '+start+'-'+end+'/'+length)throw Error(name)
 const data=await r.arrayBuffer()
 if(data.byteLength!==size)throw Error(name)
 if(dir)try{
  const writer=await (await dir.getFileHandle(key,{create:true})).createWritable()
  try{await writer.write(data);await writer.close()}catch{await writer.abort()}
 }catch{}
 return data
}
self.onmessage=async ({data:{archives,chunk,budget,full,revisions={}}})=>{
 const root=await openCache(revisions)
 const dirs=new Map()
 if(root)for(const [name] of archives){
  const revision=revisions[name]
  if(!/^[a-f0-9-]+$/.test(revision))continue
  try{
   const group=await root.getDirectoryHandle(name.split('/').pop(),{create:true})
   for await(const old of group.keys()){
    if(old!==revision && /^[a-f0-9-]+$/.test(old))await group.removeEntry(old,{recursive:true})
   }
   dirs.set(name,await group.getDirectoryHandle(revision,{create:true}))
  }catch{}
 }
 // Hints only affect transfer order. Reads always use the current archive.
 let hints={}
 try{
  const response=await fetch('hints.json')
  if(response.ok)hints=await response.json()
 }catch{}
 // Fill the gaps only after the startup set. Keep each page in exactly
 // one transfer so reads spanning transfers can find the correct offset.
 for(const fill of (full?[false,true]:[false])){
 const order=fill?[...archives].reverse():archives
 for(const [name,length] of order){
  const all=name==='assets/world.zip'
  const hint=hints[name]
  let runs=all?[[0,Math.ceil(length/chunk)]]:hint?.[0]===length?hint[1]:[]
  if(fill){
   const missing=[]
   let cursor=0
   for(const [a,b] of runs){
    if(cursor<a)missing.push([cursor,a])
    cursor=b
   }
   if(cursor<Math.ceil(length/chunk))missing.push([cursor,Math.ceil(length/chunk)])
   runs=missing
  }
  // Reserve the budget in hint order. Keep at most three 4 MiB reads in flight.
  const queue=[]
  for(const [a,b] of runs){
   const limit=Math.min(b*chunk,length)
   for(let start=a*chunk;start<limit;start+=chunk*64){
    const end=Math.min(start+chunk*64,limit)-1
    if(end-start+1>budget)break
    budget-=end-start+1
    queue.push([start,end])
   }
  }
  let next=0
  async function pump(){
   while(next<queue.length){
    const [start,end]=queue[next++]
    try{
     const data=await loadRange(!fill && dirs.get(name),start+'-'+end,name,start,end,length)
     self.postMessage({name,start,data},[data])
    }catch(e){
     budget+=end-start+1
     console.warn('Skipping prefetch',name,e)
     return
    }
   }
  }
  await Promise.all([pump(),pump(),pump()])
  for(;next<queue.length;next++)budget+=queue[next][1]-queue[next][0]+1
 }
 }
 self.close()
}

