//! The game's files (#699; PLAN.md ADR-05): the converter's `assets/` in layers. A path takes the
//! first layer that has it: the loose directory itself (debugging, HD packs and mods in the
//! making), then the overlay archives in its `overlays/` (HD packs, mods), then the base archives
//! beside the loose files, each set in the order of the archives' names. The archives are ZIP
//! files whose paths are the loose files' ([`opensacred_data::archive`]).
//!
//! Both readers go through the layers: Bevy's asset server through [`AssetFiles`], the default
//! asset source, and the game's own reads of tables, sectors and atlases through [`read`],
//! [`read_to_string`], [`open`], [`exists`] and [`read_dir`], which fall back on the file system
//! for a path outside the assets or before [`init`]. [`loads`] counts the asset server's loads.
//! [`partial_path`] and [`write_atomic`] write player files durably via unique sibling temporary
//! files synced to disk before rename.

use std::borrow::Cow;
use std::collections::BTreeSet;
use std::fs::{self, File};
#[cfg(not(target_arch = "wasm32"))]
use std::io::Write;
use std::io::{self, BufRead, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::{Component, Path, PathBuf};
use std::pin::Pin;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::task::{Context, Poll};

#[cfg(not(target_arch = "wasm32"))]
use bevy::asset::io::file::FileAssetReader;
use bevy::asset::io::{
    AssetReader, AssetReaderError, PathStream, Reader, ReaderNotSeekableError, STACK_FUTURE_SIZE,
    SeekableReader, StackFuture, VecReader,
};
use bevy::tasks::futures_lite::{AsyncRead, stream};
use opensacred_data::archive::{self, Archive, OVERLAYS};

/// The archives' name of the path `relative` to the assets: its parts between `/`, `.` and `..`
/// resolved (the world names its atlases `world/../textures/…`); none for a path outside them.
fn name_of(relative: &Path) -> Option<String> {
    let mut parts: Vec<&str> = Vec::new();
    for part in relative.components() {
        match part {
            Component::Normal(part) => parts.push(part.to_str()?),
            Component::CurDir => {}
            Component::ParentDir => {
                parts.pop()?;
            }
            Component::RootDir | Component::Prefix(_) => return None,
        }
    }
    Some(parts.join("/"))
}

fn invalid(what: &str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, what.to_owned())
}

/// The assets' layers: the loose directory, then the overlay and the base archives.
#[derive(Debug)]
pub struct Layers {
    root: PathBuf,
    archives: Vec<Archive>,
    #[cfg(target_arch = "wasm32")]
    directories: std::collections::HashMap<String, BTreeSet<String>>,
}

/// The ZIP archives directly in `dir`, in the order of their names.
fn archives_in(dir: &Path) -> io::Result<Vec<Archive>> {
    #[cfg(target_arch = "wasm32")]
    let mut paths = archive::web::paths(dir)?;
    #[cfg(not(target_arch = "wasm32"))]
    let mut paths: Vec<PathBuf> = match fs::read_dir(dir) {
        Ok(entries) => entries
            .filter_map(Result::ok)
            .map(|e| e.path())
            .filter(|p| {
                p.is_file()
                    && p.extension()
                        .is_some_and(|e| e.eq_ignore_ascii_case(archive::EXTENSION))
            })
            .collect(),
        Err(e) if e.kind() == io::ErrorKind::NotFound => Vec::new(),
        Err(e) => return Err(e),
    };
    paths.sort();
    paths.iter().map(|p| Archive::open(p)).collect()
}

