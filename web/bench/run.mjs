// Measures a build in a Chrome of its own, over the DevTools protocol: the route of frames.js,
// then a CPU profile of the main thread by function. The display's refresh rate does not hold it.
//
// node web/bench/run.mjs <url of game.html> <chrome.exe> <empty profile dir> [--names <unstripped.wasm>] [--shot <out.png>] [--steady <seconds> [--passes]] [--skip <pass>] [--inject <script.js>] [--own] [--at <commands by ;>] [--trace <command> [--for <seconds>]] [--cpu <out.cpuprofile>]
import {spawn} from 'node:child_process'
import {readFileSync, writeFileSync} from 'node:fs'

const [url, chrome, profile, ...rest] = process.argv.slice(2)
const option = name => rest.includes(name) ? rest[rest.indexOf(name) + 1] : undefined
const pause = ms => new Promise(done => setTimeout(done, ms))
const child = spawn(chrome, ['--headless=new', '--remote-debugging-port=0', `--user-data-dir=${profile}`,
  '--no-first-run', '--no-default-browser-check', '--window-size=1280,800', '--force-device-scale-factor=1.25',
  '--enable-unsafe-webgpu', '--disable-gpu-vsync', '--disable-frame-rate-limit', '--autoplay-policy=no-user-gesture-required', 'about:blank'], {stdio: ['ignore', 'ignore', 'pipe']})
const address = await new Promise((done, fail) => {
  let text = ''
  child.stderr.on('data', part => {
    text += part
    const found = /ws:\/\/[^\s]+/.exec(text)
    if (found) done(found[0])
  })
  child.on('exit', () => fail(Error('Chrome went: ' + text)))
})
const socket = new WebSocket(address)
await new Promise(done => socket.onopen = done)
let last = 0, session
const waiting = new Map(), errors = []
let inWorld = false
// Chrome's own trace, the graphics process's work in it: `--trace … --chrome <file>`.
const traced = []
let tracingOver
socket.onmessage = ({data}) => {
  const {id, result, error, method, params} = JSON.parse(data)
  if (id) { const {done, fail} = waiting.get(id); waiting.delete(id); error ? fail(Error(error.message)) : done(result) }
  else if (method === 'Tracing.dataCollected') traced.push(...params.value)
  else if (method === 'Tracing.tracingComplete') tracingOver()
  else if (method === 'Runtime.exceptionThrown') errors.push(params.exceptionDetails.exception?.description ?? params.exceptionDetails.text)
  else if (method === 'Log.entryAdded' && /warning|error/.test(params.entry.level) && !/404/.test(params.entry.text)) errors.push(params.entry.text)
  else if (method === 'Runtime.consoleAPICalled' && params.type === 'log') {
    const text = params.args.map(arg => arg.value ?? '').join(' ')
    if (/ sector \d+,\d+: /.test(text)) inWorld = true
    if (/ERROR|did not load/.test(text)) errors.push(text)
  } else if (method === 'Runtime.consoleAPICalled' && params.type === 'error') errors.push(params.args.map(arg => arg.value ?? arg.description).join(' '))
}
const send = (method, params = {}, sessionId = session) => new Promise((done, fail) => {
  waiting.set(++last, {done, fail})
  socket.send(JSON.stringify({id: last, method, params, sessionId: sessionId ?? undefined}))
})
const run = async expression => {
  const {result, exceptionDetails} = await send('Runtime.evaluate', {expression, awaitPromise: true, returnByValue: true})
  if (exceptionDetails) throw Error(exceptionDetails.exception?.description ?? exceptionDetails.text)
  return result.value
}

