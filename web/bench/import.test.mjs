// The check of an archive before it is copied: `node --test web/bench/import.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {whole} from '../import.js'

// A ZIP of `data` bytes, a directory of `directory` bytes and a comment.
function zip(data, directory, comment = '') {
  const bytes = Buffer.alloc(data + directory + 22)
  if (directory) bytes.writeUInt32LE(0x02014b50, data)
  const end = data + directory
  bytes.writeUInt32LE(0x06054b50, end)
  bytes.writeUInt32LE(directory, end + 12)
  bytes.writeUInt32LE(data, end + 16)
  bytes.writeUInt16LE(comment.length, end + 20)
  return Buffer.concat([bytes, Buffer.from(comment)])
}

test('a ZIP is whole with its directory and its end', async () => {
  const made = zip(100000, 60)
  assert.equal(await whole(new Blob([made])), true)
  assert.equal(await whole(new Blob([zip(1000, 60, 'a comment')])), true)
  assert.equal(await whole(new Blob([zip(0, 0)])), true)
  assert.equal(await whole(new Blob([made.subarray(0, 70000)])), false)
  // Its beginning lost: the directory is not where it says.
  assert.equal(await whole(new Blob([made.subarray(500)])), false)
  assert.equal(await whole(new Blob(['not a ZIP'])), false)
  assert.equal(await whole(new Blob([])), false)
})
