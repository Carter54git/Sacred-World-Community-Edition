// The sprites' places read from an archive's directory: `node web/bench/atlas.test.mjs`.
import assert from 'node:assert/strict'
import {indexOf, pagesOf} from '../atlas/stream.js'

// Three entries, the second deflated, after 100 bytes that are not at hand.
const files = [['world/sprites/7.ktx2', 0, 40, 12], ['world/sprites/8.ktx2', 8, 30, 0], ['world/sprites/123.ktx2', 0, 50, 3]]
let at = 100
const parts = [], entries = []
for (const [name, method, length, extra] of files) {
  entries.push([name, method, length, at])
  at += 30 + name.length + extra + length
}
const directory = at
for (const [name, method, length, local] of entries) {
  const head = Buffer.alloc(46)
  head.writeUInt32LE(0x02014b50, 0)
  head.writeUInt16LE(method, 10)
  head.writeUInt32LE(length, 20)
  head.writeUInt16LE(name.length, 28)
  head.writeUInt32LE(local, 42)
  parts.push(head, Buffer.from(name))
}
const end = Buffer.alloc(22)
end.writeUInt32LE(0x06054b50, 0)
end.writeUInt16LE(files.length, 10)
end.writeUInt32LE(directory, 16)
const tail = {start: directory - 5, data: new Uint8Array(Buffer.concat([Buffer.alloc(5), ...parts, end]))}
const index = indexOf(tail)
assert.deepEqual([...index], [[7, [100 + 30 + 20 + 12, 40]], [123, [directory - 50, 50]]])
assert.throws(() => indexOf({...tail, start: directory + 5}))

assert.deepEqual(pagesOf([64, 2, 7, 0, 8, 123, 16, 24, 32, 1, 7, 0, 0], index), [
  {height: 64, entries: [[7, 0, 8], [123, 16, 24]], size: 90}, {height: 32, entries: [[7, 0, 0]], size: 40}])
assert.equal(pagesOf([64, 1, 8, 0, 0], index), undefined)
assert.equal(pagesOf([], index), undefined)
console.log('ok')