// The functions' names by index, of the module before its names were dropped.
function names(path) {
  const bytes = readFileSync(path), found = new Map()
  let at = 8
  const leb = () => { let value = 0, shift = 0, byte; do { byte = bytes[at++]; value += (byte & 127) * 2 ** shift; shift += 7 } while (byte > 127); return value }
  while (at < bytes.length) {
    const kind = bytes[at++], end = leb() + at
    if (kind === 0) {
      const length = leb(), title = bytes.toString('utf8', at, at += length)
      if (title === 'name') while (at < end) {
        const part = bytes[at++], stop = leb() + at
        if (part === 1) for (let left = leb(); left; left--) { const index = leb(), size = leb(); found.set(index, bytes.toString('utf8', at, at += size)) }
        at = stop
      }
    }
    at = end
  }
  return found
}

// Times every pass on the GPU by timestamps: `gpuPasses(frames)` answers the milliseconds a frame
// by the pass's label, target and size.
const passes = `(() => {
  const ask = GPUAdapter.prototype.requestDevice, view = GPUTexture.prototype.createView
  const targets = new WeakMap()
  let device, on = false, queries, used = 0, names = []
  GPUAdapter.prototype.requestDevice = async function (wants = {}) {
    device = await ask.call(this, {...wants, requiredFeatures: [...new Set([...wants.requiredFeatures ?? [], 'timestamp-query'])]})
    queries = device.createQuerySet({type: 'timestamp', count: 4096})
    return device
  }
  GPUTexture.prototype.createView = function (...args) { const made = view.apply(this, args); targets.set(made, this); return made }
  for (const kind of ['beginRenderPass', 'beginComputePass']) {
    const begin = GPUCommandEncoder.prototype[kind]
    GPUCommandEncoder.prototype[kind] = function (wants = {}) {
      if (on && used < 4094 && !wants.timestampWrites) {
        const part = [...wants.colorAttachments ?? []].find(Boolean)?.view ?? wants.depthStencilAttachment?.view
        const target = targets.get(part)
        names.push((wants.label || kind) + (target ? ' ' + target.width + 'x' + target.height + ' ' + target.format + ' x' + target.sampleCount : ''))
        wants = {...wants, timestampWrites: {querySet: queries, beginningOfPassWriteIndex: used, endOfPassWriteIndex: used + 1}}
        used += 2
      }
      return begin.call(this, wants)
    }
  }
  globalThis.gpuPasses = async frames => {
    used = 0; names = []; on = true
    for (let i = 0; i < frames; i++) await new Promise(done => requestAnimationFrame(done))
    on = false
    await new Promise(done => setTimeout(done, 500))
    const size = used * 8
    const solved = device.createBuffer({size, usage: GPUBufferUsage.QUERY_RESOLVE | GPUBufferUsage.COPY_SRC})
    const read = device.createBuffer({size, usage: GPUBufferUsage.MAP_READ | GPUBufferUsage.COPY_DST})
    const work = device.createCommandEncoder()
    work.resolveQuerySet(queries, 0, used, solved, 0)
    work.copyBufferToBuffer(solved, 0, read, 0, size)
    device.queue.submit([work.finish()])
    await read.mapAsync(GPUMapMode.READ)
    const times = new BigUint64Array(read.getMappedRange()), sums = {}
    names.forEach((name, i) => {
      const found = sums[name] ??= {ms: 0, count: 0}
      found.ms += Number(times[i * 2 + 1] - times[i * 2]) / 1e6
      found.count++
    })
    return Object.entries(sums).map(([name, {ms, count}]) => [name, ms / frames, count / frames]).sort((a, b) => b[1] - a[1])
  }
})()`

