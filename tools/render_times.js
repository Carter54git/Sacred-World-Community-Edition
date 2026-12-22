// Test-only, injected before startup. Timestamp pairs measure render passes only.
// Excludes compute, copies and the browser compositor. Never ship this in the game.
(()=>{
let dev,qs,out,read,busy=false,index=0,names=[]
window.samples=[]
function wrap(proto,key,func){const orig=proto[key];proto[key]=function(...args){return func.call(this,orig,args)}}
wrap(GPUAdapter.prototype,'requestDevice',async function(f,[desc]){
 if(!desc || !this.features.has('timestamp-query'))return f.call(this,desc)
 desc.requiredFeatures=[...new Set([...(desc.requiredFeatures||[]),'timestamp-query'])]
 dev=await f.call(this,desc)
 qs=dev.createQuerySet({type:'timestamp',count:128})
 out=dev.createBuffer({size:1024,usage:GPUBufferUsage.QUERY_RESOLVE|GPUBufferUsage.COPY_SRC})
 read=dev.createBuffer({size:1024,usage:GPUBufferUsage.MAP_READ|GPUBufferUsage.COPY_DST})
 return dev
})
wrap(GPUCommandEncoder.prototype,'beginRenderPass',function(f,[desc]){
 if(qs&&!busy&&index<128){
  desc.timestampWrites={querySet:qs,beginningOfPassWriteIndex:index,endOfPassWriteIndex:index+1}
  index+=2;names.push([desc.label||'?',0,0])
 }
 return f.call(this,desc)
})
for(const k of ['draw','drawIndexed','drawIndexedIndirect'])wrap(GPURenderPassEncoder.prototype,k,function(f,args){
 if(names.length){
  const item=names.at(-1)
  item[1]++
  if(k!=='drawIndexedIndirect')item[2]+=args[0]*(args[1]??1)
 }
 return f.apply(this,args)
})
wrap(GPUQueue.prototype,'submit',function(f,args){
 const result=f.apply(this,args)
 if(index&&!busy){
  busy=true
  const size=index*8,labels=names
  index=0;names=[]
  const e=dev.createCommandEncoder()
  e.resolveQuerySet(qs,0,size/8,out,0);e.copyBufferToBuffer(out,0,read,0,size)
  f.call(this,[e.finish()])
  read.mapAsync(1).then(()=>{
   const x=new BigUint64Array(read.getMappedRange())
   window.samples.push(labels.map((a,i)=>[...a,Number(x[i*2+1]-x[i*2])/1e6]))
   read.unmap();busy=false
  })
 }
 return result
})
})()
