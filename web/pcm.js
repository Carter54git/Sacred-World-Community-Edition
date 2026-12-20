// A single continuous stream on the Web Audio rendering thread.
// The producer transfers one block of planar PCM at a time.
class SacredOutput extends AudioWorkletProcessor {
 constructor(){
  super()
  this.queue=[]
  this.cursor=0
  this.waiting=true
  this.level=0
  this.port.onmessage=({data})=>this.queue.push(data)
 }
 process(_,outputs){
  const out=outputs[0]
  if(this.waiting){
   if(this.queue.length<3)return true
   this.waiting=false
  }
  for(let i=0;i<out[0].length;i++){
   const channels=this.queue[0]
   if(!channels){this.waiting=true;break}
   const n=channels[0].length
   const tail=this.queue.length===1?n-this.cursor:Infinity
   this.level=Math.min(1,this.level+1/192,Math.max(0,(tail-1)/192))
   for(let c=0;c<out.length;c++){
    const x=(channels[c]||channels[0])[this.cursor]
    out[c][i]=Number.isFinite(x)?this.level*x:0
   }
   if(++this.cursor===n){
    this.cursor=0
    this.queue.shift()
    this.port.postMessage(this.queue.length)
    if(!this.queue.length){this.waiting=true;break}
   }
  }
  return true
 }
}
registerProcessor('sacred-output',SacredOutput)

