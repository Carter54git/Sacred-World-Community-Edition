// Takes the clips' names and motion slots out of the models of a `models.zip`: `clips.js`.

const u16 = (view, at) => view.getUint16(at, true), u32 = (view, at) => view.getUint32(at, true)
/// The models read at once.
const AT_ONCE = 8

/// The files of the ZIP `file` that it stores as they are: their paths and where they lie.
export async function entries(file) {
  const part = async (from, to) => new DataView(await file.slice(from, to).arrayBuffer())
  const tail = Math.min(file.size, 22 + 0xffff), end = await part(file.size - tail, file.size)
  let at = tail - 22
  while (at >= 0 && u32(end, at) !== 0x06054b50) at--
  if (at < 0) throw Error('No directory in the archive')
  const size = u32(end, at + 12), start = u32(end, at + 16)
  if (size === 0xffffffff || start === 0xffffffff) throw Error('A ZIP64 archive')
  const all = await part(start, start + size), text = new TextDecoder(), found = []
  for (let at = 0; at < size;) {
    const named = u16(all, at + 28)
    const name = text.decode(new Uint8Array(all.buffer, at + 46, named)).replaceAll('\\', '/')
    if (!u16(all, at + 10)) found.push({name, header: u32(all, at + 42)})
    at += 46 + named + u16(all, at + 30) + u16(all, at + 32)
  }
  return found
}

/// The clips of the glTF's JSON `root`, as much of it as `motions::Slots` reads.
export const clipsOf = root => ({
  animations: (root.animations ?? []).map(({name, extras}) => ({name, extras: {slots: extras?.slots ?? []}})),
})

/// The clips of each model of `file`, by its path, as JSON.
export async function clips(file) {
  const models = {}, queue = (await entries(file)).filter(({name}) => name.endsWith('.glb'))
  async function work() {
    for (let entry; (entry = queue.pop());) {
      const head = new DataView(await file.slice(entry.header, entry.header + 30).arrayBuffer())
      const from = entry.header + 30 + u16(head, 26) + u16(head, 28)
      const start = new DataView(await file.slice(from, from + 20).arrayBuffer())
      // `glTF`, then the chunk `JSON`.
      if (u32(start, 0) !== 0x46546c67 || u32(start, 16) !== 0x4e4f534a) continue
      const json = await file.slice(from + 20, from + 20 + u32(start, 12)).text()
      models[entry.name] = JSON.stringify(clipsOf(JSON.parse(json)))
    }
  }
  await Promise.all(Array.from({length: AT_ONCE}, work))
  return models
}

if (globalThis.WorkerGlobalScope) onmessage = ({data}) =>
  clips(data).then(models => postMessage({models}), error => postMessage({error: error.message}))
