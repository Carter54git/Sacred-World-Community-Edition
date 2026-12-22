const fs=require('node:fs'),assert=require('node:assert/strict')
const text=fs.readFileSync(__dirname+'/../web/runtime.py','utf8').split("s+='''")[1].split("'''")[0]
for(const fps of [30,60,0])for(const hz of [60,120,144]){
 const [raf,cancel]=new Function('localStorage',text+';return [sacredFrame,cancelSacredFrame]')({getItem:()=>JSON.stringify({fps})})
 let id=0,n=0,queue=new Map()
 const win={requestAnimationFrame:f=>{queue.set(++id,f);return id},cancelAnimationFrame:i=>queue.delete(i)}
 let ticket
 function frame(){n++;ticket=raf(win,frame)}
 ticket=raf(win,frame)
 for(let i=0;i<2*hz;i++){
  const callbacks=[...queue.values()];queue.clear()
  for(const f of callbacks)f(i*1000/hz)
 }
 assert.equal(n,2*(fps||hz))
 cancel(win,ticket)
 assert.equal(queue.size,0)
}
console.log('pacing OK')
