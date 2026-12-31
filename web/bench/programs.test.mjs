// The WebGL programs made ahead: `node --test web/bench/programs.test.mjs`.
import assert from 'node:assert/strict'
import {test} from 'node:test'
import {pack, unpack, watch} from '../programs.js'

function browser({parallel = true, keep = () => {}} = {}) {
  const linked = []
  class WebGL2RenderingContext {
    VERTEX_SHADER = 1; FRAGMENT_SHADER = 2; LINK_STATUS = 3
    lost = false
    getSupportedExtensions() { return [] }
    getExtension(name) {
      if (name === 'KHR_parallel_shader_compile') return parallel ? {COMPLETION_STATUS_KHR: 4} : null
      return {loseContext: () => { this.lost = true }}
    }
    isContextLost() { return this.lost }
    createShader(kind) { return {kind} }
    createProgram() { return {shaders: []} }
    shaderSource(shader, code) { shader.code = code }
    compileShader() {}
    deleteShader() {}
    deleteProgram() {}
    attachShader(program, shader) { program.shaders.push(shader) }
    linkProgram(program) { linked.push(program.shaders.map(({kind, code}) => kind + code).join()) }
    getProgramParameter(program, what) {
      return what === 4 ? ++program.polls > 1 || !(program.polls ??= 1) : !program.shaders.some(({code}) => code === 'broken')
    }
  }
  class OffscreenCanvas { getContext() { return new WebGL2RenderingContext() } }
  const scope = {WebGL2RenderingContext, OffscreenCanvas}
  const warm = watch(scope, keep)
  const ask = (...codes) => {
    const gl = new WebGL2RenderingContext(), program = gl.createProgram()
    codes.forEach((code, at) => {
      const shader = gl.createShader(at + 1)
      gl.shaderSource(shader, code)
      gl.attachShader(program, shader)
    })
    gl.linkProgram(program)
  }
  return {scope, linked, warm, ask, stats: scope.sacredPipelines}
}

test('what a session asked for the next links ahead, and finds', async () => {
  const first = browser()
  first.ask('v', 'one')
  first.ask('v', 'one')
  first.ask('v', 'two')
  assert.equal(first.stats.cold, 3)
  const text = pack(first.stats.list())
  assert.deepEqual(JSON.parse(text).codes, ['v', 'one', 'two'])

  const second = browser()
  await second.warm(unpack(text))
  assert.deepEqual(second.linked, ['1v,2one', '1v,2two'])
  second.ask('v', 'one')
  assert.equal(second.stats.asked, 1)
  assert.equal(second.stats.cold, 0)
  assert.equal(second.stats.list().length, 2)
})

test('one that fails goes, and one unused for long', async () => {
  const page = browser()
  await page.warm([{shaders: ['v', 'broken'], unused: 0}, {shaders: ['v', 'old'], unused: 9}, {shaders: ['v', 'older'], unused: 10}])
  assert.equal(page.stats.failed, 1)
  assert.deepEqual(page.stats.list(), [{shaders: ['v', 'old'], unused: 10}])
})

test('a browser that would stand still links nothing ahead', async () => {
  const page = browser({parallel: false})
  await page.warm([{shaders: ['v', 'one'], unused: 0}])
  assert.deepEqual(page.linked, [])
})