// Prints what the main thread does for `ms`.
async function profileFor(ms) {
  await send('Profiler.enable')
  await send('Profiler.setSamplingInterval', {interval: 500})
  await send('Profiler.start')
  await pause(ms)
  const {profile: cpu} = await send('Profiler.stop')
  if (option('--cpu')) writeFileSync(option('--cpu'), JSON.stringify(cpu))
  const named = option('--names') ? names(option('--names')) : new Map()
  const nodes = new Map(cpu.nodes.map(node => [node.id, node])), own = new Map(), whole = new Map(), parent = new Map()
  for (const node of cpu.nodes) for (const id of node.children ?? []) parent.set(id, node.id)
  const label = node => {
    const index = /^wasm-function\[(\d+)\]$/.exec(node.callFrame.functionName)
    return (index && named.get(+index[1])) || node.callFrame.functionName || '(anonymous)'
  }
  let total = 0
  cpu.samples.forEach((id, i) => {
    const took = cpu.timeDeltas[i] / 1000, name = label(nodes.get(id))
    total += took
    own.set(name, (own.get(name) ?? 0) + took)
    const seen = new Set()
    for (let at = id; at; at = parent.get(at)) { const n = label(nodes.get(at)); if (!seen.has(n)) { seen.add(n); whole.set(n, (whole.get(n) ?? 0) + took) } }
  })
  const top = (map, count) => [...map].sort((a, b) => b[1] - a[1]).slice(0, count).map(([name, ms]) => `${(ms / total * 100).toFixed(1).padStart(5)}%  ${name}`).join('\n')
  console.log(`profile of ${Math.round(total)} ms\nown time\n${top(own, 45)}\nwith callees\n${top(whole, 160)}`)
}

