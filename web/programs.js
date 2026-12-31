// Makes the WebGL build's shader programs before the game asks for them. Direct3D, under most
// browsers of Windows, takes up to two and a half seconds over a large one, all standing still, as
// the game asks whether it is made. So the page keeps the shaders it has seen, and at the next start
// has the browser link them in a context of their own, on its own threads; the game's context then
// finds them in the graphics process's cache.
//
// They come from `staged-gl/programs.json`, which `bench/run.mjs --pipelines` writes for a build, and
// from the player's own sessions, kept in the browser's storage. `pipelines.js` does the same for
// WebGPU.

import {enable} from './webgl.js'

const FILE = 'sacred-programs.json'
/// The sessions without a use after which a kept program goes.
const KEPT = 10
/// The longest the game waits for the programs, in milliseconds; the rest are made as it goes.
const WAIT = 20000

/// The programs as text: the shaders apart, as several programs share one.
export function pack(list) {
  const codes = [], places = new Map()
  const place = code => {
    if (!places.has(code)) places.set(code, codes.push(code) - 1)
    return places.get(code)
  }
  return JSON.stringify({programs: list.map(({shaders, unused}) => ({shaders: shaders.map(place), unused})), codes})
}

export function unpack(text) {
  const {codes, programs} = JSON.parse(text)
  return programs.map(({shaders, unused}) => ({shaders: shaders.map(at => codes[at]), unused: unused ?? 0}))
}

const keyOf = shaders => shaders.join('\0')

/// Watches the programs of `scope`'s contexts; `keep` takes the list whenever it has grown. Returns
/// `warm`, which links a list ahead and is done once all are made.
export function watch(scope, keep) {
  const gl = scope.WebGL2RenderingContext.prototype
  const {shaderSource, attachShader, linkProgram} = gl
  const codes = new WeakMap(), parts = new WeakMap()
  // By its key, each program this session has asked for, and each it knows of the ones before.
  const used = new Map(), before = new Map(), ready = new Set()
  const stats = scope.sacredPipelines = {known: 0, warmed: 0, failed: 0, asked: 0, cold: 0, warmMs: 0, list}
  gl.shaderSource = function (shader, code) {
    codes.set(shader, code)
    return shaderSource.call(this, shader, code)
  }
  gl.attachShader = function (program, shader) {
    if (!parts.has(program)) parts.set(program, [])
    parts.get(program).push(codes.get(shader))
    return attachShader.call(this, program, shader)
  }
  let saving
  gl.linkProgram = function (program) {
    const shaders = parts.get(program) ?? [], key = keyOf(shaders)
    stats.asked++
    if (!ready.has(key)) stats.cold++
    // The engine attaches the vertex shader first, and always both.
    if (shaders.length === 2 && !used.has(key)) {
      used.set(key, shaders)
      clearTimeout(saving)
      saving = setTimeout(() => keep(list()), 3000)
    }
    return linkProgram.call(this, program)
  }
  function list() {
    const kept = [...used.values()].map(shaders => ({shaders, unused: 0}))
    for (const [key, {shaders, unused}] of before)
      if (!used.has(key) && unused < KEPT) kept.push({shaders, unused: unused + 1})
    return kept
  }

  return async function warm(known) {
    const start = performance.now()
    for (const {shaders, unused} of known) {
      const key = keyOf(shaders)
      before.set(key, {shaders, unused: Math.min(unused, before.get(key)?.unused ?? unused)})
    }
    stats.known = before.size
    if (!before.size) return
    const own = new scope.OffscreenCanvas(1, 1).getContext('webgl2')
    const parallel = own?.getExtension('KHR_parallel_shader_compile')
    // Without it the page would stand still here instead of in the game.
    if (!parallel) return
    enable(own)
    const left = new Map()
    for (const [key, {shaders}] of before) {
      const program = own.createProgram()
      shaders.forEach((code, at) => {
        const shader = own.createShader(at ? own.FRAGMENT_SHADER : own.VERTEX_SHADER)
        shaderSource.call(own, shader, code)
        own.compileShader(shader)
        attachShader.call(own, program, shader)
        own.deleteShader(shader)
      })
      linkProgram.call(own, program)
      left.set(key, program)
    }
    while (left.size && !own.isContextLost()) {
      await new Promise(done => setTimeout(done, 15))
      for (const [key, program] of left) {
        if (!own.getProgramParameter(program, parallel.COMPLETION_STATUS_KHR)) continue
        left.delete(key)
        if (own.getProgramParameter(program, own.LINK_STATUS)) {
          ready.add(key)
          stats.warmed++
        } else {
          // One of another card or another build: the game makes its own.
          before.delete(key)
          stats.failed++
        }
        own.deleteProgram(program)
      }
    }
    own.getExtension('WEBGL_lose_context')?.loseContext()
    stats.warmMs = Math.round(performance.now() - start)
  }
}

/// Watches the page's programs and links the known ones; done once they are made, or have taken
/// [`WAIT`].
export function install() {
  const own = async () => {
    const root = await navigator.storage.getDirectory()
    return unpack(await (await (await root.getFileHandle(FILE)).getFile()).text())
  }
  const shipped = async () => {
    const answer = await fetch(new URL('staged-gl/programs.json', import.meta.url))
    return answer.ok ? unpack(await answer.text()) : []
  }
  const warm = watch(globalThis, async list => {
    try {
      const root = await navigator.storage.getDirectory()
      const file = await (await root.getFileHandle(FILE, {create: true})).createWritable()
      await file.write(pack(list))
      await file.close()
    } catch (error) {
      console.warn('The programs are not kept:', error.message)
    }
  })
  // Neither list is there at first, and the game goes without.
  const made = Promise.all([own().catch(() => []), shipped().catch(() => [])])
    .then(lists => warm(lists.flat()))
    .catch(error => console.warn('The programs are not made ahead:', error.message))
  return Promise.race([made, new Promise(done => setTimeout(done, WAIT))])
}