impl Layers {
    /// The layers of the assets at `root`.
    pub fn open(root: &Path) -> io::Result<Self> {
        let mut archives = archives_in(&root.join(OVERLAYS))?;
        archives.extend(archives_in(root)?);
        // Browser ZIPs are immutable for the lifetime of the mount. Index
        // each parent once instead of scanning the ZIPs on each asset probe.
        #[cfg(target_arch = "wasm32")]
        let directories = {
            let mut dirs = std::collections::HashMap::<String, BTreeSet<String>>::new();
            for name in archives.iter().flat_map(|a| a.names()) {
                let mut rest = name;
                loop {
                    let (parent, leaf) = rest.rsplit_once('/').unwrap_or(("", rest));
                    if !dirs
                        .entry(parent.to_owned())
                        .or_default()
                        .insert(leaf.to_owned())
                        || parent.is_empty()
                    {
                        break;
                    }
                    rest = parent;
                }
            }
            dirs
        };
        Ok(Self {
            #[cfg(target_arch = "wasm32")]
            directories,
            root: root.to_owned(),
            archives,
        })
    }

    /// The archives' count.
    pub fn archives(&self) -> usize {
        self.archives.len()
    }

    /// `path` resolved under `self.root` when it is relative and does not already start with
    /// `self.root`, so callers passing relative asset paths (such as `"ui/fonts/antqs__.ttf"`)
    /// look under the assets directory rather than the process working directory.
    fn resolve<'a>(&self, path: &'a Path) -> Cow<'a, Path> {
        if path.is_relative() && !path.starts_with(&self.root) {
            Cow::Owned(self.root.join(path))
        } else {
            Cow::Borrowed(path)
        }
    }

    /// `path` relative to the assets, as the archives name it, if it is in them.
    fn relative(&self, path: &Path) -> Option<String> {
        name_of(path.strip_prefix(&self.root).unwrap_or(path))
    }

    /// The data of `name`, relative to the assets, from the first archive that has it.
    fn archived(&self, name: &str) -> Option<io::Result<Vec<u8>>> {
        self.archives.iter().find_map(|archive| archive.read(name))
    }

    /// The data of `path`: the loose file's under the assets root, else an archive's.
    pub fn read(&self, path: &Path) -> io::Result<Vec<u8>> {
        let resolved = self.resolve(path);
        if resolved.is_file() {
            return fs::read(&*resolved);
        }
        self.relative(path)
            .and_then(|name| self.archived(&name))
            .unwrap_or_else(|| Err(not_found(path)))
    }

    /// Opens `path` for buffered reading: directly from disk when present as a loose file under
    /// the assets root, else into memory from an archive.
    pub fn open_file(&self, path: &Path) -> io::Result<Opened> {
        let resolved = self.resolve(path);
        if resolved.is_file() {
            return Ok(Opened::File(BufReader::new(File::open(&*resolved)?)));
        }
        self.relative(path)
            .and_then(|name| self.archived(&name))
            .unwrap_or_else(|| Err(not_found(path)))
            .map(|data| Opened::Memory(Cursor::new(data)))
    }

    /// Whether `path` is a loose file under the assets root or an archive's entry.
    pub fn exists(&self, path: &Path) -> bool {
        self.resolve(path).exists()
            || self
                .relative(path)
                .is_some_and(|name| self.archives.iter().any(|a| a.contains(&name)))
    }

    /// The names directly in the directory `dir`, loose under the assets root or archived, sorted.
    fn names_in(&self, dir: &Path) -> io::Result<BTreeSet<String>> {
        let mut names = BTreeSet::new();
        let mut found = false;
        let resolved = self.resolve(dir);
        if let Ok(entries) = fs::read_dir(&*resolved) {
            found = true;
            for entry in entries.filter_map(Result::ok) {
                names.insert(entry.file_name().to_string_lossy().into_owned());
            }
        }
        if let Some(prefix) = self.relative(dir) {
            #[cfg(target_arch = "wasm32")]
            if let Some(entries) = self.directories.get(prefix.trim_end_matches('/')) {
                found = true;
                names.extend(entries.iter().cloned());
            }
            #[cfg(not(target_arch = "wasm32"))]
            let prefix = if prefix.is_empty() {
                prefix
            } else {
                format!("{}/", prefix.trim_end_matches('/'))
            };
            #[cfg(not(target_arch = "wasm32"))]
            for archive in &self.archives {
                for name in archive.names() {
                    if let Some(rest) = name.strip_prefix(&prefix) {
                        found = true;
                        let first = rest.split('/').next().unwrap_or(rest);
                        names.insert(first.to_owned());
                    }
                }
            }
        }
        if found {
            Ok(names)
        } else {
            Err(not_found(dir))
        }
    }
}

