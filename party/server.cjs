const {WebSocketServer}=require('ws')
const {randomUUID}=require('node:crypto')
const origins=new Set((process.env.ORIGINS||'http://127.0.0.1:8765 http://localhost:8765 https://rgc.zone').split(' '))
const wss=new WebSocketServer({host:'127.0.0.1',port:Number(process.env.PORT||3047),path:'/sacred-v1',maxPayload:2048,
 verifyClient:({origin})=>origins.has(origin)&&wss.clients.size<128})
const classes='Seraphim Gladiator Mage WoodElf DarkElf Daemon Dwarf Vampiress'.split(' ')
const rooms=new Map()
function send(p,m){
 if(p.readyState===1 && p.bufferedAmount<65536)p.send(JSON.stringify(m))
}
const members=r=>r?[...r.players]:[...wss.clients].filter(p=>!p.room)
const info=r=>({id:r.id,title:r.title,locked:!!r.pass,max:r.max,count:r.players.size,started:r.started,silver:r.silver,underworld:r.underworld,resume:r.resume})
function update(r){
 const state={room:r?info(r):null,rooms:r?[]:[...rooms.values()].map(info),
 players:members(r).map(p=>({id:p.id,name:p.name,class:p.kind,host:r?.host===p,ready:p.ready}))}
 for(const p of members(r))send(p,{...state,self:p.id})
 if(r)update(null)
}
function leave(p){
 const r=p.room
 if(r){
  r.players.delete(p)
  p.room=null
  if(r.host===p){
   rooms.delete(r.id)
   for(const q of r.players){q.room=null;send(q,{ended:true})}
  }else update(r)
 }
 update(null)
}
const clean=(s,n)=>typeof s==='string'?s.replace(/[\x00-\x1f\x7f]/g,'').trim().slice(0,n):''
function handle(p,m){
 const r=p.room
 const error=code=>send(p,{error:code})
 if(m.chat){
  if(Date.now()-p.lastChat<600)return
  p.lastChat=Date.now()
  const chat=clean(m.chat,160)
  if(chat)for(const q of members(r))send(q,{chat,name:p.name})
 }else if(m.leave)leave(p)
 else if(!r&&(m.create||m.join)){
  if(!classes.includes(m.class)||!clean(m.name,20))return error('hero')
  const pass=clean(m.pass,48)
  let room
  if(m.create){
   if(!clean(m.title,32)||![2,3,4].includes(m.max))return error('title')
   room={id:randomUUID(),host:p,title:clean(m.title,32),pass,max:m.max,started:false,players:new Set(),
    silver:m.silver===true,underworld:m.underworld===true,resume:m.resume===true}
   rooms.set(room.id,room)
  }else{
   room=rooms.get(m.join)
   if(!room||room.started||room.players.size>=room.max)return error('full')
   if(room.pass!==pass)return error('password')
  }
  p.name=clean(m.name,20);p.kind=m.class;p.room=room;p.ready=room.host===p
  room.players.add(p);update(room)
 }else if(r&&!r.started){
  if(m.start&&r.host===p){
   if(r.players.size<2||members(r).some(q=>!q.ready))return error('ready')
   r.started=true
  }else if(typeof m.ready==='boolean'&&p!==r.host)p.ready=m.ready
  else return
  update(r)
 }else if(r?.started){
  const a=m.pos||m.hit
  if(!Array.isArray(a))return
  if(m.pos){
   if(a.length!==8||typeof a[4]!=='boolean'||!a.every((v,i)=>i===4||Number.isFinite(v)&&Math.abs(v)<=1e7))return
  }else if(a.length!==4||!a.every(Number.isFinite)||!Number.isInteger(a[0])||a[0]<0||a[0]>4294967295||!Number.isInteger(a[1])||a[1]<1||a[1]>100000)return
  for(const q of r.players)if(q!==p)send(q,m.pos?{id:p.id,pos:a}:{hit:a})
 }
}
wss.on('connection',p=>{
 Object.assign(p,{id:randomUUID(),alive:true,name:'Guest',lastChat:0})
 let budget=100,last=Date.now()
 p.on('pong',()=>p.alive=true)
 p.on('error',()=>p.terminate())
 p.on('close',()=>leave(p))
 p.on('message',(data,binary)=>{
  const now=Date.now()
  budget=Math.min(100,budget+(now-last)*0.05);last=now
  if(binary||--budget<0)return p.close(1008)
  let m
  try{m=JSON.parse(data)}catch{return p.close(1007)}
  if(m&&typeof m==='object')handle(p,m)
 })
 update(null)
})
setInterval(()=>{for(const p of wss.clients){if(!p.alive)p.terminate();else{p.alive=false;p.ping()}}},20000)
