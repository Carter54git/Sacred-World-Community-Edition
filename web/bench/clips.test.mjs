// The clips taken out of the models' archive: `node --test web/bench/clips.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {clips} from '../clips-worker.js'

const u16 = value => { const out = Buffer.alloc(2); out.writeUInt16LE(value); return out }
const u32 = value => { const out = Buffer.alloc(4); out.writeUInt32LE(value); return out }

// A binary glTF of the JSON `root`.
function glb(root) {
  const json = Buffer.from(JSON.stringify(root))
  return Buffer.concat([Buffer.from('glTF'), u32(2), u32(20 + json.length), u32(json.length), Buffer.from('JSON'), json])
}

// A ZIP of `files`, each stored as it is, `padding` bytes in its local header; one named `packed` marked deflated.
function zip(files, padding) {
  const parts = [], directory = []
  let at = 0
  for (const [name, data] of files) {
    const named = Buffer.from(name), method = u16(name.includes('packed') ? 8 : 0)
    const local = Buffer.concat([u32(0x04034b50), u16(20), u16(0), method, Buffer.alloc(8), u32(data.length), u32(data.length), u16(named.length), u16(padding), named, Buffer.alloc(padding)])
    directory.push(Buffer.concat([u32(0x02014b50), Buffer.alloc(6), method, Buffer.alloc(8), u32(data.length), u32(data.length), u16(named.length), Buffer.alloc(12), u32(at), named]))
    parts.push(local, data)
    at += local.length + data.length
  }
  const all = Buffer.concat(directory)
  return new Blob([...parts, all, u32(0x06054b50), Buffer.alloc(8), u32(all.length), u32(at), u16(0)])
}

test('each model gives its clips by name and slots, and nothing more', async () => {
  const thief = {
    accessors: [{max: [1.5]}], nodes: [{}],
    animations: [{name: 'THIEF_IDLE', extras: {slots: [1, 14]}, channels: [{}], samplers: [{}]}, {name: 'THIEF_DIE'}],
  }
  for (const padding of [0, 13]) {
    const found = await clips(zip([
      ['models/models/0001-thief.glb', glb(thief)], ['models/models/0002-stone.glb', glb({})],
      ['models/models/0003-packed.glb', glb(thief)], ['models/models/broken.glb', Buffer.alloc(40)], ['models/readme.txt', Buffer.from('x')],
    ], padding))
    assert.deepEqual(Object.keys(found).sort(), ['models/models/0001-thief.glb', 'models/models/0002-stone.glb'])
    assert.deepEqual(JSON.parse(found['models/models/0001-thief.glb']),
      {animations: [{name: 'THIEF_IDLE', extras: {slots: [1, 14]}}, {name: 'THIEF_DIE', extras: {slots: []}}]})
  }
})