fn not_found(path: &Path) -> io::Error {
    io::Error::new(
        io::ErrorKind::NotFound,
        format!("{}: no such file in the assets", path.display()),
    )
}

static LAYERS: OnceLock<Layers> = OnceLock::new();

/// Opens the assets' layers at `root`, once; the number of archives.
pub fn init(root: &Path) -> io::Result<usize> {
    let layers = Layers::open(root)?;
    let count = layers.archives();
    // A second call keeps the first layers.
    let _ = LAYERS.set(layers);
    Ok(count)
}

fn layers() -> Option<&'static Layers> {
    LAYERS.get()
}

/// The path of `relative` in the assets: under their root once [`init`] opened them, else as it
/// is.
pub fn path(relative: impl AsRef<Path>) -> PathBuf {
    match layers() {
        Some(layers) => layers.root.join(relative),
        None => relative.as_ref().to_owned(),
    }
}

/// The data of the asset file at `path`.
pub fn read(path: impl AsRef<Path>) -> io::Result<Vec<u8>> {
    match layers() {
        Some(layers) => layers.read(path.as_ref()),
        None => fs::read(path),
    }
}

/// Whether [`read`] answers the file at `path` without waiting for the network, or fails at once;
/// the page starts to load it where it does not.
#[cfg(target_arch = "wasm32")]
pub fn ready(path: impl AsRef<Path>) -> bool {
    layers().is_none_or(|layers| {
        layers.relative(path.as_ref()).is_none_or(|name| {
            layers
                .archives
                .iter()
                .find_map(|archive| archive.ready(&name))
                .unwrap_or(true)
        })
    })
}

/// The clips' names and motion slots of the model at `path` as a glTF's JSON, where the page has
/// them ([`archive::web::clips`]).
#[cfg(target_arch = "wasm32")]
pub fn clips(path: &Path) -> Option<String> {
    archive::web::clips(&layers()?.relative(path)?)
}

/// The text of the asset file at `path`.
pub fn read_to_string(path: impl AsRef<Path>) -> io::Result<String> {
    String::from_utf8(read(path)?).map_err(|_| invalid("an asset file not in UTF-8"))
}

/// Whether the asset file at `path` exists, loose or archived.
pub fn exists(path: impl AsRef<Path>) -> bool {
    match layers() {
        Some(layers) => layers.exists(path.as_ref()),
        None => path.as_ref().exists(),
    }
}

/// The paths directly in the asset directory `dir`, loose or archived, sorted.
pub fn read_dir(dir: impl AsRef<Path>) -> io::Result<Vec<PathBuf>> {
    let dir = dir.as_ref();
    let names = match layers() {
        Some(layers) => layers.names_in(dir)?,
        None => fs::read_dir(dir)?
            .filter_map(Result::ok)
            .map(|e| e.file_name().to_string_lossy().into_owned())
            .collect(),
    };
    Ok(names.into_iter().map(|name| dir.join(name)).collect())
}

/// An asset file opened for reading: the loose file itself, or an archived one in memory.
pub enum Opened {
    File(BufReader<File>),
    Memory(Cursor<Vec<u8>>),
}

impl Read for Opened {
    fn read(&mut self, buf: &mut [u8]) -> io::Result<usize> {
        match self {
            Opened::File(file) => file.read(buf),
            Opened::Memory(memory) => memory.read(buf),
        }
    }
}

impl BufRead for Opened {
    fn fill_buf(&mut self) -> io::Result<&[u8]> {
        match self {
            Opened::File(file) => file.fill_buf(),
            Opened::Memory(memory) => memory.fill_buf(),
        }
    }