try {
  const {targetId} = await send('Target.createTarget', {url: 'about:blank'})
  session = (await send('Target.attachToTarget', {targetId, flatten: true})).sessionId
  await send('Runtime.enable')
  await send('Log.enable')
  await send('Page.enable')
  if (option('--inject')) await send('Page.addScriptToEvaluateOnNewDocument', {source: readFileSync(option('--inject'), 'utf8')})
  // An experiment: the draws of the passes of this label left out.
  if (option('--skip')) await send('Page.addScriptToEvaluateOnNewDocument', {source: `(() => {
    const begin = GPUCommandEncoder.prototype.beginRenderPass
    GPUCommandEncoder.prototype.beginRenderPass = function (wants) {
      const pass = begin.call(this, wants)
      if (${JSON.stringify(option('--skip'))} === wants.label)
        for (const name of ['draw', 'drawIndexed', 'drawIndirect', 'drawIndexedIndirect']) pass[name] = () => {}
      return pass
    }
  })()`})
  if (rest.includes('--passes')) await send('Page.addScriptToEvaluateOnNewDocument', {source: passes})
  if (rest.includes('--own')) {
    // The archives from the browser's private storage, copied there first.
    await send('Page.navigate', {url: new URL('./', url).href})
    await pause(1500)
    console.log('copied', await run(`import('./import.js').then(async own => { if (!await own.stored()) await own.fromServer(() => {}); return [...(await own.stored()).files.keys()].join(' ') })`))
  }
  await send('Page.navigate', {url})
  let up = false
  for (let i = 0; i < 40 && !up; i++) { await pause(500); up = await run('!document.querySelector("aside")') }
  if (!up) throw Error('The page did not start: ' + await run('document.body.innerText'))
  await pause(6000)
  await run('bench.run("new-game --class gladiator")')
  await pause(9000)
  if (!inWorld) throw Error('The game did not start')
  const pipelines = async when => console.log('pipelines ' + when, JSON.stringify(await run('globalThis.sacredPipelines')))
  await pipelines('at the start')
  if (option('--trace')) {
    // The profile of a command and what follows it: `--trace "sector 45,45" --for 6`.
    const seconds = +(option('--for') ?? 6)
    for (const command of (option('--at') ?? '').split(';').filter(Boolean)) await run(`bench.run(${JSON.stringify(command)})`)
    if (option('--at')) await pause(6000)
    const chrome = option('--chrome')
    if (chrome) await send('Tracing.start', {traceConfig: {includedCategories: ['gpu', 'toplevel', 'ipc', 'disabled-by-default-gpu.dawn', 'blink.user_timing']}}, null)
    // The trace alone: a profile beside it would slow what it times.
    const watched = chrome ? pause(seconds * 1000) : profileFor(seconds * 1000)
    await run(`bench.start(); bench.run(${JSON.stringify(option('--trace'))})`)
    await watched
    if (chrome) {
      const over = new Promise(done => tracingOver = done)
      await send('Tracing.end', {}, null)
      await over
      writeFileSync(chrome, JSON.stringify({traceEvents: traced}))
    }
    console.log('traced', JSON.stringify(await run('bench.stop()')))
    await pipelines('at the end')
    if (option('--pipelines')) writeFileSync(option('--pipelines'), await run(`import(performance.getEntriesByName(new URL('programs.js', location).href).length ? './programs.js' : './pipelines.js').then(own => own.pack(sacredPipelines.list()))`))
    if (option('--inject')) console.log('injected', JSON.stringify(await run('globalThis.injected')))
    throw null
  }
  if (option('--steady')) {
    // The work of a frame every five seconds while the hero stands: how the browser's compiler gets on.
    for (const command of (option('--at') ?? 'sector 45,45').split(';')) await run(`bench.run(${JSON.stringify(command)})`)
    for (let i = 0; i < +option('--steady') / 5; i++) {
      await run('bench.start()')
      await pause(5000)
      const {work, frames} = await run('bench.stop()')
      console.log(`${(i + 1) * 5} s: ${frames} frames, work median ${work.median}, p95 ${work.p95}, most ${work.most}`)
    }
    if (option('--shot')) writeFileSync(option('--shot'), Buffer.from((await send('Page.captureScreenshot')).data, 'base64'))
    if (option('--inject')) console.log('injected', JSON.stringify(await run('globalThis.injected')))
    if (rest.includes('--passes')) {
      const all = await run('gpuPasses(20)')
      console.log('GPU ms a frame ' + all.reduce((sum, [, ms]) => sum + ms, 0).toFixed(1))
      for (const [name, ms, count] of all.slice(0, 24)) console.log(ms.toFixed(2).padStart(7) + '  ' + count.toFixed(1) + '  ' + name)
      throw null
    }
    console.log('GPU calls a frame', JSON.stringify(await run(`(async () => {
      const counts = {}, kept = []
      for (const type of [GPUDevice, GPUQueue, GPURenderPassEncoder, GPUComputePassEncoder, GPUCommandEncoder, GPUBuffer])
        for (const name of Object.getOwnPropertyNames(type.prototype)) {
          const found = Object.getOwnPropertyDescriptor(type.prototype, name)
          if (typeof found.value !== 'function' || name === 'constructor') continue
          const id = type.name + '.' + name
          type.prototype[name] = function (...args) {
            counts[id] = (counts[id] ?? 0) + 1
            if (name === 'writeBuffer') counts.bytes = (counts.bytes ?? 0) + (args[4] ?? args[2].byteLength)
            return found.value.apply(this, args)
          }
          kept.push([type.prototype, name, found])
        }
      bench.start(); await new Promise(done => setTimeout(done, 3000))
      const {frames} = bench.stop()
      for (const [on, name, found] of kept) Object.defineProperty(on, name, found)
      return Object.fromEntries(Object.entries(counts).map(([id, n]) => [id, Math.round(n / frames * 10) / 10]).filter(([, n]) => n >= 1).sort((a, b) => b[1] - a[1]))
    })()`)))
    await profileFor(4000)
    throw null
  }
  await run('bench.measure()')
  const result = await run('bench.result')
  for (const [step, figures] of Object.entries(result).slice(2)) console.log(step, JSON.stringify(figures))
  console.log('archives', JSON.stringify(await run('globalThis.sacredArchiveStats')), 'atlas', JSON.stringify(await run('globalThis.sacredAtlasStats')))
  if (option('--shot')) writeFileSync(option('--shot'), Buffer.from((await send('Page.captureScreenshot')).data, 'base64'))
  await run('bench.run("go -120,+0")')
  await profileFor(8000)
} catch (error) {
  if (error) throw error
} finally {
  if (errors.length) console.log('errors', [...new Set(errors)].slice(0, 8).map(text => text.slice(0, 600)).join('\n'))
  await send('Browser.close').catch(() => {})
  child.kill()
}
process.exit(0)
