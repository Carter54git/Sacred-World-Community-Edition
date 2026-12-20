export const emscripten_date_now=()=>Date.now()
export function __cxa_throw(ptr,type){
 throw new Error('Uncaught Luau C++ exception '+type+' at '+ptr)
}
function dstOffset(year){
 const offsets=[0,6].map(m=>new Date(year,m,1).getTimezoneOffset())
 return Math.max(...offsets)
}
function tm(time,ptr,local){
 const original=new Date(Number(time)*1000)
 if(!Number.isFinite(+original))return 1
 const offset=local?original.getTimezoneOffset():0
 const date=new Date(+original-offset*60000)
 const year=date.getUTCFullYear()
 const jan=new Date(+date)
 jan.setUTCMonth(0,1)
 const values=[date.getUTCSeconds(),date.getUTCMinutes(),date.getUTCHours(),
 date.getUTCDate(),date.getUTCMonth(),year-1900,date.getUTCDay(),
 Math.round((date-jan)/86400000),Number(local&&offset<dstOffset(year)),-60*offset,0]
 new Int32Array(globalThis.sacredMemory().buffer,ptr,11).set(values)
 return 0
}
export const _gmtime_js=(s,p)=>tm(s,p,false)
export const _localtime_js=(s,p)=>tm(s,p,true)
export function _tzset_js(zone,dst,stdName,dstName){
 const buf=globalThis.sacredMemory().buffer
 const year=new Date().getFullYear()
 const std=dstOffset(year)
 const ints=new Int32Array(buf)
 ints[zone>>>2]=std*60
 ints[dst>>>2]=Number([0,6].some(m=>new Date(year,m,1).getTimezoneOffset()!==std))
 for(const addr of [stdName,dstName]){
  const name=Intl.DateTimeFormat().resolvedOptions().timeZone || 'UTC'
  new Uint8Array(buf,addr,17).set(new TextEncoder().encode(name.slice(0,16)+'\0'))
 }
}
export function fd_write(fd,ptr,count,out){
 if(fd!==1 && fd!==2)return 8
 const b=globalThis.sacredMemory().buffer,words=new Uint32Array(b)
 let text='',total=0
 for(let i=0;i<count;i++){
  const j=(ptr>>>2)+2*i,n=words[j+1]
  text+=new TextDecoder().decode(new Uint8Array(b,words[j],n))
  total+=n
 }
 words[out>>>2]=total
 console[fd===1?'log':'error'](text)
 return 0
}
export function clock_time_get(id,precision,ptr){
 const ms=id===0?Date.now():performance.now()
 new DataView(globalThis.sacredMemory().buffer).setBigUint64(ptr,BigInt(Math.floor(ms*1e6)),true)
 return 0
}
export const fd_close=()=>8
export const fd_seek=()=>70