    fn consume(&mut self, amount: usize) {
        match self {
            Opened::File(file) => file.consume(amount),
            Opened::Memory(memory) => memory.consume(amount),
        }
    }
}

impl Seek for Opened {
    fn seek(&mut self, to: SeekFrom) -> io::Result<u64> {
        match self {
            Opened::File(file) => file.seek(to),
            Opened::Memory(memory) => memory.seek(to),
        }
    }
}

/// Opens the asset file at `path` for reading, buffered.
pub fn open(path: impl AsRef<Path>) -> io::Result<Opened> {
    let path = path.as_ref();
    match layers() {
        Some(layers) => layers.open_file(path),
        None => Ok(Opened::File(BufReader::new(File::open(path)?))),
    }
}

/// The default asset source of Bevy's asset server over the layers: a loose file first, through
/// Bevy's own file reader, then the archives.
pub struct AssetFiles {
    #[cfg(not(target_arch = "wasm32"))]
    loose: FileAssetReader,
}

impl AssetFiles {
    /// The asset files under `root`, which [`init`] opened.
    pub fn new(root: &Path) -> Self {
        #[cfg(target_arch = "wasm32")]
        let _ = root;
        Self {
            #[cfg(not(target_arch = "wasm32"))]
            loose: FileAssetReader::new(root),
        }
    }

    /// Lists every entry directly in `path`, merging loose files on disk with archived entries
    /// from `layers` when present, so a loose override directory never hides archived siblings.
    async fn read_directory_with(
        &self,
        path: &Path,
        layers: Option<&Layers>,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        if let Some(layers) = layers {
            let names = layers
                .names_in(path)
                .map_err(|_| AssetReaderError::NotFound(layers.root.join(path)))?;
            let paths: Vec<PathBuf> = names.into_iter().map(|n| path.join(n)).collect();
            return Ok(Box::new(stream::iter(paths)));
        }
        #[cfg(not(target_arch = "wasm32"))]
        return self.loose.read_directory(path).await;
        #[cfg(target_arch = "wasm32")]
        Err(AssetReaderError::NotFound(path.to_owned()))
    }
}

/// An archived asset's data, by its path relative to the assets.
fn archived(path: &Path) -> Option<Vec<u8>> {
    layers()?.archived(&name_of(path)?)?.ok()
}

/// Counter ensuring sibling temporary paths are unique within one process alongside the PID.
static PARTIAL: AtomicU64 = AtomicU64::new(0);

/// A unique sibling temporary path beside `path` (`<path>.partial.<pid>.<n>`), so concurrent
/// writes or multiple game instances never collide on a shared temp filename.
pub(crate) fn partial_path(path: &Path) -> PathBuf {
    let n = PARTIAL.fetch_add(1, Ordering::Relaxed);
    let mut partial = path.as_os_str().to_owned();
    // The browser's store keeps apart what ends so (`web/vault.js`), and a page has no process.
    #[cfg(target_arch = "wasm32")]
    partial.push(format!(".{n}.partial"));
    #[cfg(not(target_arch = "wasm32"))]
    partial.push(format!(".partial.{}.{n}", std::process::id()));
    PathBuf::from(partial)
}

/// Writes `bytes` to `path` in the browser's store: under a name of its own first
/// ([`partial_path`]), moved over `path` once whole.
#[cfg(target_arch = "wasm32")]
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    let partial = partial_path(path);
    archive::web::write(&partial, bytes)?;
    archive::web::rename(&partial, path)
}

/// Writes `bytes` to `path` durably and atomically: creates missing parent directories, writes
/// into a unique sibling temporary file ([`partial_path`]), syncs it to disk (`sync_all`), closes
/// it, and renames it over `path`, removing the temporary file on any error.
#[cfg(not(target_arch = "wasm32"))]
pub(crate) fn write_atomic(path: &Path, bytes: &[u8]) -> io::Result<()> {
    if let Some(dir) = path.parent()
        && !dir.as_os_str().is_empty()
    {
        fs::create_dir_all(dir)?;
    }
    let partial = partial_path(path);
    let written = (|| -> io::Result<()> {
        let mut file = File::create(&partial)?;
        file.write_all(bytes)?;
        file.sync_all()?;
        drop(file);
        fs::rename(&partial, path)
    })();
    if written.is_err() {
        let _ = fs::remove_file(&partial);
    }
    written
}

