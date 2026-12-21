import {list,describe} from './vault.js?v=party1'
export function setupParty(flush,t){
 // Keep DOM controls visible when winit requests fullscreen on the canvas.
 document.querySelector('canvas').requestFullscreen=options=>document.documentElement.requestFullscreen(options)
 const panel=document.createElement('section')
 panel.id='party'
 panel.hidden=true
 document.body.append(panel)
 const classes='Seraphim Gladiator Mage WoodElf DarkElf Daemon Dwarf Vampiress'.split(' ')
 const labels=t('Серафим|Гладиатор|Боевой маг|Лесная эльфийка|Тёмный эльф|Демонесса|Гном|Вампиресса',classes.join('|')).split('|')
 panel.innerHTML=`
 <div id="hall">
 <h2>${t('Открытый Интернет','Open Internet')} · <small>${t('Кооператив · тест','Co-op · test')}</small></h2>
 <div id="desk"><div>
 <label>${t('Персонаж','Character')}<select id="pick"></select></label>
 <input id="nick" maxlength="20" placeholder="${t('Имя героя','Hero name')}">
 <select id="kind"></select>
 <label>${t('Пароль комнаты','Room password')}<input type="password" autocomplete="off" id="pass" maxlength="48" placeholder="${t('Необязательно','Optional')}"></label>
 <hr>
 <input id="title" maxlength="32" value="${t('Анкария','Ancaria')}">
 <select id="difficulty"><option>${t('Бронза','Bronze')}</option><option>${t('Серебро','Silver')}</option></select>
 <select id="limit">${[4,3,2].map(n=>'<option value="'+n+'">'+t('Мест','Slots')+' · '+n+'</option>').join('')}</select>
 <button id="create">${t('Создать игру','Create game')}</button>
 </div><div><h3>${t('Игры','Games')}</h3><div id="games"></div></div></div>
 <div id="group" hidden><h3 id="heading"></h3><div id="members"></div><button id="ready"></button></div>
 </div>
 <div id="bar" hidden><div id="vitals"></div>
 <button id="save">${t('Сохранить','Save')}</button>
 <button id="follow">${t('К ведущему','Follow host')}</button>
 <button id="talk">${t('Чат','Chat')}</button></div>
 <div id="chat"><div id="log"></div>
 <form><input maxlength="160" id="line" placeholder="${t('Сообщение · Enter','Message · Enter')}"></form></div>
 <footer><span id="status"></span><button id="back">${t('Назад','Back')}</button></footer>`
 const $=s=>panel.querySelector('#'+s)
 for(const event of ['keypress','keydown','keyup','pointerdown','pointerup','mousedown','mouseup','wheel','click'])panel.addEventListener(event,e=>e.stopPropagation())
 classes.forEach((c,i)=>$('kind').add(new Option(labels[i],c)))
 let ws,state={},heroes=[],pending='',active=false,save=false,follow=false,stop=false,hits=[],key,metadata,last=0,draw=0
 const status=s=>$('status').textContent=s
 const send=m=>{if(ws?.readyState===1)ws.send(JSON.stringify(m))}
 const set=(id,fn)=>$(id).onclick=fn
 function message(s){
  const log=$('log')
  const row=document.createElement('div')
  row.textContent=s;log.append(row)
  if(log.children.length>50)log.firstChild.remove()
  log.scrollTop=log.scrollHeight
 }
 function choose(){
  const h=heroes[$('pick').value]
  for(const id of ['nick','kind'])$(id).disabled=!!h
  $('difficulty').disabled=!!h?.world
  if(h){
   $('nick').value=h.name
   $('kind').value=h.type
   if(h.world)$('difficulty').selectedIndex=Number(h.silver)
  }
  $('create').textContent=h?.world?t('Продолжить мир','Resume world'):t('Создать игру','Create game')
 }
 $('pick').onchange=choose
 async function library(){
  const files=await list()
  heroes=[]
  $('pick').replaceChildren(new Option(t('Новый герой','New hero'),'-1'))
  for(const f of files){
   const m=f.path.match(/^profile\/(?:heroes\/hero0([0-7])|party\/NET(\d+))\.ron$/)
   if(!m)continue
   try{
    const h=await describe(f.data,true)
    if(!classes.includes(h.type))continue

    const world=m[2]&&files.some(x=>x.path==='profile/saves/NET'+m[2]+'.sav')
    const title=[h.name,labels[classes.indexOf(h.type)],h.level,world?t('Мир','World'):'',m[2]?new Date(f.time).toLocaleString():''].filter(Boolean).join(' · ')
    $('pick').add(new Option(title,heroes.length))
    heroes.push({...h,path:f.path,slot:m[1]?Number(m[1]):8,world,key:Number(m[2]),silver:!!f.silver})
   }catch(e){console.warn(e)}
  }
  choose()
 }
 function enter(join){
  const h=heroes[$('pick').value]
  key=h?.key&&(!h.world||!join)?h.key:crypto.getRandomValues(new Uint32Array(1))[0]
  if(h?.slot===8)globalThis.sacredPartySelect(h.path)
  metadata={name:$('nick').value.trim(),class:$('kind').value,slot:h?.slot??null,key}
  send({...metadata,key:undefined,slot:undefined,join,create:!join,title:$('title').value,pass:$('pass').value,
   max:Number($('limit').value),silver:!!$('difficulty').selectedIndex,resume:!!h?.world&&!join})
 }

 function render(m){
  const {players,room,self}=m
  if(state.room?.id!==room?.id)$('log').replaceChildren()
  state=m
  if(active)return
  const me=players.find(p=>p.id===self)
  $('desk').hidden=!!room
  $('group').hidden=!room
  status(t('В сети','Online')+' · '+players.length)
  if(!room){
   $('games').textContent=m.rooms.length?'':t('Пока нет игр. Создайте первую.','No games yet. Create one.')
   for(const r of m.rooms){
    const b=document.createElement('button')
    b.textContent=[r.locked?'⚿':'',r.title,r.count+'/'+r.max,$('difficulty').options[+r.silver].text,r.started?t('В игре','Playing'):''].filter(Boolean).join(' · ')
    b.disabled=r.started||r.count>=r.max
    b.onclick=()=>enter(r.id)
    $('games').append(b)
   }
   return
  }
  $('heading').textContent=room.title+' · '+players.length+'/'+room.max
  $('members').textContent=players.map(p=>(p.host?'♛ ':p.ready?'✓ ':'… ')+p.name+' · '+labels[classes.indexOf(p.class)]).join('\n')
  $('ready').textContent=me.host?t('Начать игру','Start game'):me.ready?t('Отменить готовность','Not ready'):t('Готов','Ready')
  set('ready',()=>send(me.host?{start:true}:{ready:!me.ready}))
  if(room.started){
   active=true;save=false;stop=false;hits=[];follow=false;last=performance.now()
   metadata={...metadata,host:me.host,leader:players.find(p=>p.host).class,silver:room.silver,resume:room.resume}
   pending=JSON.stringify(metadata)
   panel.className='playing'
   $('hall').hidden=$('chat').hidden=true
   $('bar').hidden=false;$('follow').hidden=me.host
   $('back').textContent=t('Выйти','Leave')
   status(t('Загрузка…','Loading…'))
   document.querySelector('canvas').focus()
  }
 }
 function close(){
  if(ws){ws.onclose=ws.onmessage=null;ws.close();ws=null}
  panel.hidden=true;active=false;pending='';state={};stop=false;save=false
 }
 function open(){
  if(!panel.hidden)return
  panel.hidden=false;panel.className=''
  $('bar').hidden=$('group').hidden=true
  $('desk').hidden=$('hall').hidden=$('chat').hidden=false
  $('back').textContent=t('Назад','Back')
  $('log').replaceChildren();$('games').replaceChildren();$('vitals').replaceChildren()
  library().catch(e=>status(e.message))
  status(t('Подключение…','Connecting…'))
  ws=new WebSocket('wss://lobby.rgc.zone/sacred-v1')
  ws.onclose=()=>{status(t('Связь потеряна','Disconnected'));if(active){save=true;stop=true}}
  ws.onmessage=e=>{
   const m=JSON.parse(e.data)
   if(m.error)status(({password:t('Неверный пароль','Wrong password'),ready:t('Нужно двое готовых игроков','Need two ready players'),hero:t('Введите имя','Enter a name'),title:t('Назовите игру','Name your game'),full:t('Игра недоступна','Game unavailable')})[m.error]||m.error)
   else if(m.ended){if(active){save=true;stop=true}}
   else if(m.players){if(!active||m.room)render(m)}
   else if(m.pos){const p=state.players?.find(p=>p.id===m.id);if(p)p.pos=m.pos}
   else if(m.hit&&hits.length<64)hits.push(m.hit)
   else if(m.chat){message(m.name+' · '+m.chat);if(active&&$('chat').hidden)$('talk').textContent=t('Чат •','Chat •')}
  }
 }
 set('create',()=>enter())
 set('save',()=>save=true)
 set('follow',()=>follow=true)
 set('talk',()=>{$('chat').hidden=!$('chat').hidden;$('talk').textContent=t('Чат','Chat');if(!$('chat').hidden)$('line').focus()})
 set('back',()=>{if(active){save=true;stop=true}else if(state.room)send({leave:true});else close()})
 panel.querySelector('form').onsubmit=e=>{e.preventDefault();send({chat:$('line').value});$('line').value=''}
 let exit=false
 globalThis.sacredParty=msg=>{
  if(msg==='open'){open();return ''}
  if(msg==='poll'){const out=pending;pending='';return out}
  if(msg==='left'){close();exit=false;return ''}
  const data=JSON.parse(msg)
  if(data.error){alert(data.error);close();return ''}
  if('saved' in data){
   globalThis.sacredPartyCommit(data.saved,metadata.silver)
   const leaving=stop
   stop=false
   if(!data.saved){status(data.problem);if(leaving){stop=true;save=true}}
   else flush().then(ok=>{
    if(ok){

     status(t('Сохранено','Saved')+' · '+new Date().toLocaleTimeString())
     if(leaving)exit=true
    }else status(t('Ошибка записи','Write failed'))
   })
   return ''
  }
  if(!active)return ''
  if(data.hit){send(data);return ''}
  const now=performance.now()
  if(state.room&&ws?.readyState===1)send({pos:data.pos})
  const players=state.players.filter(p=>p.id!==state.self&&p.pos)
  if(now-draw>400){
   draw=now
   if($('status').textContent.endsWith('…'))status(state.room.title)
   $('vitals').textContent=players.map(p=>p.name+' · '+p.pos[7]+'   ♥ '+p.pos[5]+'/'+p.pos[6]).join('\n')
  }
  if(now-last>90000)save=true
  // Both scripts place the heroes on the right floor. A plain teleport drops
  // a nearby guest to ground level inside buildings. Move only on request.
  const out=JSON.stringify({players:players.map(p=>({...p,host:p.host&&follow})),hits,follow,save,stop:exit})
  if(save)last=now
  save=false;hits=[];follow=false
  return out
 }
 addEventListener('pagehide',close,{once:true})
 if(new URLSearchParams(location.search).has('online'))open()
}
