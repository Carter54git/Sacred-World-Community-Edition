//! Browser backend of the normal archive reader. The host resolves only files
//! listed in assets/archives.json and services reads by HTTP byte range.
use std::io::{self, Read, Seek, SeekFrom};
use std::path::{Path, PathBuf};
use wasm_bindgen::prelude::*;

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = sacredPaths)]
    fn paths_js(dir: &str) -> Result<String, JsValue>;
    #[wasm_bindgen(catch, js_name = sacredLength)]
    fn length_js(path: &str) -> Result<u32, JsValue>;
    #[wasm_bindgen(catch, js_name = sacredRange)]
    fn range_js(path: &str, offset: u32, length: u32) -> Result<Vec<u8>, JsValue>;
    #[wasm_bindgen(catch, js_name = sacredInto)]
    fn into_js(path: &str, offset: u32, buffer: &mut [u8]) -> Result<(), JsValue>;
    #[wasm_bindgen(js_name = sacredClips)]
    fn clips_js(model: &str) -> Option<String>;
    #[wasm_bindgen(js_name = sacredTurn)]
    async fn turn_js();
    #[wasm_bindgen(js_name = sacredReady)]
    fn ready_js(path: &str, offset: u32, length: u32) -> bool;
    #[wasm_bindgen(catch, js_name = sacredLoad)]
    async fn load_js(path: &str, offset: u32, length: u32) -> Result<JsValue, JsValue>;
}
/// The clips of the model at `name` in the archives as the page holds them: a glTF's JSON of its
/// animations' names and motion slots alone. None where the page has none.
pub fn clips(name: &str) -> Option<String> {
    clips_js(name)
}
/// Waits for the turn of a file that has come: the page gives a frame only a few milliseconds of
/// them (`web/turns.js`).
pub async fn turn() {
    turn_js().await;
}
fn error(e: JsValue) -> io::Error {
    io::Error::other(format!("archive request: {e:?}"))
}
pub fn paths(dir: &Path) -> io::Result<Vec<PathBuf>> {
    Ok(paths_js(&dir.to_string_lossy())
        .map_err(error)?
        .lines()
        .map(PathBuf::from)
        .collect())
}
#[derive(Debug)]
pub(super) struct WebFile {
    name: String,
    pub(super) length: u64,
    pos: u64,
}
impl WebFile {
    pub(super) fn open(path: &Path) -> io::Result<Self> {
        let name = path.to_string_lossy().into_owned();
        let length = length_js(&name).map_err(error)?.into();
        Ok(Self {
            name,
            length,
            pos: 0,
        })
    }
    pub(super) fn read_range(&self, at: u64, buf: &mut [u8]) -> io::Result<()> {
        if buf.is_empty() {
            return Ok(());
        }
        if at > self.length || buf.len() as u64 > self.length - at {
            return Err(io::ErrorKind::UnexpectedEof.into());
        }
        into_js(&self.name, at as u32, buf).map_err(error)
    }
}
impl WebFile {
    /// The part of the file from `at`, of `length` bytes at most, as the page's functions take it.
    fn span(&self, at: u64, length: u64) -> io::Result<(u32, u32)> {
        let length = length.min(self.length.saturating_sub(at));
        let whole = |n| u32::try_from(n).map_err(io::Error::other);
        Ok((whole(at)?, whole(length)?))
    }
    /// Whether the page holds the bytes, which [`WebFile::read_range`] then answers at once; it
    /// starts to load them where it does not.
    pub(super) fn ready(&self, at: u64, length: u64) -> bool {
        self.span(at, length)
            .is_ok_and(|(at, length)| ready_js(&self.name, at, length))
    }
    /// Waits until the page holds the bytes, the frames going on.
    pub(super) async fn load(&self, at: u64, length: u64) -> io::Result<()> {
        let (at, length) = self.span(at, length)?;
        load_js(&self.name, at, length).await.map_err(error)?;
        Ok(())
    }
}
impl Read for WebFile {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        let n = buf.len().min(self.length.saturating_sub(self.pos) as usize);
        self.read_range(self.pos, &mut buf[..n])?;
        self.pos += n as u64;
        Ok(n)
    }
}
impl Seek for WebFile {
    fn seek(&mut self, from: SeekFrom) -> io::Result<u64> {
        self.pos = match from {
            SeekFrom::Start(n) => Some(n),
            SeekFrom::End(n) => self.length.checked_add_signed(n),
            SeekFrom::Current(n) => self.pos.checked_add_signed(n),
        }
        .ok_or(io::ErrorKind::InvalidInput)?;
        Ok(self.pos)
    }
}

// Save and hero writes are staged in memory until the game's atomic rename.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(catch, js_name = sacredStore)]
    fn store(path: &str, data: &[u8]) -> Result<(), JsValue>;
    #[wasm_bindgen(catch, js_name = sacredMove)]
    fn move_file(path: &str, dest: &str) -> Result<(), JsValue>;
}
pub fn write(path: &Path, data: impl AsRef<[u8]>) -> io::Result<()> {
    store(&path.to_string_lossy(), data.as_ref()).map_err(error)
}
pub fn rename(path: &Path, dest: &Path) -> io::Result<()> {
    move_file(&path.to_string_lossy(), &dest.to_string_lossy()).map_err(error)
}
pub fn remove_file(path: &Path) -> io::Result<()> {
    move_file(&path.to_string_lossy(), "").map_err(error)
}
pub fn read(path: &Path) -> io::Result<Vec<u8>> {
    let name = path.to_string_lossy();
    range_js(&name, 0, length_js(&name).map_err(error)?).map_err(error)
}
pub fn read_to_string(path: &Path) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(io::Error::other)
}
pub fn exists(path: &Path) -> bool {
    length_js(&path.to_string_lossy()).is_ok()
}
pub fn create_dir_all(_: &Path) -> io::Result<()> {
    Ok(())
}
pub struct Entry(PathBuf);
impl Entry {
    pub fn path(self) -> PathBuf {
        self.0
    }
}
pub fn read_dir(dir: &Path) -> io::Result<impl Iterator<Item = io::Result<Entry>>> {
    Ok(paths(dir)?.into_iter().map(|p| Ok(Entry(p))))
}

/// Notify the embedding page before the browser event loop shuts down.
#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = sacredReturnToLauncher)]
    pub fn return_to_launcher();
}

#[wasm_bindgen]
extern "C" {
    #[wasm_bindgen(js_name = sacredParty)]
    pub fn party(message: &str) -> String;
}
