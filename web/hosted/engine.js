import {engines, S3} from './release.js'
import {download} from './archives.js'

// Keep the compressed blocks independently so a reload can resume a large transfer.
export async function engine(build, tr) {
 const file = build.slice(2) + 'engine.bin'
 const {size, sha256} = engines[file]
 const bar = document.querySelector('aside progress')
 const label = document.querySelector('aside div')
 const bytes = new Uint8Array(size)
 let received = 0, cursor = 0, cache
 try { cache = await caches.open('sacred-engine-018') } catch {}
 const step = 1048576
 async function lane() {
  while (cursor < size) {
   const start = cursor
   cursor += step
   const end = Math.min(start + step, size) - 1
   const key = S3 + file + '?block=' + start + '&hash=' + sha256
   let data
   try { data = await (await cache?.match(key))?.arrayBuffer() } catch {}
   if (data?.byteLength !== end-start+1) {
    data = await download(file, start, end, size, './' + file)
    try { await cache?.put(key, new Response(data)) } catch {cache = null}
   }
   bytes.set(new Uint8Array(data), start)
   received += data.byteLength
   bar.max = size
   bar.value = received
   label.textContent = tr('Загрузка движка','Loading engine')+' · '+Math.floor(100*received/size)+'%'
  }
 }
 await Promise.all([lane(), lane(), lane(), lane()])
 const digest = new Uint8Array(await crypto.subtle.digest('SHA-256',bytes))
 if (Array.from(digest, b=>b.toString(16).padStart(2,'0')).join('') !== sha256) {
  await caches.delete('sacred-engine-018')
  throw Error(tr('Повреждён движок. Обновите страницу.','Engine download damaged. Reload this page.'))
 }
 label.textContent = tr('Подготовка Анкарии…','Preparing Ancaria…')
 bar.removeAttribute('value')
 return new Response(new Blob([bytes]).stream().pipeThrough(new DecompressionStream('gzip')),
                     {headers:{'Content-Type':'application/wasm'}})
}
