// The files' turns: `node --test web/bench/turns.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {install} from '../turns.js'

// A page whose time, timers and frames the test brings on.
function page() {
  let now = 0
  const frames = [], timers = []
  const scope = {
    performance: {now: () => now},
    requestAnimationFrame: call => frames.push(call),
    setTimeout: (call, ms) => timers.push([call, ms]),
  }
  install(scope)
  const settled = async () => { for (let i = 0; i < 200; i++) await null }
  const fire = kept => { for (const [call] of timers.splice(0).filter(kept)) call() }
  return {
    settled,
    async frame() { for (const call of frames.splice(0)) call(); fire(([, ms]) => !ms); await settled() },
    async late() { fire(() => true); await settled() },
    file: (took, done) => scope.sacredTurn().then(() => null).then(() => { now += took; done() }),
  }
}

test('files take their turns in their order, a frame no more than its time and one', async () => {
  const it = page(), taken = []
  for (let i = 0; i < 7; i++) it.file(3, () => taken.push(i))
  await it.settled()
  assert.deepEqual(taken, [0, 1, 2])
  await it.frame()
  assert.deepEqual(taken, [0, 1, 2, 3, 4, 5])
  await it.frame()
  assert.deepEqual(taken, [0, 1, 2, 3, 4, 5, 6])
})

test('a page without frames goes on', async () => {
  const it = page(), taken = []
  for (let i = 0; i < 2; i++) it.file(20, () => taken.push(i))
  await it.settled()
  assert.deepEqual(taken, [0])
  await it.late()
  assert.deepEqual(taken, [0, 1])
})

test('a file that comes while none waits is taken at once, one that comes in a full frame by the next', async () => {
  const it = page(), taken = []
  it.file(10, () => taken.push('a'))
  await it.settled()
  it.file(1, () => taken.push('b'))
  await it.settled()
  assert.deepEqual(taken, ['a'])
  await it.frame()
  assert.deepEqual(taken, ['a', 'b'])
  await it.frame()
  it.file(1, () => taken.push('c'))
  await it.settled()
  assert.deepEqual(taken, ['a', 'b', 'c'])
})
