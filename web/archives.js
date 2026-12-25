import {hold, stored} from './import.js'
// The asset archives for the engine: the player's own ZIPs in the browser's private storage
// (OPFS, `import.js`), else the local server's by byte ranges. The engine asks for bytes in three
// ways: `sacredLoad` waits without holding the frame, `sacredReady` tells whether they are here
// and starts to load them, and `sacredRange` answers at once, waiting for the network only where
// the hero arrives in a place that nothing loaded ahead.
const BLOCK = 256 * 1024
// 256 MB of the archives' bytes, the least recently used dropped first.
const MOST = 1024
export async function mount() {
  // Held first: a copy under way in another tab ends before the archives are listed.
  const own = await hold().then(stored).catch(error => { console.warn('The private storage:', error); return undefined })
  const files = own && new Map([...own.files].map(([name, file]) => ['assets/' + name, file]))
  const lengths = files
    ? new Map([...files].map(([name, file]) => [name, file.size]))
    : new Map(Object.entries(await (await fetch('assets/archives.json')).json()))
  const stats = globalThis.sacredArchiveStats = {source: files ? 'opfs' : 'server', loads: 0, bytes: 0, waits: 0, waitMs: 0, slowest: 0}
  const length = name => {
    const n = lengths.get(name)
    if (n === undefined) throw Error('No archive ' + name)
    return n
  }
  async function bytes(name, start, end) {
    stats.loads++
    stats.bytes += end - start
    let data
    if (files) data = await files.get(name).slice(start, end).arrayBuffer()
    else {
      const answer = await fetch(name, {headers: {Range: `bytes=${start}-${end - 1}`}})
      if (answer.status !== 206) throw Error(`${name}: HTTP ${answer.status}`)
      data = await answer.arrayBuffer()
    }
    if (data.byteLength !== end - start) throw Error(`${name}: ${data.byteLength} bytes for ${end - start}`)
    return new Uint8Array(data)
  }
  // The same, the page standing meanwhile.
  function bytesNow(name, start, end) {
    const began = performance.now()
    const request = new XMLHttpRequest()
    const url = files ? URL.createObjectURL(files.get(name).slice(start, end)) : name
    request.open('GET', url, false)
    request.overrideMimeType('text/plain; charset=x-user-defined')
    if (!files) request.setRequestHeader('Range', `bytes=${start}-${end - 1}`)
    request.send()
    if (files) URL.revokeObjectURL(url)
    const text = request.responseText, data = new Uint8Array(end - start)
    if (text.length !== data.length) {
      // Bytes that begin as a byte order mark are decoded by it, whatever the charset asked for:
      // the first byte apart is no mark.
      if (request.status >= 300 || data.length < 2) throw Error(`${name}: ${text.length} bytes for ${data.length}`)
      data.set(bytesNow(name, start, start + 1))
      data.set(bytesNow(name, start + 1, end), 1)
      return data
    }
    for (let i = 0; i < data.length; i++) data[i] = text.charCodeAt(i)
    const took = performance.now() - began
    stats.waits++
    stats.waitMs += took
    stats.slowest = Math.max(stats.slowest, took)
    return data
  }

  // The archives' directories and the small archives whole, held for good.
  const held = new Map()
  await Promise.all([...lengths].map(async ([name, size]) => {
    const tail = size <= 16 << 20 ? size : 4 << 20
    held.set(name, {start: size - tail, data: await bytes(name, size - tail, size)})
  }))

  const blocks = new Map(), coming = new Map()
  const key = (name, block) => name + ':' + block
  function keep(id, data) {
    blocks.delete(id)
    blocks.set(id, data)
    if (blocks.size > MOST) blocks.delete(blocks.keys().next().value)
  }
  function fetchBlock(name, block) {
    const id = key(name, block)
    let load = coming.get(id)
    if (!load) {
      const start = block * BLOCK
      load = bytes(name, start, Math.min(start + BLOCK, length(name)))
        .then(data => { keep(id, data); return data })
        .finally(() => coming.delete(id))
      coming.set(id, load)
    }
    return load
  }
  const inHeld = (name, offset) => offset >= held.get(name).start
  function missing(name, offset, size) {
    const list = []
    if (size && !inHeld(name, offset))
      for (let block = Math.floor(offset / BLOCK); block * BLOCK < offset + size; block++)
        if (!blocks.has(key(name, block))) list.push(block)
    return list
  }

  globalThis.sacredPaths = dir => [...lengths.keys()].filter(name => name.slice(0, name.lastIndexOf('/')) === dir).sort().join('\n')
  globalThis.sacredLength = length
  globalThis.sacredReady = (name, offset, size) => {
    const list = missing(name, offset, size)
    for (const block of list) fetchBlock(name, block).catch(() => {})
    return !list.length
  }
  globalThis.sacredLoad = async (name, offset, size) => {
    // Again where a block was dropped while another came; the read after it loads what is left.
    for (let tries = 0; tries < 3; tries++) {
      const list = missing(name, offset, size)
      if (!list.length) return
      await Promise.all(list.map(block => fetchBlock(name, block)))
    }
  }
  globalThis.sacredRange = (name, offset, size) => {
    if (offset + size > length(name)) throw RangeError(name)
    if (inHeld(name, offset)) {
      const {start, data} = held.get(name)
      return data.subarray(offset - start, offset - start + size)
    }
    // The blocks that are not here, in as few requests as their runs.
    const list = missing(name, offset, size), here = new Map()
    // Those that are here, held first: keeping the new ones may drop them.
    for (let block = Math.floor(offset / BLOCK); block * BLOCK < offset + size; block++) {
      const id = key(name, block), data = blocks.get(id)
      if (data) { keep(id, data); here.set(block, data) }
    }
    for (let i = 0; i < list.length;) {
      let j = i + 1
      while (j < list.length && list[j] === list[j - 1] + 1) j++
      const start = list[i] * BLOCK
      const data = bytesNow(name, start, Math.min((list[j - 1] + 1) * BLOCK, length(name)))
      for (let k = i; k < j; k++) {
        const part = data.slice((k - i) * BLOCK, (k - i + 1) * BLOCK)
        here.set(list[k], part)
        keep(key(name, list[k]), part)
      }
      i = j
    }
    const out = new Uint8Array(size)
    for (let block = Math.floor(offset / BLOCK); block * BLOCK < offset + size; block++) {
      const start = block * BLOCK, data = here.get(block)
      const from = Math.max(offset, start), to = Math.min(offset + size, start + data.length)
      out.set(data.subarray(from - start, to - start), from - offset)
    }
    return out
  }
  globalThis.sacredAtlasBegin = () => 0
  globalThis.sacredAtlasPoll = () => undefined
  globalThis.sacredAtlasCancel = () => {}
  // The sprites' pages decoded by a worker, where the index fits the world's archive.
  const world = 'assets/world.zip'
  if (![...lengths.keys()].some(name => name.startsWith('assets/overlays/')))
    import('./atlas/stream.js')
      .then(({install}) => install(length(world),
        (offset, size) => missing(world, offset, size).length ? null : globalThis.sacredRange(world, offset, size),
        own?.world, (offset, size) => globalThis.sacredLoad(world, offset, size)))
      .catch(error => console.warn('The sprites are decoded without the worker:', error.message))
}
