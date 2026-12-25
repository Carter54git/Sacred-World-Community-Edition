// The names and the motion slots of the models' clips, which the game reads of some three hundred
// models as a game begins: half a gigabyte of models read through, the page standing for five
// seconds. So a worker takes them out of the archive once, and they lie in the archives' folder.

const FILE = 'clips.json'

const worked = file => new Promise((done, fail) => {
  const worker = new Worker(new URL('clips-worker.js', import.meta.url), {type: 'module'})
  const end = (answer, value) => { worker.terminate(); answer(value) }
  worker.onmessage = ({data}) => data.error ? end(fail, Error(data.error)) : end(done, data.models)
  worker.onerror = event => end(fail, Error(event.message))
  worker.postMessage(file)
})

/// Writes the clips of the models of `file`, the `models.zip` of the archives' `folder`, there;
/// answers them, the clips by the model's path.
export async function write(folder, file) {
  const models = await worked(file)
  const out = await (await folder.getFileHandle(FILE, {create: true})).createWritable()
  await out.write(JSON.stringify(models))
  await out.close()
  return models
}

/// The clips that lie in `folder`; made there where they do not.
export async function read(folder, file) {
  try {
    return JSON.parse(await (await (await folder.getFileHandle(FILE)).getFile()).text())
  } catch {
    return write(folder, file)
  }
}
