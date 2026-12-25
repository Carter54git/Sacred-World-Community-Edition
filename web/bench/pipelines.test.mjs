// The pipelines made ahead: `node --test web/bench/pipelines.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {pack, steady, unpack, watch} from '../pipelines.js'

function browser(known, keep = () => {}) {
  const ahead = []
  class GPUDevice {
    createShaderModule(made) { return {made} }
    createBindGroupLayout(made) { return {made} }
    createPipelineLayout(made) { return {made} }
    createRenderPipeline(made) { return {made} }
    async createRenderPipelineAsync(made) {
      if (made.vertex.module.made.code === 'broken') throw Error('broken')
      ahead.push(made)
      return {made}
    }
  }
  class GPUAdapter { async requestDevice() { return new GPUDevice() } }
  const scope = {GPUDevice, GPUAdapter}
  watch(scope, Promise.resolve([known]), keep)
  return {scope, ahead, device: () => new GPUAdapter().requestDevice()}
}

function ask(gpu, code, format = 'rgba8unorm') {
  const group = gpu.createBindGroupLayout({label: 'g', entries: [{binding: 0, visibility: 2, buffer: {}}]})
  const layout = gpu.createPipelineLayout({label: 'l', bindGroupLayouts: [group, null]})
  const module = gpu.createShaderModule({code})
  gpu.createRenderPipeline({label: 'p', layout, vertex: {module, entryPoint: 'v'}, fragment: {module, entryPoint: 'f', targets: [{format}]}})
}
const settled = () => new Promise(done => setTimeout(done, 5))

test('what a session asked for the next makes ahead, and finds', async () => {
  const first = browser([])
  const gpu = await first.device()
  ask(gpu, 'one')
  ask(gpu, 'one')
  ask(gpu, 'one', 'bgra8unorm')
  const list = first.scope.sacredPipelines.list()
  assert.equal(list.length, 2)
  assert.equal(first.scope.sacredPipelines.cold, 3)
  const text = pack(list)
  assert.equal(JSON.parse(text).codes.length, 1)

  const second = browser(unpack(text))
  const again = await second.device()
  await settled()
  assert.equal(second.ahead.length, 2)
  assert.equal(second.ahead[0].vertex.module, second.ahead[1].vertex.module)
  assert.equal(second.ahead[0].layout.made.bindGroupLayouts[1], null)
  ask(again, 'one')
  assert.equal(second.scope.sacredPipelines.cold, 0)
})

test('one that fails goes, and one unused for long', async () => {
  const seen = browser([])
  ask(await seen.device(), 'broken')
  ask(await seen.device(), 'old')
  const [broken, old] = seen.scope.sacredPipelines.list()
  const page = browser([broken, {...old, unused: 9}])
  await page.device()
  await settled()
  assert.equal(page.scope.sacredPipelines.failed, 1)
  assert.deepEqual(page.scope.sacredPipelines.list(), [{key: old.key, unused: 10}])
  const later = browser([{...old, unused: 10}])
  await later.device()
  await settled()
  assert.deepEqual(later.scope.sacredPipelines.list(), [])
})

test('a shader put together in another order is the same shader', () => {
  const parts = [
    '@group(0) @binding(1) var<uniform> a: A;', 'struct A { b: vec2<f32>, c: array<f32, (2 + 1)> }',
    'fn f(x: f32) -> f32 { if x > 1.0 { return 2.0; } return x; }', 'const n = vec2(1, 2);',
  ]
  const one = steady('enable f16;\n' + parts.join('\n\n'))
  assert.equal(one, steady('enable f16;\n' + parts.toReversed().join('\n') + '\n'))
  assert.ok(one.startsWith('enable f16;\n'))
  for (const part of parts) assert.ok(one.includes(part))
  for (const whole of ['const a = 1; // }', 'fn f() {', 'const a = 1; fn']) assert.equal(steady(whole), whole)
})
