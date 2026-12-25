// Makes the render pipelines before the game asks for them. The graphics process compiles one for a
// tenth to half a second, all drawing standing still, and the game asks for each as it first draws
// what needs it: a creature's glow, an effect. So the page keeps what the pipelines it has seen are
// made of, and at the next start has the browser make them in the background, while the game loads.
// The browser answers the same pipeline asked for again with the one there is.
//
// They come from `staged/pipelines.json`, which `bench/run.mjs --pipelines` writes for a build, and
// from the player's own sessions, kept in the browser's storage.

const FILE = 'sacred-pipelines.json'
/// The pipelines made at once in the background.
const AT_ONCE = 4
/// The sessions without a use after which a kept pipeline goes.
const KEPT = 10

/// The WGSL `code`, its declarations in an order of their own: the engine puts its shaders together in
/// another at every start, which WGSL does not mind, but by which neither the browser's cache nor a
/// pipeline made ahead would be found again. Code with comments stays as it is.
export function steady(code) {
  if (code.includes('//') || code.includes('/*')) return code
  const directives = [], declarations = []
  let depth = 0, start = 0
  for (let at = 0; at < code.length; at++) {
    const c = code[at]
    if (c === '{' || c === '(' || c === '[') depth++
    else if (c === '}' || c === ')' || c === ']') depth--
    if (depth || c !== ';' && c !== '}') continue
    const one = code.slice(start, at + 1).trim()
    start = at + 1
    if (one === ';') continue
    ;(/^(enable|requires|diagnostic)\b/.test(one) ? directives : declarations).push(one)
  }
  // Not taken apart to its end: not of the form expected.
  if (depth || code.slice(start).trim()) return code
  return [...directives, ...declarations.sort()].join('\n')
}

/// The pipelines as text: the shaders apart, as several pipelines share one.
export function pack(list) {
  const codes = [], places = new Map()
  const place = code => {
    if (!places.has(code)) places.set(code, codes.push(code) - 1)
    return places.get(code)
  }
  const pipelines = list.map(({key, unused}) => {
    const made = JSON.parse(key)
    for (const stage of [made.vertex, made.fragment]) if (stage) stage.module = place(stage.module)
    return {...made, unused}
  })
  return JSON.stringify({codes, pipelines})
}

export function unpack(text) {
  const {codes, pipelines} = JSON.parse(text)
  return pipelines.map(({unused, ...made}) => {
    for (const stage of [made.vertex, made.fragment]) if (stage) stage.module = codes[stage.module]
    return {key: JSON.stringify(made), unused: unused ?? 0}
  })
}

/// Watches the devices of `scope` and warms the pipelines of `known`, a promise of [`unpack`]'s
/// lists; `keep` takes the list whenever it has grown.
export function watch(scope, known, keep) {
  const device = scope.GPUDevice.prototype
  const {createShaderModule, createBindGroupLayout, createPipelineLayout, createRenderPipeline} = device
  const codes = new WeakMap(), groups = new WeakMap(), layouts = new WeakMap()
  // By its key, each pipeline this session has asked for, and each it knows of the ones before.
  const used = new Set(), before = new Map()
  // The pipelines and what they are made of are the browser's to forget once nobody holds them.
  const held = []
  const stats = scope.sacredPipelines = {known: 0, warmed: 0, failed: 0, asked: 0, cold: 0, warmMs: 0, list}
  const ready = new Set()

  device.createShaderModule = function (asked) {
    const made = {...asked, code: steady(asked.code)}
    const module = createShaderModule.call(this, made)
    codes.set(module, made.code)
    return module
  }
  device.createBindGroupLayout = function (made) {
    const layout = createBindGroupLayout.call(this, made)
    groups.set(layout, made.entries)
    return layout
  }
  device.createPipelineLayout = function (made) {
    const layout = createPipelineLayout.call(this, made)
    const entries = made.bindGroupLayouts.map(group => group ? groups.get(group) : null)
    if (!entries.includes(undefined)) layouts.set(layout, {...made, label: undefined, bindGroupLayouts: entries})
    return layout
  }
  // What `made` is made of as text, or nothing where a part of it is not known.
  function keyOf(made) {
    const layout = layouts.get(made.layout)
    const stage = one => one && {...one, module: codes.get(one.module)}
    const vertex = stage(made.vertex), fragment = stage(made.fragment)
    if (!layout || !vertex.module || fragment && !fragment.module) return
    return JSON.stringify({...made, label: undefined, layout, vertex, fragment})
  }
  let saving
  device.createRenderPipeline = function (made) {
    stats.asked++
    const key = keyOf(made)
    if (key && !ready.has(key)) stats.cold++
    if (key && !used.has(key)) {
      used.add(key)
      clearTimeout(saving)
      saving = setTimeout(() => keep(list()), 3000)
    }
    return createRenderPipeline.call(this, made)
  }
  function list() {
    const kept = [...used].map(key => ({key, unused: 0}))
    for (const [key, unused] of before) if (!used.has(key) && unused < KEPT) kept.push({key, unused: unused + 1})
    return kept
  }

  async function warm(gpu) {
    const start = performance.now()
    for (const {key, unused} of (await known).flat()) before.set(key, Math.min(unused, before.get(key) ?? unused))
    stats.known = before.size
    const modules = new Map(), queue = [...before.keys()]
    const moduleOf = code => {
      if (!modules.has(code)) modules.set(code, createShaderModule.call(gpu, {code}))
      return modules.get(code)
    }
    async function work() {
      for (let key; (key = queue.shift()) !== undefined;) {
        // Asked for already: made by now.
        if (used.has(key)) continue
        try {
          const made = JSON.parse(key)
          const bindGroupLayouts = made.layout.bindGroupLayouts.map(entries => entries && createBindGroupLayout.call(gpu, {entries}))
          made.layout = createPipelineLayout.call(gpu, {...made.layout, bindGroupLayouts})
          for (const stage of [made.vertex, made.fragment]) if (stage) stage.module = moduleOf(stage.module)
          held.push(made, await gpu.createRenderPipelineAsync(made))
          ready.add(key)
          stats.warmed++
        } catch {
          // One of another card or another build: the game makes its own.
          before.delete(key)
          stats.failed++
        }
      }
    }
    await Promise.all(Array.from({length: AT_ONCE}, work))
    stats.warmMs = Math.round(performance.now() - start)
  }
  const adapter = scope.GPUAdapter.prototype, {requestDevice} = adapter
  adapter.requestDevice = async function (...options) {
    const gpu = await requestDevice.apply(this, options)
    warm(gpu).catch(error => console.warn('The pipelines are not made ahead:', error.message))
    return gpu
  }
}

export function install() {
  const own = async () => {
    const root = await navigator.storage.getDirectory()
    return unpack(await (await (await root.getFileHandle(FILE)).getFile()).text())
  }
  const shipped = async () => {
    const answer = await fetch(new URL('staged/pipelines.json', import.meta.url))
    return answer.ok ? unpack(await answer.text()) : []
  }
  // Neither is there at first, and the game goes without.
  const known = Promise.all([own().catch(() => []), shipped().catch(() => [])])
  watch(globalThis, known, async list => {
    try {
      const root = await navigator.storage.getDirectory()
      const file = await (await root.getFileHandle(FILE, {create: true})).createWritable()
      await file.write(pack(list))
      await file.close()
    } catch (error) {
      console.warn('The pipelines are not kept:', error.message)
    }
  })
}
