const contexts=new Set()
function resume(){
 for(const ctx of contexts){
  if(ctx.state==='closed') contexts.delete(ctx)
  else if(ctx.state!=='running') ctx.resume().catch(console.warn)
 }
}
for(const event of ['pointerdown','pointerup','keydown','touchend'])
 window.addEventListener(event,resume,{capture:true,passive:true})
export function gameAudio(ctx){
 bufferOutput(ctx)
 contexts.add(ctx)
 if(navigator.userActivation?.hasBeenActive) resume()
 return ctx
}
// CPAL's browser backend normally chains two scheduled sources. Capture each
// before its buffer is reused, then request one replacement per consumed block.
function bufferOutput(ctx){
 if(!ctx.audioWorklet)return
 const module=ctx.audioWorklet.addModule(new URL('./pcm.js',import.meta.url))
 const create=ctx.createBufferSource.bind(ctx)
 const refills=[]
 let output,failed=false,prime=2
 const setup=module.then(()=>{
  output=new AudioWorkletNode(ctx,'sacred-output',{numberOfInputs:0,numberOfOutputs:1,outputChannelCount:[2]})
  const master=ctx.createGain()
  master.gain.value=Math.min(100,Math.max(0,JSON.parse(localStorage.getItem('sacred-options')||'{}').volume??100))/100
  output.connect(master)
  master.connect(ctx.destination)
  output.port.onmessage=({data:remaining})=>{
   if(remaining===0)ctx.sacredUnderruns=(ctx.sacredUnderruns||0)+1
   const next=refills.shift()
   if(next && ctx.state!=='closed')next()
  }
 }).catch(err=>{failed=true;console.warn('Native Web Audio fallback',err)})
 ctx.createBufferSource=()=>{
  const src=create()
  const start=src.start.bind(src),listen=src.addEventListener.bind(src)
  let refill
  src.addEventListener=(name,fn,...opts)=>{
   if(name==='ended')refill=fn
   return listen(name,fn,...opts)
  }
  src.start=(when,...rest)=>{
   const buf=src.buffer
   if(!refill || !buf || rest.length || buf.sampleRate!==ctx.sampleRate || failed)
    return start(when,...rest)
   const pcm=Array.from({length:buf.numberOfChannels},(_,c)=>buf.getChannelData(c).slice())
   setup.then(()=>{
    if(failed)return start(when)
    if(ctx.state==='closed')return
    src.disconnect()
    refills.push(refill)
    output.port.postMessage(pcm,pcm.map(ch=>ch.buffer))
    if(prime>0){prime--;queueMicrotask(refill)}
   })
  }
  return src
 }
}

// Decode away from the render thread at libopus's native rate, independent
// of the physical output device. Playback and mixing still go through Kira.
let worker,serial=0
const asked=new Map()
function decodeApart(data){
 if(!worker){
  worker=new Worker(new URL('./opus-worker.js',import.meta.url),{type:'module'})
  worker.onmessage=({data:{id,sound,error}})=>{
   const [done,fail]=asked.get(id)
   asked.delete(id)
   sound?done(sound):fail(Error(error))
  }
  worker.onerror=event=>{
   for(const [,fail] of asked.values())fail(Error(event.message))
   asked.clear()
  }
 }
 return new Promise((done,fail)=>{
  asked.set(++serial,[done,fail])
  worker.postMessage({id:serial,data})
 })
}
// Browsers without the worker's decoder decode with this one.
let decoder
let active=0
const waiting=[]
globalThis.sacredDecodeOpus=async data=>{
 if(active>=2)await new Promise(resolve=>waiting.push(resolve))
 else active++
 try{
  if(globalThis.AudioDecoder)try{
   const [left,right=left]=await decodeApart(data)
   return [left,right]
  }catch(err){console.warn('The page decodes a sound itself:',err.message)}
  decoder??=new OfflineAudioContext(2,1,48000)
  const sound=await decoder.decodeAudioData(data.buffer)
  if(sound.sampleRate!==48000 || !sound.length || sound.numberOfChannels>2)
   throw Error('Unsupported Opus layout')
  const left=sound.getChannelData(0)
  return [left,sound.numberOfChannels===1?left:sound.getChannelData(1)]
 }finally{
  const next=waiting.shift()
  if(next)next()
  else active--
 }
}
// Until a frame has been drawn: `scheduler.yield` goes on before the next one, so that the steps of a
// long track ran on in one row. A page that is hidden draws none.
globalThis.sacredAudioYield=()=>new Promise(resolve=>{
 requestAnimationFrame(()=>setTimeout(resolve,0))
 setTimeout(resolve,100)
})
