// The page's limit of the frames that wait for the graphics card: `node --test web/bench/pace.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {pace} from '../pace.js'

// A browser whose frames and whose card's ends of frames the test brings on.
function browser() {
  const frames = new Map(), ends = []
  let last = 0
  class GPUQueue {
    submit() {}
    onSubmittedWorkDone() { return new Promise(resolve => ends.push(resolve)) }
  }
  const scope = {
    GPUQueue,
    requestAnimationFrame: call => { frames.set(++last, call); return last },
    cancelAnimationFrame: id => frames.delete(id),
  }
  pace(scope)
  const queue = new GPUQueue()
  let drawn = 0
  const draw = () => { drawn++; queue.submit([]); scope.requestAnimationFrame(draw) }
  return {
    scope, ends, draw, drawn: () => drawn,
    frame(now) { const calls = [...frames.values()]; frames.clear(); for (const call of calls) call(now) },
  }
}

test('a frame waits while the card is behind, and goes on as it ends one', async () => {
  const page = browser()
  page.scope.requestAnimationFrame(page.draw)
  for (let n = 0; n < 10; n++) page.frame(n)
  assert.equal(page.drawn(), 6)
  page.ends.shift()()
  await Promise.resolve()
  page.frame(11)
  page.frame(12)
  assert.equal(page.drawn(), 7)
})

test('a frame does not wait for ever', () => {
  const page = browser()
  page.scope.requestAnimationFrame(page.draw)
  for (let n = 0; n < 10; n++) page.frame(n)
  page.frame(1000)
  assert.equal(page.drawn(), 7)
})

test('a waiting frame is dropped by the number it was asked under', () => {
  const page = browser()
  page.scope.requestAnimationFrame(page.draw)
  for (let n = 0; n < 6; n++) page.frame(n)
  let ran = false
  const id = page.scope.requestAnimationFrame(() => { ran = true })
  page.frame(7)
  page.frame(8)
  page.scope.cancelAnimationFrame(id)
  page.frame(1000)
  assert.equal(ran, false)
})
