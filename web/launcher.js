const english=localStorage.getItem('sacred-language')==='en'
const tr=(ru,en)=>english?en:ru
const $=s=>document.querySelector(s)
document.documentElement.lang=english?'en':'ru'
if(english){
 for(const root of [document,$('#options').content,$('#storage').content,$('#history').content]){
  for(const el of root.querySelectorAll('[data-en]'))el.firstChild.data=el.dataset.en
 }
 $('#close').setAttribute('aria-label','Close')
}
for(const button of document.querySelectorAll('.language button')){
 button.setAttribute('aria-pressed',String(button.lang===document.documentElement.lang))
 button.onclick=()=>{
  if(button.lang===document.documentElement.lang)return
  localStorage.setItem('sacred-language',button.lang)
  location.reload()
 }
}
const modal=$('dialog'),body=$('#content')
const defaults={fps:60,cache:'',volume:100,scale:100,smooth:false,webgl:false,fullscreen:false}
const prefs=()=>({...defaults,...JSON.parse(localStorage.getItem('sacred-options')||'{}')})
const portrait=new Image()
portrait.onload=()=>document.body.classList.add('portrait')
portrait.src='skin/vampire.jpg'
const vault=import('./vault.js?v=party1')
const prefix=hero=>hero?'profile/heroes/':'profile/saves/'
const key=(hero,i)=>prefix(hero)+(hero?'hero':'GAME')+String(i).padStart(2,'0')+(hero?'.ron':'.sav')
const report=e=>alert(e.message||String(e))
let urls=[],epoch=0
function open(title){
 modal.className=title===tr('Персонажи',"Characters")?'roster':title===tr('Настройки',"Settings")?'options':'library'
 if(modal.className==='roster'&&!$('.cave').childElementCount){
  for(let n=1;n<=12;n++){
   const tile=new Image()
   tile.alt=''
   tile.src='skin/gui_char_'+String(n).padStart(2,'0')+'.png'
   $('.cave').append(tile)
  }
 }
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
 open(hero?tr('Персонажи',"Characters"):tr('Сохранения',"Saved Games"))
 const cur=epoch
 const files=all.filter(x=>x.path.startsWith(prefix(hero))).sort((a,b)=>hero?a.path.localeCompare(b.path):b.time-a.time)
 add(body,'p',hero?tr('Сохраните героя из кампании кнопкой «В герои». Затем выберите его в новой игре. Доступно восемь слотов.',"Use “Copy to characters” on a saved game, then choose the hero in a new campaign. Eight slots are available."):tr('Для загрузки откройте меню игры. F9 создаёт быстрое сохранение, F8 его загружает. Скачайте резервную копию перед очисткой данных браузера.',"Load a save from the game menu. F9 saves and F8 loads a quicksave. Download backups before clearing browser data."))
 async function importData(bytes,isHero,slot){
  await describe(bytes,isHero)
  let i=slot??(isHero?0:1)
  if(slot==null)while(all.some(x=>x.path===key(isHero,i)))i++
  if(isHero&&i>=8)throw Error(tr('Все слоты заняты. Скачайте копию героя и освободите слот.',"All slots are full. Download a backup and free a slot."))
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
    if(f.size>(hero?8:64)*1048576||!f.name.toLowerCase().endsWith(input.accept))throw Error(tr('Выберите файл OpenSacred ',"Choose an OpenSacred ")+input.accept+tr(' допустимого размера.'," file within the size limit."))
    await importData(new Uint8Array(await f.arrayBuffer()),hero,slot)
   }catch(e){report(e)}
  }
  input.click()
 }
 if(!hero)add(body,'button',tr('Импортировать .sav',"Import .sav"),()=>picker())
 if(!files.length&&!hero)add(body,'p',tr('Здесь появятся ваши сохранения после первой записи в игре.',"Your saved games will appear here after you save in the game."))
 for(const [i,row] of (hero?Array.from({length:8},(_,n)=>files.find(x=>x.path===key(true,n))):files).entries()){
  if(cur!==epoch)return
  const item=add(body,'article','')
  if(!row){
   add(item,'div',tr('Слот ',"Slot ")+(i+1)+tr(' · Свободен'," · Empty"))
   add(item,'button',tr('Загрузить .ron',"Import .ron"),()=>picker(i))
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
  add(block,'small',[info?.hero,info?.type,info?.level&&tr('Ур. ',"Lv. ")+info.level].filter(Boolean).join(' · '))
  add(block,'small',new Date(time).toLocaleString(english?'en-US':'ru-RU')+' · '+Math.ceil(data.length/1024)+tr(' КБ'," KB"))
  if(info?.character)add(item,'button',tr('В герои',"Copy to characters"),async()=>importData(await info.character(),true))
  add(item,'button',tr('Скачать',"Download"),()=>{
   const a=document.createElement('a')
   a.download=name;a.href=URL.createObjectURL(new Blob([data]));a.click()
   setTimeout(()=>URL.revokeObjectURL(a.href),30000)
  })
  add(item,'button',tr('Удалить',"Delete"),async()=>{
   if(confirm(tr('Удалить «',"Delete “")+(info?.name||name)+tr('» из браузера?',"” from this browser?"))){
    await edit(path,null,time);await library(hero)
   }
  }).className='danger'
 }
}
$('#saves').onclick=()=>library(false).catch(report)
$('#heroes').onclick=()=>library(true).catch(report)
$('#settings').onclick=()=>{
 open(tr('Настройки',"Settings"))
 body.append($('#options').content.cloneNode(true))
 const fps=$('#fps'),vol=$('#volume'),cache=$('#cache'),scale=$('#scale'),smooth=$('#smooth'),webgl=$('#webgl'),full=$('#fullscreen')
 vol.oninput=()=>$('output').value=vol.value+'%'
 const display=p=>{fps.value=p.fps;vol.value=p.volume;vol.oninput();cache.value=p.cache;scale.value=p.scale;smooth.checked=p.smooth;webgl.checked=p.webgl;full.checked=p.fullscreen}
 display(prefs())
 $('#reset').onclick=()=>display(defaults)
 $('#apply').onclick=()=>{
  localStorage.setItem('sacred-options',JSON.stringify({fps:+fps.value,volume:+vol.value,cache:cache.value,scale:+scale.value,smooth:smooth.checked,webgl:webgl.checked,fullscreen:full.checked}))
  modal.close()
 }
}
// Why the game's files were not copied, in the player's words.
function told(error){
 const {kind,about={}}=error,gb=bytes=>(bytes/1e9).toFixed(1)+tr(' ГБ',' GB')
 if(kind==='original')return tr('Это папка самой игры. Сначала преобразуйте её конвертером OpenSacred, затем выберите папку с готовыми архивами.','This is the original game. Convert it with the OpenSacred converter first, then choose the folder with the finished archives.')
 if(kind==='lacking')return about.all?tr('В этой папке нет архивов игры. Выберите папку assets, которую создал конвертер.','This folder holds no game archives. Choose the assets folder made by the converter.'):tr('В папке не хватает файлов: ','The folder lacks: ')+about.names.join(', ')
 if(kind==='damaged')return tr('Файл повреждён или скопирован не полностью: ','The file is damaged or incomplete: ')+about.name
 if(kind==='room')return tr('Браузеру не хватает места на диске. Нужно ','The browser lacks disk space. Needed: ')+gb(about.needed)+(about.free===undefined?'':tr(', свободно ',', free: ')+gb(Math.max(0,about.free)))+(about.old?tr('. Прежняя копия цела; чтобы освободить место, сначала удалите её.','. The copy you have is untouched; delete it first to make room.'):'')
 if(kind==='server')return tr('На этом сервере нет файлов игры. Выберите папку на своём компьютере.','This server has no game files. Choose a folder on your computer.')
 if(kind==='busy')return tr('Файлы заняты: закройте вкладку с игрой или дождитесь конца копирования в другой вкладке.','The files are in use: close the tab with the game, or wait for the copy in another tab to end.')
 return error.message
}
$('#files').onclick=async()=>{
 open(tr('Файлы игры','Game Files'))
 body.append($('#storage').content.cloneNode(true))
 const {stored,forget,fromFolder,fromServer}=await import('./import.js')
 const state=body.querySelector('.state'),bar=body.querySelector('progress'),input=body.querySelector('input')
 const buttons=[...body.querySelectorAll('.actions button')]
 const show=async()=>{
  const own=await stored()
  const size=own?[...own.files.values()].reduce((sum,file)=>sum+file.size,0):0
  state.textContent=own?tr('В браузере: ','In the browser: ')+(size/1e9).toFixed(1)+tr(' ГБ',' GB'):tr('В браузере архивов нет','No archives in the browser')
  body.querySelector('.drop').hidden=!own
 }
 const run=async work=>{
  buttons.forEach(button=>button.disabled=true)
  bar.hidden=false;bar.value=0
  try{
   await work((done,total)=>{bar.max=total;bar.value=done;state.textContent=Math.floor(done/total*100)+'%'})
   await show()
  }catch(error){state.textContent=told(error)}
  bar.hidden=true
  buttons.forEach(button=>button.disabled=false)
  ready()
 }
 // Emptied first: the same folder picked again would be no change.
 body.querySelector('.pick').onclick=()=>{input.value='';input.click()}
 input.onchange=()=>input.files.length&&run(progress=>fromFolder(input.files,progress))
 body.querySelector('.server').onclick=()=>run(fromServer)
 body.querySelector('.drop').onclick=()=>confirm(tr('Удалить архивы игры из браузера? Сохранения останутся.','Delete the game archives from the browser? Saves stay.'))&&run(forget)
 await show()
}
$('#changelog').onclick=()=>{
 open(tr('История изменений','Change Log'))
 modal.className='history'
 body.append($('#history').content.cloneNode(true))
 body.scrollTop=0
}
$('#play').onclick=()=>{
 const cache=prefs().cache
 location.href='game.html'+(cache?'?'+cache:'')
}
addEventListener('pageshow',()=>refresh().catch(report))
// Whether the browser can draw the game, by either of its two builds.
const drawn=!!navigator.gpu||!!document.createElement('canvas').getContext('webgl2')
// Whether the game can start: its archives in the browser or on the server, and WebGPU or WebGL 2.
async function ready(){
 const {stored,NEEDED}=await import('./import.js')
 let names=[...(await stored().catch(()=>undefined))?.files.keys()??[]]
 if(!names.length)names=await fetch('assets/archives.json').then(r=>r.json()).then(all=>Object.keys(all).map(path=>path.slice(7)),()=>[])
 const all=NEEDED.every(name=>names.includes(name+'.zip'))
 $('#status').textContent=!all?tr('Добавьте файлы игры в разделе «Файлы игры»','Add your game files under Game Files'):drawn?'':tr('Нужен браузер с WebGPU или WebGL 2','A browser with WebGPU or WebGL 2 is required')
 $('#play').disabled=!all||!drawn
}
ready().catch(report)
import('./import.js').then(({sweep})=>sweep()).catch(error=>console.warn('What a broken copy left:',error.message))

// Button strip from the three original pieces used by the character screen.
const sheet=new Image()
sheet.onload=()=>{
 const strip=document.createElement('canvas')
 strip.width=132;strip.height=36
 strip.getContext('2d').drawImage(sheet,1,39,132,36,0,0,132,36)
 document.documentElement.style.setProperty('--button','url('+strip.toDataURL()+')')
}
sheet.src='skin/gui_main_12.png'
