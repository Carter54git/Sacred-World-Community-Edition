const $=s=>document.querySelector(s)
const modal=$('dialog'),body=$('#content')
const defaults={cache:'',volume:100,fullscreen:false}
const prefs=()=>({...defaults,...JSON.parse(localStorage.getItem('sacred-options')||'{}')})
const vault=import('./vault.js')
const prefix=hero=>hero?'profile/heroes/':'profile/saves/'
const key=(hero,i)=>prefix(hero)+(hero?'hero':'GAME')+String(i).padStart(2,'0')+(hero?'.ron':'.sav')
const report=e=>alert(e.message||String(e))
let urls=[],epoch=0
function open(title){
 epoch++
 urls.forEach(URL.revokeObjectURL);urls=[]
 body.replaceChildren()
 $('h2').textContent=title
 if(!modal.open)modal.showModal()
 modal.scrollTop=0
}
function add(parent,tag,text,fn){
 const el=document.createElement(tag)
 el.textContent=text
 if(fn)el.onclick=()=>Promise.resolve().then(fn).catch(report)
 parent.append(el)
 return el
}
async function refresh(){
 const rows=await (await vault).list()
 $('#saves span').textContent=rows.filter(x=>x.path.startsWith(prefix(false))).length
 $('#heroes span').textContent=rows.filter(x=>x.path.startsWith(prefix(true))).length+' / 8'
 return rows
}
async function library(hero){
 const {describe,edit}=await vault
 const all=await refresh()
 open(hero?'Персонажи':'Сохранения')
 const cur=epoch
 const files=all.filter(x=>x.path.startsWith(prefix(hero))).sort((a,b)=>hero?a.path.localeCompare(b.path):b.time-a.time)
 add(body,'p',hero?'Сохраните героя из кампании кнопкой «В герои». Затем выберите его в новой игре. Доступно восемь слотов.':'Для загрузки откройте меню игры. F9 создаёт быстрое сохранение, F8 его загружает. Скачайте резервную копию перед очисткой данных браузера.')
 async function importData(bytes,isHero,slot){
  await describe(bytes,isHero)
  let i=slot??(isHero?0:1)
  if(slot==null)while(all.some(x=>x.path===key(isHero,i)))i++
  if(isHero&&i>=8)throw Error('Все слоты заняты. Скачайте копию героя и освободите слот.')
  await edit(key(isHero,i),bytes)
  await library(isHero)
 }
 function picker(slot){
  const input=document.createElement('input')
  input.type='file';input.accept=hero?'.ron':'.sav'
  input.onchange=async()=>{
   try{
    const f=input.files[0]
    if(!f)return
    if(f.size>(hero?8:64)*1048576||!f.name.toLowerCase().endsWith(input.accept))throw Error('Выберите файл OpenSacred '+input.accept+' допустимого размера.')
    await importData(new Uint8Array(await f.arrayBuffer()),hero,slot)
   }catch(e){report(e)}
  }
  input.click()
 }
 if(!hero)add(body,'button','Импортировать .sav',()=>picker())
 if(!files.length&&!hero)add(body,'p','Здесь появятся ваши сохранения после первой записи в игре.')
 for(const [i,row] of (hero?Array.from({length:8},(_,n)=>files.find(x=>x.path===key(true,n))):files).entries()){
  if(cur!==epoch)return
  const item=add(body,'article','')
  if(!row){
   add(item,'div','Слот '+(i+1)+' · Свободен')
   add(item,'button','Загрузить .ron',()=>picker(i))
   continue
  }
  const {data,path,time}=row
  let info
  try{info=await describe(data,hero)}catch(e){console.warn(e)}
  if(cur!==epoch)return
  if(info?.picture){
   const img=add(item,'img','')
   img.src=URL.createObjectURL(new Blob([info.picture],{type:'image/png'}));urls.push(img.src)
  }
  const name=path.split('/').pop()
  const block=add(item,'div','')
  add(block,'strong',(hero?(i+1)+' · ':'')+(info?.name||name))
  add(block,'small',[info?.hero,info?.type,info?.level&&'Ур. '+info.level].filter(Boolean).join(' · '))
  add(block,'small',new Date(time).toLocaleString('ru-RU')+' · '+Math.ceil(data.length/1024)+' КБ')
  if(info?.character)add(item,'button','В герои',async()=>importData(await info.character(),true))
  add(item,'button','Скачать',()=>{
   const a=document.createElement('a')
   a.download=name;a.href=URL.createObjectURL(new Blob([data]));a.click()
   setTimeout(()=>URL.revokeObjectURL(a.href),30000)
  })
  add(item,'button','Удалить',async()=>{
   if(confirm('Удалить «'+(info?.name||name)+'» из браузера?')){
    await edit(path,null,time);await library(hero)
   }
  }).className='danger'
 }
}
$('#saves').onclick=()=>library(false).catch(report)
$('#heroes').onclick=()=>library(true).catch(report)
$('#settings').onclick=()=>{
 open('Настройки')
 body.append($('#options').content.cloneNode(true))
 const vol=$('#volume'),cache=$('#cache'),full=$('#fullscreen')
 vol.oninput=()=>$('output').value=vol.value+'%'
 const display=p=>{vol.value=p.volume;vol.oninput();cache.value=p.cache;full.checked=p.fullscreen}
 display(prefs())
 $('#reset').onclick=()=>display(defaults)
 $('#apply').onclick=()=>{
  localStorage.setItem('sacred-options',JSON.stringify({volume:+vol.value,cache:cache.value,fullscreen:full.checked}))
  modal.close()
 }
}
$('#play').onclick=()=>{
 const cache=prefs().cache
 location.href='game.html'+(cache?'?'+cache:'')
}
addEventListener('pageshow',()=>refresh().catch(report))
try{
 const files=await (await fetch('assets/archives.json')).json()
 const ready=['data','world','models','ui','textures','sound','music'].every(n=>files['assets/'+n+'.zip'])
 $('#status').textContent=!ready?'Подготовьте файлы игры по инструкции README':navigator.gpu?'Игра готова к запуску':'Нужен браузер с WebGPU'
 $('#play').disabled=!ready||!navigator.gpu
}catch{$('#status').textContent='Запустите локальный сервер OpenSacred'}
