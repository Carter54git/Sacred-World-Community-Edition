// Gives the game its memory at the start. The module's allocator takes memory from the browser 64 KB
// at a time, and each time costs: the many that a creature's model needs held the game for a tenth
// of a second. So the page has the allocator take
// one large piece before the game starts and give it back: the allocator keeps it for what follows.
// Memory reserved and not written yet takes no room in the computer's memory.

/// What the game takes at the start, in bytes: more than it holds after some travelling.
const RESERVE = 3 << 29

/// Has the allocator of `exports` keep `bytes` ready; answers whether it could.
export function reserve(exports, bytes = RESERVE) {
  // A computer that has less gives a part of it.
  for (let size = bytes; size >= bytes / 8; size /= 2) {
    try {
      const at = exports.__wbindgen_malloc(size, 8)
      exports.__wbindgen_free(at, size, 8)
      return true
    } catch {}
  }
  return false
}

/// Reserves for the next module that `scope` makes, between its making and its start.
export function install(scope = globalThis) {
  const kept = {}
  for (const name of ['instantiateStreaming', 'instantiate']) {
    kept[name] = scope.WebAssembly[name]
    scope.WebAssembly[name] = async (...given) => {
      const made = await kept[name].apply(scope.WebAssembly, given)
      const {exports} = made.instance ?? made
      if (exports?.__wbindgen_malloc) {
        Object.assign(scope.WebAssembly, kept)
        reserve(exports)
      }
      return made
    }
  }
}
