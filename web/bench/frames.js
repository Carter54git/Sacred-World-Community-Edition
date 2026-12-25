// The frame measurements' probe, the page's first script: the time between frames, the time the
// main thread spends in each, the synchronous requests and the long tasks. `bench.start()`, then
// `bench.stop()` answers the figures.
globalThis.bench = (() => {
  const raf = window.requestAnimationFrame.bind(window)
  const open = XMLHttpRequest.prototype.open, send = XMLHttpRequest.prototype.send
  let on = false, gaps = [], work = [], sync = [], tasks = [], last = 0, began = 0
  window.requestAnimationFrame = callback => raf(time => {
    const start = performance.now()
    try { callback(time) } finally {
      // An engine's frame, not a pacing callback that only asks for the next one.
      const took = performance.now() - start
      if (on && took > 1) work.push(took)
    }
  })
  const tick = time => {
    if (on) {
      if (last) gaps.push(time - last)
      last = time
    }
    raf(tick)
  }
  raf(tick)
  XMLHttpRequest.prototype.open = function (method, url, async = true, ...rest) {
    this.benchSync = async === false
    return open.call(this, method, url, async, ...rest)
  }
  XMLHttpRequest.prototype.send = function (...args) {
    const start = performance.now()
    try { return send.apply(this, args) } finally {
      if (on && this.benchSync) sync.push(performance.now() - start)
    }
  }
  new PerformanceObserver(list => {
    if (on) for (const entry of list.getEntries()) tasks.push(entry.duration)
  }).observe({entryTypes: ['longtask']})
  const round = n => Math.round(n * 10) / 10
  const figures = list => {
    const sorted = [...list].sort((a, b) => a - b)
    const at = share => round(sorted[Math.min(sorted.length - 1, Math.floor(sorted.length * share))] ?? 0)
    return {median: at(0.5), p95: at(0.95), p99: at(0.99), most: at(1)}
  }
  const pause = ms => new Promise(done => setTimeout(done, ms))
  function press(code, key) {
    const canvas = document.querySelector('canvas')
    canvas.focus()
    for (const type of ['keydown', 'keyup'])
      canvas.dispatchEvent(new KeyboardEvent(type, {code, key, bubbles: true, cancelable: true}))
  }
  return {
    // The route every build is measured by: a place not loaded, a stay in it, a run over sectors.
    measure() {
      return this.route([['god on', 1], ['fly on', 1], ['sector 45,45', 8], ['time 12:00', 8], ['go +220,+0', 25]])
    },
    // Runs a command of the game's console: opened, typed and closed again.
    async run(command) {
      press('Backquote', '`')
      await pause(300)
      for (const key of command) { press('KeyA', key); await pause(20) }
      press('Enter', 'Enter')
      await pause(200)
      press('Backquote', '`')
      // Closed and opened again in one frame, it would stay closed for the next command.
      await pause(300)
    },
    // Runs `commands`, each [command, seconds measured after it]; answers the figures of each.
    async route(commands) {
      const all = {}
      for (const [command, seconds] of commands) {
        this.start()
        await this.run(command)
        await pause(seconds * 1000)
        all[command] = this.stop()
      }
      return this.result = all
    },
    start() { gaps = []; work = []; sync = []; tasks = []; last = 0; began = performance.now(); on = true },
    stop() {
      on = false
      const over = limit => gaps.filter(gap => gap > limit).length
      return {
        seconds: round((performance.now() - began) / 1000), frames: work.length,
        gap: figures(gaps), work: figures(work), over34: over(34), over50: over(50), over100: over(100),
        longMs: round(tasks.reduce((a, b) => a + b, 0)), workOver33: work.filter(ms => ms > 33).length,
        syncRequests: sync.length, syncMs: round(sync.reduce((a, b) => a + b, 0)), longTasks: tasks.length,
      }
    },
  }
})()
