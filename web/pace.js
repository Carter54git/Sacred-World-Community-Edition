// Keeps the frames that wait for the graphics card few. The browser takes the frames of WebGPU as
// fast as the page makes them, however far the card is behind: up to a second of them queued, by
// which the picture came late after the controls, and any call stood still once the queue was full.

/// The frames sent whose drawing has not ended, past which the next frame waits.
const MOST = 6
/// The longest that a frame waits, in milliseconds, whatever the card says.
const LONGEST = 250

export function pace(scope = globalThis) {
  const stats = scope.sacredPace = {frames: 0, waits: 0, sent: 0}
  const ask = scope.requestAnimationFrame.bind(scope), drop = scope.cancelAnimationFrame.bind(scope)
  let queue = null, submitted = false
  const submit = scope.GPUQueue.prototype.submit
  scope.GPUQueue.prototype.submit = function (buffers) {
    queue = this
    submitted = true
    return submit.call(this, buffers)
  }
  const done = () => { stats.sent-- }
  // By the number the page has of a frame asked for, the browser's, new each time it waits.
  const asked = new Map()
  function frame(id, callback, since) {
    asked.set(id, ask(now => {
      // Not woken by the card's end of a frame: the browser tells of several at once.
      if (stats.sent >= MOST && now - (since ?? now) < LONGEST) {
        stats.waits++
        frame(id, callback, since ?? now)
        return
      }
      asked.delete(id)
      submitted = false
      try {
        callback(now)
      } finally {
        if (submitted) {
          stats.frames++
          stats.sent++
          queue.onSubmittedWorkDone().then(done, done)
        }
      }
    }))
  }
  let last = 0
  scope.requestAnimationFrame = callback => {
    frame(++last, callback)
    return last
  }
  scope.cancelAnimationFrame = id => {
    if (asked.has(id)) drop(asked.get(id))
    asked.delete(id)
  }
}
