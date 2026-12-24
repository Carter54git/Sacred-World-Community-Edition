//! Exclusive writer lock for `assets-src/` and `assets/` (#5873; docs/03 §3.5): prevents parallel
//! converter runs from rewriting the same checkout's assets at once, naming the current holder on
//! refusal without cross-agent messaging.

use std::collections::BTreeMap;
use std::fs::{File, OpenOptions, TryLockError};
use std::path::{Path, PathBuf};
use std::time::{SystemTime, UNIX_EPOCH};

use anyhow::{Context, Result, bail};
use serde::{Deserialize, Serialize};

/// Metadata recorded beside a lock file so a refused writer can name who holds it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
struct Holder {
    /// Process identifier of the holding converter run.
    pid: u32,
    /// Converter subcommand that holds the lock.
    command: String,
    /// Normalized directory root covered by this lock.
    target: String,
    /// Git worktree root where the holding converter was started, if inside a checkout.
    worktree: Option<String>,
    /// Git branch of `worktree`, if known.
    branch: Option<String>,
    /// Unix timestamp in seconds when the lock was acquired.
    since: u64,
}

/// One OS-level exclusive lock file and its companion holder metadata.
struct Guard {
    /// Open file carrying the OS exclusive lock until dropped.
    file: File,
    /// Companion JSON file describing the holder, removed on drop when still ours.
    holder_path: PathBuf,
    /// PID written into `holder_path`.
    pid: u32,
}

impl Drop for Guard {
    fn drop(&mut self) {
        let ours = std::fs::read_to_string(&self.holder_path)
            .ok()
            .and_then(|text| serde_json::from_str::<Holder>(&text).ok())
            .is_some_and(|holder| holder.pid == self.pid);
        if ours {
            let _ = std::fs::remove_file(&self.holder_path);
        }
        let _ = self.file.unlock();
    }
}

/// Holds exclusive OS locks on every target asset root written by a converter run.
pub struct AssetsLock {
    /// Acquired guards kept alive for the run's duration.
    _guards: Vec<Guard>,
}

/// Default directory where converter lock files live outside the repository.
fn default_locks_dir() -> PathBuf {
    std::env::var_os("LOCALAPPDATA")
        .map_or_else(std::env::temp_dir, PathBuf::from)
        .join("OpenSacred")
        .join("locks")
}

/// FNV-1a 64-bit hash used to key lock files by normalized target root.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| {
        (hash ^ u64::from(byte)).wrapping_mul(0x0100_0000_01b3)
    })
}

/// Normalizes a path for cross-call lock keying (lowercase with backslashes on Windows).
fn normalize(path: &Path) -> String {
    let text = path.to_string_lossy();
    if cfg!(windows) {
        let s = text.replace('/', "\\").to_lowercase();
        let trimmed = s.trim_end_matches('\\');
        if trimmed.ends_with(':') {
            format!("{trimmed}\\")
        } else {
            trimmed.to_owned()
        }
    } else {
        let trimmed = text.trim_end_matches('/');
        if trimmed.is_empty() && text.starts_with('/') {
            "/".to_owned()
        } else {
            trimmed.to_owned()
        }
    }
}

/// Resolves the shared asset root for an output directory (`assets-src` or `assets` share their
/// parent directory, so extracting masters and building assets in the same checkout serialize).
fn lock_root(output_dir: &Path) -> Result<PathBuf> {
    let abs = std::path::absolute(output_dir)
        .with_context(|| format!("resolving {}", output_dir.display()))?;
    let mut normalized = PathBuf::new();
    for component in abs.components() {
        match component {
            std::path::Component::CurDir => {}
            std::path::Component::ParentDir => {
                normalized.pop();
            }
            other => normalized.push(other.as_os_str()),
        }
    }
    Ok(normalized
        .parent()
        .map_or_else(|| normalized.clone(), Path::to_path_buf))
}

/// Current Unix timestamp in seconds.
fn now_secs() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| d.as_secs())
}

/// Formats a refusal message from a companion `Holder` file when available.
fn describe_holder(holder_path: &Path, target: &str) -> String {
    let Some(holder) = std::fs::read_to_string(holder_path)
        .ok()
        .and_then(|text| serde_json::from_str::<Holder>(&text).ok())
    else {
        return format!(
            "assets under {target} are locked by another opensacred-convert run: wait for it to finish"
        );
    };
    let minutes = now_secs().saturating_sub(holder.since) / 60;
    let mut details = vec![format!("command {}", holder.command)];
    if let Some(branch) = holder.branch {
        details.push(format!("branch {branch}"));
    }
    if let Some(worktree) = holder.worktree {
        details.push(format!("worktree {worktree}"));
    }
    details.push(format!("pid {}", holder.pid));
    format!(
        "assets under {target} are locked by another opensacred-convert run ({}) for {minutes} min: \
         wait for it to finish",
        details.join(", ")
    )
}

