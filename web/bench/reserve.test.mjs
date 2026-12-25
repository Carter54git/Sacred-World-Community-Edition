// The memory taken at the start: `node --test web/bench/reserve.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {install, reserve} from '../reserve.js'

function allocator(room) {
  const taken = [], freed = []
  return {
    taken, freed,
    __wbindgen_malloc(size) { if (size > room) throw Error('unreachable'); taken.push(size); return 8 },
    __wbindgen_free(at, size) { freed.push(size) },
  }
}

test('what is taken is given back, a part of it where there is less', () => {
  const whole = allocator(4096)
  assert.equal(reserve(whole, 4096), true)
  assert.deepEqual([whole.taken, whole.freed], [[4096], [4096]])
  const part = allocator(1500)
  assert.equal(reserve(part, 4096), true)
  assert.deepEqual([part.taken, part.freed], [[1024], [1024]])
  assert.equal(reserve(allocator(10), 4096), false)
})

test("the game's module alone is reserved for, before its maker has it", async () => {
  const exports = allocator(Infinity)
  const other = {instance: {exports: {}}}, game = {instance: {exports}}
  const makers = {instantiateStreaming: async made => made, instantiate: async made => made}
  const scope = {WebAssembly: {...makers}}
  install(scope)
  assert.equal(await scope.WebAssembly.instantiate(other), other)
  assert.equal(await scope.WebAssembly.instantiateStreaming(game), game)
  assert.equal(exports.freed.length, 1)
  assert.deepEqual(scope.WebAssembly, makers)
})
