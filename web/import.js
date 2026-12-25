import {write as writeClips} from './clips.js'
// The player's converted archives copied into the browser's private storage (OPFS), which
// `archives.js` reads: from a folder the player picks, or from the server that offers them.
// The marker `ready` is written last, so that a copy broken off midway is never played.
// A new copy goes into the folder that holds none, and the one before goes once it is complete.
const FOLDERS = ['sacred-assets', 'sacred-assets-2']
export const NEEDED = ['data', 'world', 'models', 'ui', 'textures', 'sound', 'music']

async function absent(work) {
  try { return await work() } catch (error) {
    if (error.name === 'NotFoundError') return undefined
    throw error
  }
}
const root = () => navigator.storage.getDirectory()

// Why a copy did not come about, for the page to tell: `kind` and what it names.
export class ImportError extends Error {
  constructor(kind, about = {}) {
    super(`${kind} ${JSON.stringify(about)}`)
    Object.assign(this, {kind, about})
  }
}

// The archives are changed by one page at a time, and by none while a game reads them.
const LOCK = 'sacred-assets'
const alone = work => navigator.locks.request(LOCK, {ifAvailable: true}, lock => {
  if (!lock) throw new ImportError('busy')
  return work()
})
// Keeps the archives as they are for as long as this page is open.
export const hold = () => new Promise(held =>
  navigator.locks.request(LOCK, {mode: 'shared'}, () => { held(); return new Promise(() => {}) }))

// Whether `file` ends as a whole ZIP does: with the record of its directory, the directory before it.
export async function whole(file) {
  const tail = Math.min(file.size, 22 + 0xffff)
  const end = new DataView(await file.slice(file.size - tail).arrayBuffer())
  for (let at = tail - 22; at >= 0; at--) {
    if (end.getUint32(at, true) !== 0x06054b50) continue
    const size = end.getUint32(at + 12, true), start = end.getUint32(at + 16, true)
    // ZIP64 tells them elsewhere.
    if (size === 0xffffffff || start === 0xffffffff) return true
    if (start + size > file.size - tail + at) return false
    if (!size) return true
    return new DataView(await file.slice(start, start + 4).arrayBuffer()).getUint32(0, true) === 0x02014b50
  }
  return false
}

// The archives stored, by name, and the world's SHA-256; undefined where none are complete.
export async function stored() {
  if (!navigator.storage?.getDirectory) return undefined
  for (const name of FOLDERS) {
    const found = await read(name)
    if (found) return found
  }
}
const read = name => absent(async () => {
  const folder = await (await root()).getDirectoryHandle(name)
  const marker = await (await folder.getFileHandle('ready')).getFile()
  const files = new Map()
  for await (const [name, handle] of folder.entries())
    if (name.endsWith('.zip')) files.set(name, await handle.getFile())
  return {name, folder, files, world: (await marker.text()).trim()}
})

// Every folder but the one named.
async function clear(kept) {
  const all = await root()
  for (const name of FOLDERS) if (name !== kept) await absent(() => all.removeEntry(name, {recursive: true}))
}
export const forget = () => alone(() => clear())

// Removes what a copy broken off left: it takes gigabytes and is never played.
export async function sweep() {
  try {
    await alone(async () => clear((await stored())?.name))
  } catch (error) {
    if (error.kind !== 'busy') throw error
  }
}

// `entries`: [{name, size, open: async () => ReadableStream}]; `progress(done, total)` in bytes.
async function copyAlone(entries, progress) {
  const names = new Set(entries.map(entry => entry.name))
  const lacking = NEEDED.filter(name => !names.has(name + '.zip'))
  if (lacking.length) throw new ImportError('lacking', {names: lacking.map(name => name + '.zip'), all: lacking.length === NEEDED.length})
  for (const {name, file} of entries) if (file && !await whole(file)) throw new ImportError('damaged', {name})
  const total = entries.reduce((sum, entry) => sum + entry.size, 0)
  const old = (await stored())?.name, name = FOLDERS.find(name => name !== old)
  await clear(old)
  const {quota = 0, usage = 0} = await navigator.storage.estimate()
  const free = quota - usage
  if (free < total) throw new ImportError('room', {needed: total, free, old: !!old})
  try {
    await fill(name, entries, total, progress)
  } catch (error) {
    await clear(old).catch(() => {})
    throw error.name === 'QuotaExceededError' ? new ImportError('room', {needed: total, old: !!old}) : error
  }
  // One that will not go now goes by the next sweep.
  await clear(name).catch(() => {})
  if (!await navigator.storage.persist()) console.warn('The browser may drop the archives when the disk is short.')
}
const copy = (entries, progress) => alone(() => copyAlone(entries, progress))

async function fill(name, entries, total, progress) {
  const folder = await (await root()).getDirectoryHandle(name, {create: true})
  let done = 0
  for (const entry of entries) {
    const handle = await folder.getFileHandle(entry.name, {create: true})
    const count = new TransformStream({transform(part, out) {
      done += part.byteLength
      progress(done, total)
      out.enqueue(part)
    }})
    await (await entry.open()).pipeThrough(count).pipeTo(await handle.createWritable())
    const file = await handle.getFile()
    if (file.size !== entry.size || !await whole(file)) throw new ImportError('damaged', {name: entry.name})
  }
  const world = await (await folder.getFileHandle('world.zip')).getFile()
  const models = await (await folder.getFileHandle('models.zip')).getFile()
  // Without them the game reads the models themselves.
  const clips = writeClips(folder, models).catch(error => console.warn('The clips are not read:', error.message))
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', await world.arrayBuffer()))
  await clips
  const marker = await (await folder.getFileHandle('ready', {create: true})).createWritable()
  await marker.write([...digest].map(byte => byte.toString(16).padStart(2, '0')).join(''))
  await marker.close()
}

// Copies the ZIPs lying in the picked folder itself or in its `assets`.
export function fromFolder(files, progress) {
  const zips = [...files].filter(file =>
    /^[\w-]+\.zip$/.test(file.name) && /^[^/]*\/(assets\/)?[^/]+$/.test(file.webkitRelativePath || '/' + file.name))
  // The original's own folder: its files are first to be converted.
  if (!zips.length && [...files].some(file => file.name.toLowerCase() === 'sacred.exe')) return Promise.reject(new ImportError('original'))
  return copy(zips.map(file => ({name: file.name, size: file.size, file, open: async () => file.stream()})), progress)
}

// Copies the archives that the page's own server lists.
export async function fromServer(progress) {
  const answer = await fetch('assets/archives.json')
  const listed = answer.ok ? Object.entries(await answer.json()) : []
  if (!listed.length) throw new ImportError('server')
  return copy(listed.filter(([path]) => /^assets\/[\w-]+\.zip$/.test(path)).map(([path, size]) => ({
    name: path.slice(7), size,
    open: async () => {
      const answer = await fetch(path, {cache: 'no-store'})
      if (!answer.ok) throw Error(`${path}: HTTP ${answer.status}`)
      return answer.body
    },
  })), progress)
}
