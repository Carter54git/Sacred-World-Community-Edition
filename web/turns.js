// Gives the files that have come to the game one after another, a few milliseconds of them a frame.
// The game takes a file apart as soon as it is here, a creature's model in some ten milliseconds,
// and those of a new place come together: taken in one row they held a frame for a tenth of a second.

/// The time a frame has for the files, in milliseconds, past which the next waits for the next frame.
const FRAME = 8
/// The longest that a file waits for a frame, in milliseconds: a page that is hidden draws none.
const LONGEST = 100
/// The microtasks by which the game has done with a file that was given to it, with some to spare.
const STEPS = 12

export function install(scope = globalThis) {
  const stats = scope.sacredTurns = {taken: 0, waits: 0}
  const waiting = []
  let running = false
  // Until the next frame has been drawn, or for as long as a hidden page is let wait.
  const drawn = () => new Promise(done => {
    scope.requestAnimationFrame(() => scope.setTimeout(done, 0))
    scope.setTimeout(done, LONGEST)
  })
  async function run() {
    running = true
    while (waiting.length) {
      const start = scope.performance.now()
      // In one row: between two tasks of the page a whole frame may lie.
      while (waiting.length && scope.performance.now() - start < FRAME) {
        stats.taken++
        waiting.shift()()
        for (let i = 0; i < STEPS; i++) await null
      }
      stats.waits++
      await drawn()
    }
    running = false
  }
  scope.sacredTurn = () => new Promise(done => {
    waiting.push(done)
    if (!running) run()
  })
}
