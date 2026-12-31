// Sets the game's WebGL context up as the engine's shaders expect it.

/// Enables every extension of `gl`. The browser finds a program made in another context only where
/// both have the same ones, so the game's and the one of `programs.js` take them all.
export function enable(gl) {
  for (const name of gl.getSupportedExtensions()) gl.getExtension(name)
}

/// Has a triangle's flat values come from its first vertex, as in WebGPU, not from its last: the
/// pieces of a floor hold a place in the order of drawing by the corner, and half of one took
/// another's. Direct3D, under most browsers of Windows, takes the first by itself, so that it is
/// quicker as well.
export function install(scope = globalThis) {
  const canvas = scope.HTMLCanvasElement.prototype, {getContext} = canvas
  canvas.getContext = function (kind, ...rest) {
    const context = getContext.call(this, kind, ...rest)
    if (kind === 'webgl2' && context) {
      enable(context)
      const order = context.getExtension('WEBGL_provoking_vertex')
      order?.provokingVertexWEBGL(order.FIRST_VERTEX_CONVENTION_WEBGL)
    }
    return context
  }
}
