// The player's converted archives copied into the browser's private storage (OPFS), which
// `archives.js` reads: from a folder the player picks, or from the server that offers them.
// The marker `ready` is written last, so that a copy broken off midway is never played.
export const FOLDER = 'sacred-assets'
export const NEEDED = ['data', 'world', 'models', 'ui', 'textures', 'sound', 'music']

async function absent(work) {
  try { return await work() } catch (error) {
    if (error.name === 'NotFoundError') return undefined
    throw error
  }
}
const root = () => navigator.storage.getDirectory()

// The archives stored, by name, and the world's SHA-256; undefined where none are complete.
export async function stored() {
  if (!navigator.storage?.getDirectory) return undefined
  return absent(async () => {
    const folder = await (await root()).getDirectoryHandle(FOLDER)
    const marker = await (await folder.getFileHandle('ready')).getFile()
    const files = new Map()
    for await (const [name, handle] of folder.entries())
      if (name.endsWith('.zip')) files.set(name, await handle.getFile())
    return {files, world: (await marker.text()).trim()}
  })
}

export async function forget() {
  await absent(async () => (await root()).removeEntry(FOLDER, {recursive: true}))
}

// `entries`: [{name, size, open: async () => ReadableStream}]; `progress(done, total)` in bytes.
async function copy(entries, progress) {
  const names = new Set(entries.map(entry => entry.name))
  const lacking = NEEDED.filter(name => !names.has(name + '.zip'))
  if (lacking.length) throw Error('No ' + lacking.map(name => name + '.zip').join(', '))
  const total = entries.reduce((sum, entry) => sum + entry.size, 0)
  await forget()
  const {quota = 0, usage = 0} = await navigator.storage.estimate()
  if (quota - usage < total) throw Error(`${Math.ceil(total / 1e6)} MB needed, ${Math.floor((quota - usage) / 1e6)} MB free`)
  const folder = await (await root()).getDirectoryHandle(FOLDER, {create: true})
  let done = 0
  for (const entry of entries) {
    const handle = await folder.getFileHandle(entry.name, {create: true})
    const count = new TransformStream({transform(part, out) {
      done += part.byteLength
      progress(done, total)
      out.enqueue(part)
    }})
    await (await entry.open()).pipeThrough(count).pipeTo(await handle.createWritable())
    const {size} = await handle.getFile()
    if (size !== entry.size) throw Error(`${entry.name}: ${size} bytes for ${entry.size}`)
  }
  const world = await (await folder.getFileHandle('world.zip')).getFile()
  const digest = new Uint8Array(await crypto.subtle.digest('SHA-256', await world.arrayBuffer()))
  const marker = await (await folder.getFileHandle('ready', {create: true})).createWritable()
  await marker.write([...digest].map(byte => byte.toString(16).padStart(2, '0')).join(''))
  await marker.close()
  if (!await navigator.storage.persist()) console.warn('The browser may drop the archives when the disk is short.')
}

// Copies the ZIPs lying in the picked folder itself or in its `assets`.
export function fromFolder(files, progress) {
  const zips = [...files].filter(file =>
    /^[\w-]+\.zip$/.test(file.name) && /^[^/]*\/(assets\/)?[^/]+$/.test(file.webkitRelativePath || '/' + file.name))
  return copy(zips.map(file => ({name: file.name, size: file.size, open: async () => file.stream()})), progress)
}

// Copies the archives that the page's own server lists.
export async function fromServer(progress) {
  const listed = Object.entries(await (await fetch('assets/archives.json')).json())
  return copy(listed.filter(([path]) => /^assets\/[\w-]+\.zip$/.test(path)).map(([path, size]) => ({
    name: path.slice(7), size,
    open: async () => {
      const answer = await fetch(path, {cache: 'no-store'})
      if (!answer.ok) throw Error(`${path}: HTTP ${answer.status}`)
      return answer.body
    },
  })), progress)
}
