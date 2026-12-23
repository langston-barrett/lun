//! Run the commands of `files = { cmd = "..." }`

use std::{
    collections::{BTreeSet, HashSet},
    fs,
    num::NonZeroUsize,
    path::{Component, Path, PathBuf},
    process,
};

use anyhow::{Context as _, Result, bail};
use rayon::prelude::*;
use tracing::debug;

use crate::{file::File, run::filter, tool};

/// Replace [`tool::Files::Cmd`] with [`tool::Files::Listed`] in each tool.
pub(crate) fn resolve(
    tools: &[tool::Tool],
    cwd: &Path,
    cores: NonZeroUsize,
) -> Result<Vec<tool::Tool>> {
    if !tools.iter().any(|t| matches!(t.files, tool::Files::Cmd(_))) {
        return Ok(tools.to_vec());
    }
    let pool = rayon::ThreadPoolBuilder::new()
        .num_threads(cores.get())
        .build()
        .context("Failed to create rayon thread pool")?;
    pool.install(|| {
        tools
            .par_iter()
            .map(|tool| {
                let mut tool = tool.clone();
                if let tool::Files::Cmd(cmd) = &tool.files {
                    tool.files = tool::Files::Listed {
                        paths: list(cmd, cwd)?,
                        uncollected: Vec::new(),
                    };
                }
                Ok(tool)
            })
            .collect()
    })
}

/// Find the listed files that are not among the `collected` ones, but match the
/// `only` and `skip` globs.
pub(crate) fn add_uncollected(
    tools: &mut [tool::Tool],
    collected: &[File],
    only: &[String],
    skip: &[String],
) -> Result<()> {
    let collected = collected
        .iter()
        .map(|f| f.path.as_path())
        .collect::<HashSet<_>>();
    for tool in tools {
        if let tool::Files::Listed { paths, uncollected } = &mut tool.files {
            let mut missing = paths
                .iter()
                .filter(|p| !collected.contains(p.as_path()))
                .cloned()
                .collect();
            filter::filter(only, skip, &mut missing)?;
            *uncollected = missing.into_iter().map(File::new).collect::<Result<_>>()?;
        }
    }
    Ok(())
}

fn list(cmd: &str, cwd: &Path) -> Result<BTreeSet<PathBuf>> {
    let mut parts = cmd.split_whitespace();
    let Some(exe) = parts.next() else {
        bail!("Empty `files` command");
    };
    let output = process::Command::new(exe)
        .args(parts)
        .current_dir(cwd)
        .output()
        .with_context(|| format!("Failed to execute `files` command: {cmd}"))?;
    if !output.status.success() {
        bail!(
            "`files` command failed: {cmd}\n{}",
            String::from_utf8_lossy(&output.stderr).trim_end()
        );
    }
    let root = fs::canonicalize(cwd)
        .with_context(|| format!("Failed to resolve directory: {}", cwd.display()))?;
    let mut paths = BTreeSet::new();
    for name in split(&output.stdout) {
        let path = normalize(&to_path(name)?, cwd, &root);
        // A missing file could otherwise be mistaken for an unchanged one.
        if !path.is_file() {
            bail!(
                "`files` command printed something that is not a file: {}\n{cmd}",
                path.display()
            );
        }
        debug!("Listed {}", path.display());
        paths.insert(path);
    }
    Ok(paths)
}

/// Split on NUL if there are any, otherwise on newlines.
fn split(output: &[u8]) -> impl Iterator<Item = &[u8]> {
    let sep = if output.contains(&0) { 0 } else { b'\n' };
    output.split(move |b| *b == sep).filter(|s| !s.is_empty())
}

#[cfg(unix)]
#[allow(clippy::unnecessary_wraps)]
fn to_path(name: &[u8]) -> Result<PathBuf> {
    use std::os::unix::ffi::OsStrExt as _;
    Ok(PathBuf::from(std::ffi::OsStr::from_bytes(name)))
}

#[cfg(not(unix))]
fn to_path(name: &[u8]) -> Result<PathBuf> {
    Ok(PathBuf::from(std::str::from_utf8(name)?))
}

/// Spell paths like those in [`super::collect`]: `cwd` joined with a plain
/// relative path. `root` is the absolute path of `cwd`.
fn normalize(path: &Path, cwd: &Path, root: &Path) -> PathBuf {
    let mut path = root.join(path);
    if !path.starts_with(root) || path.components().any(|c| c == Component::ParentDir) {
        path = fs::canonicalize(&path).unwrap_or(path);
    }
    match path.strip_prefix(root) {
        Ok(rel) => cwd.join(rel.components().collect::<PathBuf>()),
        Err(_) => path,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(output: &[u8]) -> Vec<&[u8]> {
        split(output).collect()
    }

    #[test]
    fn split_newline() {
        assert_eq!(names(b"a b\nc\n"), [b"a b".as_slice(), b"c"]);
        assert!(names(b"").is_empty());
    }

    #[test]
    fn split_nul() {
        assert_eq!(names(b"a\nb\0c\0"), [b"a\nb".as_slice(), b"c"]);
    }

    #[test]
    fn normalize_paths() {
        let dir = tempfile::tempdir().unwrap();
        let root = fs::canonicalize(dir.path()).unwrap();
        fs::create_dir(root.join("a")).unwrap();
        fs::write(root.join("a/b"), "").unwrap();
        let absolute = root.join("a/b");
        for p in ["a/b", "./a/b", "a/./b", "a//b", "a/../a/b"]
            .map(Path::new)
            .into_iter()
            .chain([absolute.as_path()])
        {
            let normal = normalize(p, Path::new("."), &root);
            assert_eq!(normal.as_os_str(), "./a/b", "{}", p.display());
        }
        let outside = normalize(Path::new("/dev/null"), Path::new("."), &root);
        assert_eq!(outside, Path::new("/dev/null"));
    }
}