/// Acquires exclusive locks for the parent roots of `outputs` under `locks_dir`.
fn acquire_in(outputs: &[PathBuf], command: &str, locks_dir: &Path) -> Result<AssetsLock> {
    if outputs.is_empty() {
        return Ok(AssetsLock {
            _guards: Vec::new(),
        });
    }
    let mut unique: BTreeMap<String, PathBuf> = BTreeMap::new();
    for output in outputs {
        let root = lock_root(output)?;
        let key = normalize(&root);
        unique.entry(key).or_insert(root);
    }
    std::fs::create_dir_all(locks_dir)
        .with_context(|| format!("creating {}", locks_dir.display()))?;
    let worktree = std::env::current_dir()
        .ok()
        .and_then(|cwd| opensacred_locate::worktree_root(&cwd));
    let branch = worktree.as_deref().and_then(opensacred_locate::git_branch);
    let pid = std::process::id();
    let since = now_secs();
    let mut guards = Vec::with_capacity(unique.len());
    for (key, root) in unique {
        let stem = format!("assets-{:016x}", fnv1a(key.as_bytes()));
        let lock_path = locks_dir.join(format!("{stem}.lock"));
        let holder_path = locks_dir.join(format!("{stem}.holder.json"));
        let file = OpenOptions::new()
            .create(true)
            .read(true)
            .write(true)
            .truncate(false)
            .open(&lock_path)
            .with_context(|| format!("opening {}", lock_path.display()))?;
        match file.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => {
                bail!("{}", describe_holder(&holder_path, &root.to_string_lossy()));
            }
            Err(TryLockError::Error(error)) => {
                return Err(error).with_context(|| format!("locking {}", lock_path.display()));
            }
        }
        let holder = Holder {
            pid,
            command: command.to_owned(),
            target: root.to_string_lossy().into_owned(),
            worktree: worktree
                .as_ref()
                .map(|path| path.to_string_lossy().into_owned()),
            branch: branch.clone(),
            since,
        };
        let mut json =
            serde_json::to_string_pretty(&holder).context("serializing assets lock holder")?;
        json.push('\n');
        std::fs::write(&holder_path, json)
            .with_context(|| format!("writing {}", holder_path.display()))?;
        guards.push(Guard {
            file,
            holder_path,
            pid,
        });
    }
    Ok(AssetsLock { _guards: guards })
}

/// Acquires exclusive OS locks covering every asset directory in `outputs`.
///
/// # Errors
///
/// Returns an error naming the current holder if another `opensacred-convert` process already
/// holds a lock covering the same root, or on I/O failure.
pub fn acquire_many(outputs: &[PathBuf], command: &str) -> Result<AssetsLock> {
    acquire_in(outputs, command, &default_locks_dir())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scratch(name: &str) -> PathBuf {
        let dir = std::env::temp_dir().join(format!(
            "opensacred-convert-lock-{name}-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(&dir).unwrap();
        dir
    }

    #[test]
    fn a_second_writer_to_the_same_root_is_refused_naming_the_holder() {
        let dir = scratch("refuse");
        let locks = dir.join("locks");
        let checkout = dir.join("checkout");
        let first = acquire_in(&[checkout.join("assets-src")], "textures", &locks).unwrap();
        // A second writer targeting `assets` under the same checkout shares the parent lock.
        let Err(refused) = acquire_in(&[checkout.join("assets")], "build", &locks) else {
            panic!("expected second writer to be refused");
        };
        let message = refused.to_string();
        assert!(message.contains("command textures"), "{message}");
        assert!(
            message.contains(&format!("pid {}", std::process::id())),
            "{message}"
        );
        // Once the first writer releases, the second writer acquires cleanly.
        drop(first);
        let second = acquire_in(&[checkout.join("assets")], "build", &locks).unwrap();
        drop(second);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn all_deduplicates_assets_src_and_assets_under_one_parent() {
        let dir = scratch("dedup");
        let locks = dir.join("locks");
        let checkout = dir.join("checkout");
        let guard = acquire_in(
            &[checkout.join("assets-src"), checkout.join("assets")],
            "all",
            &locks,
        )
        .unwrap();
        assert_eq!(guard._guards.len(), 1);
        drop(guard);
        std::fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn separate_checkouts_do_not_block_each_other() {
        let dir = scratch("separate");
        let locks = dir.join("locks");
        let a = acquire_in(&[dir.join("a").join("assets")], "build", &locks).unwrap();
        let b = acquire_in(&[dir.join("b").join("assets")], "build", &locks).unwrap();
        drop((a, b));
        std::fs::remove_dir_all(&dir).unwrap();
    }
}
