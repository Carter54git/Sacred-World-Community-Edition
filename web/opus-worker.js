// Decodes the long sounds, Ogg Opus files, away from the page: the browser's `decodeAudioData` ends
// by copying the whole track on the page's own thread, which held a frame for sixty milliseconds.

const text = (data, at, length) => String.fromCharCode(...data.subarray(at, at + length))

/// The packets of the Ogg Opus file `data`, its channels, the samples to drop at its start and
/// those it has after them.
export function packets(data) {
  const view = new DataView(data.buffer, data.byteOffset, data.byteLength), all = []
  let last = 0, begun = []
  for (let at = 0; at + 27 <= data.length;) {
    if (text(data, at, 4) !== 'OggS') throw Error('Not an Ogg page')
    const granule = view.getBigInt64(at + 6, true), count = data[at + 26]
    if (granule >= 0n) last = Number(granule)
    let from = at + 27 + count, size = 0
    for (let i = 0; i < count; i++) {
      const lace = data[at + 27 + i]
      size += lace
      // A packet ends with a lace of less than 255; one that does not goes on in the next page.
      if (lace === 255 && i < count - 1) continue
      begun.push(data.subarray(from, from + size))
      from += size
      size = 0
      if (lace === 255) continue
      all.push(begun.length === 1 ? begun[0] : join(begun))
      begun = []
    }
    at = from
  }
  const [head] = all
  if (!head || text(head, 0, 8) !== 'OpusHead' || head[18]) throw Error('Not a plain Opus file')
  const skip = head[10] | head[11] << 8
  return {channels: head[9], skip, length: last - skip, packets: all.slice(2)}
}
function join(parts) {
  const out = new Uint8Array(parts.reduce((sum, part) => sum + part.length, 0))
  let at = 0
  for (const part of parts) { out.set(part, at); at += part.length }
  return out
}

/// The samples of the file `data` at 48 kHz, an array a channel.
export async function decode(data) {
  const {channels, skip, length, packets: list} = packets(data)
  if (channels > 2 || length <= 0) throw Error('Unsupported Opus layout')
  const out = Array.from({length: channels}, () => new Float32Array(length))
  let at = -skip, failed
  const decoder = new AudioDecoder({
    output(sound) {
      const {numberOfFrames: count} = sound
      const from = Math.max(0, -at), end = Math.min(count, length - at)
      if (sound.sampleRate !== 48000 || sound.numberOfChannels !== channels) failed ??= Error('Another layout than the file told')
      else if (end > from) for (let c = 0; c < channels; c++)
        sound.copyTo(out[c].subarray(at + from, at + end), {planeIndex: c, format: 'f32-planar', frameOffset: from, frameCount: end - from})
      at += count
      sound.close()
    },
    error(error) { failed ??= error },
  })
  decoder.configure({codec: 'opus', sampleRate: 48000, numberOfChannels: channels})
  for (let i = 0; i < list.length && !failed; i++) {
    decoder.decode(new EncodedAudioChunk({type: 'key', timestamp: i * 20000, data: list[i]}))
    if (decoder.decodeQueueSize > 200) await new Promise(done => decoder.addEventListener('dequeue', done, {once: true}))
  }
  if (!failed) await decoder.flush()
  if (decoder.state !== 'closed') decoder.close()
  if (failed) throw failed
  if (at < length) throw Error('The file ends early')
  return out
}

if (globalThis.WorkerGlobalScope) onmessage = async ({data: {id, data}}) => {
  try {
    const sound = await decode(data)
    postMessage({id, sound}, sound.map(channel => channel.buffer))
  } catch (error) {
    postMessage({id, error: error.message})
  }
}