/// The asset server's loads under way: each from the reader that [`AssetFiles`] gives it to that
/// reader's drop, as the load ends.
static LOADS: AtomicUsize = AtomicUsize::new(0);
/// The asset server's loads ended since the process started.
static ENDED: AtomicU64 = AtomicU64::new(0);

/// The asset server's loads under way, and those ended since the process started, which the
/// fixed step waits for (`fixed_step`).
pub fn loads() -> (usize, u64) {
    (LOADS.load(Ordering::Acquire), ENDED.load(Ordering::Acquire))
}

/// A reader of [`AssetFiles`], counted in [`loads`] while it lives.
struct Counted<'a>(Box<dyn Reader + 'a>);

impl<'a> Counted<'a> {
    /// `reader` counted as a load under way.
    fn boxed(reader: Box<dyn Reader + 'a>) -> Box<dyn Reader + 'a> {
        LOADS.fetch_add(1, Ordering::AcqRel);
        Box::new(Self(reader))
    }
}

impl Drop for Counted<'_> {
    fn drop(&mut self) {
        // Ended first, so that no load is seen neither under way nor ended.
        ENDED.fetch_add(1, Ordering::AcqRel);
        LOADS.fetch_sub(1, Ordering::AcqRel);
    }
}

impl AsyncRead for Counted<'_> {
    fn poll_read(
        self: Pin<&mut Self>,
        cx: &mut Context<'_>,
        buf: &mut [u8],
    ) -> Poll<io::Result<usize>> {
        Pin::new(&mut self.get_mut().0).poll_read(cx, buf)
    }
}

impl Reader for Counted<'_> {
    fn read_to_end<'b>(
        &'b mut self,
        buf: &'b mut Vec<u8>,
    ) -> StackFuture<'b, io::Result<usize>, STACK_FUTURE_SIZE> {
        self.0.read_to_end(buf)
    }

    fn seekable(&mut self) -> Result<&mut dyn SeekableReader, ReaderNotSeekableError> {
        self.0.seekable()
    }
}

#[cfg(target_arch = "wasm32")]
impl AssetReader for AssetFiles {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<Box<dyn Reader + 'a>, AssetReaderError> {
        let missing = || AssetReaderError::NotFound(path.to_owned());
        let (layers, name) = layers().zip(name_of(path)).ok_or_else(missing)?;
        for archive in &layers.archives {
            if let Some(loaded) = archive.load(&name).await {
                loaded?;
                break;
            }
        }
        // The loader takes the data apart as soon as it has it.
        archive::web::turn().await;
        let data = archived(path).ok_or_else(missing)?;
        Ok(Counted::boxed(Box::new(VecReader::new(data))))
    }

    async fn read_meta<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<dyn Reader + 'a>, AssetReaderError> {
        Err(AssetReaderError::NotFound(path.to_owned()))
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        let names = layers()
            .and_then(|l| l.names_in(&l.root.join(path)).ok())
            .ok_or_else(|| AssetReaderError::NotFound(path.to_owned()))?;
        let entries: Vec<_> = names.into_iter().map(|name| path.join(name)).collect();
        Ok(Box::new(stream::iter(entries)))
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        Ok(layers().is_some_and(|l| l.names_in(&l.root.join(path)).is_ok()))
    }
}

