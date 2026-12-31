//! Linked Git worktree discovery for development runs: resolves the worktree root and the main
//! repository checkout's `assets/` directory from `.git` metadata without linking
//! `opensacred-locate` into runtime game builds.

use std::path::{Path, PathBuf};

/// Makes `path` absolute and collapses `.` and `..` components without Windows verbatim prefixes.
fn normalize_path(path: &Path) -> Option<PathBuf> {
    let abs = std::path::absolute(path).ok()?;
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
    Some(normalized)
}

/// The root of the Git checkout or linked worktree containing `dir`, found by walking ancestors
/// for a `.git` directory or file.
#[must_use]
pub(crate) fn worktree_root(dir: &Path) -> Option<PathBuf> {
    let abs = normalize_path(dir)?;
    abs.ancestors()
        .find(|ancestor| ancestor.join(".git").exists())
        .map(Path::to_path_buf)
}

/// Resolves the `.git` directory of `worktree`, either `worktree/.git` when a directory or the
/// `gitdir:` target read from a linked worktree's `.git` file.
fn git_dir(worktree: &Path) -> Option<PathBuf> {
    let dot_git = worktree.join(".git");
    if dot_git.is_dir() {
        return normalize_path(&dot_git);
    }
    if !dot_git.is_file() {
        return None;
    }
    let text = std::fs::read_to_string(&dot_git).ok()?;
    let target = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("gitdir:"))?
        .trim();
    if target.is_empty() {
        return None;
    }
    let path = PathBuf::from(target);
    let resolved = if path.is_absolute() {
        path
    } else {
        worktree.join(path)
    };
    normalize_path(&resolved)
}

/// The main repository checkout for `worktree`: `worktree` itself for a main checkout, or the
/// parent of the shared `.git` directory (`commondir`) for a linked worktree.
fn main_checkout(worktree: &Path) -> Option<PathBuf> {
    let dot_git = worktree.join(".git");
    if dot_git.is_dir() {
        return normalize_path(worktree);
    }
    let dir = git_dir(worktree)?;
    let common = std::fs::read_to_string(dir.join("commondir"))
        .ok()
        .map(|text| text.trim().to_owned())
        .filter(|text| !text.is_empty())
        .map(|rel| {
            let path = PathBuf::from(rel);
            if path.is_absolute() {
                path
            } else {
                dir.join(path)
            }
        })
        .and_then(|path| normalize_path(&path))
        .or_else(|| dir.ancestors().nth(2).map(Path::to_path_buf))?;
    common.parent().map(Path::to_path_buf)
}

/// The main checkout's `assets/` directory when `from` lies inside a linked worktree whose main
/// checkout holds `assets/`.
#[must_use]
pub(crate) fn main_assets(from: &Path) -> Option<PathBuf> {
    let worktree = worktree_root(from)?;
    let main = main_checkout(&worktree)?;
    let assets = main.join("assets");
    assets.is_dir().then_some(assets)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn resolves_linked_worktree_root_and_main_assets() {
        let base = std::env::temp_dir().join(format!(
            "opensacred-game-worktree-test-{}",
            std::process::id()
        ));
        let _ = std::fs::remove_dir_all(&base);
        let main_dir = base.join("main");
        let common_git = main_dir.join(".git");
        let wt_git = common_git.join("worktrees").join("slot");
        let wt_dir = main_dir.join("worktrees").join("slot");
        let nested = wt_dir.join("crates").join("opensacred-game");
        let assets = main_dir.join("assets");
        std::fs::create_dir_all(&wt_git).unwrap();
        std::fs::create_dir_all(&nested).unwrap();
        std::fs::create_dir_all(&assets).unwrap();
        std::fs::write(wt_git.join("commondir"), "../..\n").unwrap();
        std::fs::write(wt_dir.join(".git"), "gitdir: ../../.git/worktrees/slot\n").unwrap();

        assert_eq!(worktree_root(&nested), normalize_path(&wt_dir));
        assert_eq!(main_assets(&nested), normalize_path(&assets));

        std::fs::remove_dir_all(&base).unwrap();
    }
}
