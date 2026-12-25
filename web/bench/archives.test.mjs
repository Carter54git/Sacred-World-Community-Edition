// The archive reader against a small archive in memory: `node web/bench/archives.test.mjs`.
import assert from 'node:assert/strict'

const size = 300 * 1024 * 1024, name = 'assets/world.zip'
const bytes = new Uint8Array(size)
for (let i = 0; i < size; i += 997) bytes[i] = i
const BLOCK = 256 * 1024
for (const [block, mark] of [[3, [0xff, 0xfe]], [5, [0xfe, 0xff]], [7, [0xef, 0xbb, 0xbf]]]) bytes.set(mark, block * BLOCK)
const span = range => /bytes=(\d+)-(\d+)/.exec(range).slice(1).map(Number)
globalThis.fetch = async (url, options) => {
  if (url === 'assets/archives.json') return {json: async () => ({[name]: size})}
  if (!options?.headers) return {ok: false, status: 404}
  const [from, to] = span(options.headers.Range)
  return {status: 206, arrayBuffer: async () => bytes.slice(from, to + 1).buffer}
}
// Decodes as a browser does: a byte order mark goes before the charset asked for.
globalThis.XMLHttpRequest = class {
  open() {}
  overrideMimeType() {}
  setRequestHeader(_, range) { this.range = range }
  send() {
    const [from, to] = span(this.range), data = bytes.subarray(from, to + 1)
    this.status = 206
    const mark = data[0] === 0xff && data[1] === 0xfe ? 'utf-16le' : data[0] === 0xfe && data[1] === 0xff ? 'utf-16be' : data[0] === 0xef && data[1] === 0xbb && data[2] === 0xbf ? 'utf-8' : null
    this.responseText = mark ? new TextDecoder(mark).decode(data) : {length: data.length, charCodeAt: i => data[i]}
  }
}
Object.defineProperty(globalThis, 'navigator', {value: {}, configurable: true})
console.warn = () => {}
const {mount} = await import('../archives.js')
await mount()
const check = (from, length) => assert.ok(Buffer.compare(sacredRange(name, from, length), bytes.subarray(from, from + length)) === 0, `${from}+${length}`)
for (const block of [3, 5, 7]) check(block * BLOCK, BLOCK)
check(2 * BLOCK + 11, 7 * BLOCK)
// Past the cache's size: blocks that are here are dropped by those that come.
for (let block = 0; block < 1100; block++) check(block * BLOCK + 5, 100)
check(1050 * BLOCK, 130 * BLOCK)
check(70 * BLOCK, 100 * BLOCK)
check(size - 100, 100)
await sacredLoad(name, 200 * BLOCK, 3 * BLOCK)
assert.ok(sacredReady(name, 200 * BLOCK, 3 * BLOCK))
assert.throws(() => sacredRange(name, size - 5, 10))
const into = new Uint8Array(3 * BLOCK)
sacredInto(name, 5 * BLOCK - 7, into)
assert.ok(Buffer.compare(into, bytes.subarray(5 * BLOCK - 7, 8 * BLOCK - 7)) === 0)
assert.equal(sacredClips('models/models/a.glb'), undefined)
console.log('ok')