#[cfg(not(target_arch = "wasm32"))]
impl AssetReader for AssetFiles {
    async fn read<'a>(&'a self, path: &'a Path) -> Result<Box<dyn Reader + 'a>, AssetReaderError> {
        match self.loose.read(path).await {
            Ok(reader) => Ok(Counted::boxed(Box::new(reader))),
            Err(AssetReaderError::NotFound(missing)) => match archived(path) {
                Some(data) => Ok(Counted::boxed(Box::new(VecReader::new(data)))),
                None => Err(AssetReaderError::NotFound(missing)),
            },
            Err(e) => Err(e),
        }
    }

    async fn read_meta<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<dyn Reader + 'a>, AssetReaderError> {
        let reader = self.loose.read_meta(path).await?;
        Ok(Box::new(reader))
    }

    async fn read_directory<'a>(
        &'a self,
        path: &'a Path,
    ) -> Result<Box<PathStream>, AssetReaderError> {
        self.read_directory_with(path, layers()).await
    }

    async fn is_directory<'a>(&'a self, path: &'a Path) -> Result<bool, AssetReaderError> {
        if self.loose.is_directory(path).await.unwrap_or(false) {
            return Ok(true);
        }
        Ok(layers().is_some_and(|layers| {
            let Some(name) = name_of(path) else {
                return false;
            };
            let name = format!("{name}/");
            layers
                .archives
                .iter()
                .any(|a| a.names().any(|k| k.starts_with(&name)))
        }))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A ZIP of `files`, the even ones stored and the odd ones deflated.
    fn zip(path: &Path, files: &[(&str, &[u8])]) {
        let mut writer = archive::Writer::create(path).unwrap();
        for (index, (name, data)) in files.iter().enumerate() {
            writer.add(name, data, index % 2 == 1).unwrap();
        }
        writer.finish().unwrap();
    }

    fn scratch(name: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("opensacred-files-{name}-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_path_takes_the_first_layer_that_has_it() {
        let root = scratch("layers");
        let text = b"( voices: [] )".repeat(20);
        zip(
            &root.join("data.zip"),
            &[
                ("tables/items.ron", b"[]"),
                ("tables/voices.ron", &text),
                ("tables/balance.ron", b"base"),
            ],
        );
        fs::create_dir_all(root.join(OVERLAYS)).unwrap();
        zip(
            &root.join(OVERLAYS).join("mod.zip"),
            &[("tables/balance.ron", b"overlay")],
        );
        fs::create_dir_all(root.join("tables")).unwrap();
        fs::write(root.join("tables/items.ron"), "loose").unwrap();
        let layers = Layers::open(&root).unwrap();
        assert_eq!(layers.archives(), 2);
        // The loose file before the archives, an overlay before the base, a deflated entry.
        assert_eq!(
            layers.read(&root.join("tables/items.ron")).unwrap(),
            b"loose"
        );
        assert_eq!(
            layers.read(&root.join("tables/balance.ron")).unwrap(),
            b"overlay"
        );
        assert_eq!(layers.read(&root.join("tables/voices.ron")).unwrap(), text);
        assert!(layers.exists(&root.join("tables/voices.ron")));
        // A path through `..`, as the world names its atlases.
        assert_eq!(
            layers
                .read(&root.join("world/../tables/voices.ron"))
                .unwrap(),
            text
        );
        assert_eq!(name_of(Path::new("../tables")), None);
        assert!(!layers.exists(&root.join("tables/none.ron")));
        assert!(layers.read(&root.join("tables/none.ron")).is_err());
        let names: Vec<String> = layers
            .names_in(&root.join("tables"))
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(names, ["balance.ron", "items.ron", "voices.ron"]);
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn relative_asset_paths_resolve_against_root_and_merge_loose_with_archived() {
        let root = scratch("relative");
        zip(
            &root.join("data.zip"),
            &[
                ("ui/fonts/antqs__.ttf", b"archived-font"),
                ("textures/ui/archived.png", b"arch"),
            ],
        );
        fs::create_dir_all(root.join("ui/fonts")).unwrap();
        fs::write(root.join("ui/fonts/antqs__.ttf"), b"loose-font").unwrap();
        fs::create_dir_all(root.join("textures/ui")).unwrap();
        fs::write(root.join("textures/ui/loose_only.png"), b"loose").unwrap();

        let layers = Layers::open(&root).unwrap();
        // Relative asset paths resolve under `root` rather than CWD: loose override wins over
        // archive, and loose-only files exist, read, and open directly from disk.
        assert_eq!(
            layers.read(Path::new("ui/fonts/antqs__.ttf")).unwrap(),
            b"loose-font"
        );
        assert!(layers.exists(Path::new("textures/ui/loose_only.png")));
        assert_eq!(
            layers
                .read(Path::new("textures/ui/loose_only.png"))
                .unwrap(),
            b"loose"
        );
        let mut opened = layers
            .open_file(Path::new("textures/ui/loose_only.png"))
            .unwrap();
        assert!(matches!(opened, Opened::File(_)));
        let mut buf = Vec::new();
        opened.read_to_end(&mut buf).unwrap();
        assert_eq!(buf, b"loose");

        let mut arch_opened = layers
            .open_file(Path::new("textures/ui/archived.png"))
            .unwrap();
        assert!(matches!(arch_opened, Opened::Memory(_)));
        buf.clear();
        arch_opened.read_to_end(&mut buf).unwrap();
        assert_eq!(buf, b"arch");

        // Relative `dir` in `names_in` and `AssetFiles::read_directory_with` merges loose siblings
        // with archived siblings instead of hiding archived entries behind a loose directory.
        let names: Vec<String> = layers
            .names_in(Path::new("textures/ui"))
            .unwrap()
            .into_iter()
            .collect();
        assert_eq!(names, ["archived.png", "loose_only.png"]);

        let reader = AssetFiles::new(&root);
        let stream = bevy::tasks::futures_lite::future::block_on(
            reader.read_directory_with(Path::new("textures/ui"), Some(&layers)),
        )
        .unwrap();
        let listed: Vec<PathBuf> = bevy::tasks::futures_lite::future::block_on(
            bevy::tasks::futures_lite::stream::StreamExt::collect(stream),
        );
        assert_eq!(
            listed,
            vec![
                PathBuf::from("textures/ui/archived.png"),
                PathBuf::from("textures/ui/loose_only.png"),
            ]
        );
        fs::remove_dir_all(root).unwrap();
    }

    #[test]
    fn partial_paths_are_unique_siblings_and_write_atomic_replaces_or_cleans_up() {
        let root = scratch("atomic");
        let target = root.join("nested").join("save.ron");

        // Successive sibling paths carry the PID and a strictly increasing counter.
        let first = partial_path(&target);
        let second = partial_path(&target);
        assert_ne!(first, second);
        assert_eq!(first.parent(), target.parent());
        assert_eq!(second.parent(), target.parent());
        let pid = std::process::id().to_string();
        let first_name = first.file_name().unwrap().to_string_lossy();
        assert!(
            first_name.starts_with(&format!("save.ron.partial.{pid}.")),
            "{first_name}"
        );

        // Creates parent dirs, writes content, replaces existing content, and leaves no sibling
        // partial files behind.
        write_atomic(&target, b"first").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"first");
        write_atomic(&target, b"second").unwrap();
        assert_eq!(fs::read(&target).unwrap(), b"second");
        let entries: Vec<String> = fs::read_dir(target.parent().unwrap())
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .collect();
        assert_eq!(entries, ["save.ron"]);

        // On rename failure (target is a directory), the error surfaces and no partial file leaks.
        let dir_target = root.join("as_dir");
        fs::create_dir_all(&dir_target).unwrap();
        assert!(write_atomic(&dir_target, b"fail").is_err());
        let left: Vec<String> = fs::read_dir(&root)
            .unwrap()
            .map(|e| e.unwrap().file_name().to_string_lossy().into_owned())
            .filter(|name| name.contains(".partial."))
            .collect();
        assert!(left.is_empty(), "{left:?}");

        fs::remove_dir_all(root).unwrap();
    }
}
