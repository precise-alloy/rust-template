//! Filesystem helpers shared by the repository checks, not the published crate.

use std::ffi::OsStr;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::LazyLock;

pub(crate) const MAX_SINGLE_READ_BYTES: usize = 20 * 1024;

pub(crate) fn repo_root() -> &'static Path {
    static ROOT: LazyLock<PathBuf> = LazyLock::new(|| {
        Path::new(env!("CARGO_MANIFEST_DIR"))
            .join("../..")
            .canonicalize()
            .expect("workspace root")
    });
    &ROOT
}

pub(crate) fn read_path(path: &Path) -> String {
    fs::read_to_string(path).unwrap_or_else(|err| panic!("read {}: {err}", path.display()))
}

pub(crate) fn read_rel(rel: &str) -> String {
    read_path(&repo_root().join(rel))
}

pub(crate) fn rel_of(path: &Path) -> String {
    path.strip_prefix(repo_root())
        .expect("path under workspace root")
        .to_string_lossy()
        .replace('\\', "/")
}

pub(crate) fn files_with_ext(rel_dir: &str, ext: &str) -> Vec<PathBuf> {
    let mut files = Vec::new();
    let mut dirs = vec![repo_root().join(rel_dir)];
    while let Some(dir) = dirs.pop() {
        let entries = fs::read_dir(&dir).unwrap_or_else(|e| panic!("read {}: {e}", dir.display()));
        for entry in entries {
            let entry = entry.expect("directory entry");
            let kind = entry.file_type().expect("entry type");
            if kind.is_dir() {
                dirs.push(entry.path());
            } else if kind.is_file() && entry.path().extension() == Some(OsStr::new(ext)) {
                files.push(entry.path());
            }
        }
    }
    files.sort();
    files
}
