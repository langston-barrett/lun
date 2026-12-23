use std::{
    collections::BTreeSet,
    path::{Path, PathBuf},
};

use globset::GlobSet;

use crate::{
    config::Args,
    file::{File, Xxhash},
};

/// Hash of command, config file content, and tool version
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(crate) struct Stamp(pub(crate) Xxhash);

/// Which files a tool operates on
#[derive(Clone, Debug)]
pub(crate) enum Files {
    Globs(GlobSet),
    /// Command that prints the files, replaced by `Listed` in `run::list`
    Cmd(String),
    Listed {
        paths: BTreeSet<PathBuf>,
        /// Those of `paths` that Lūn didn't collect (e.g., because they're in
        /// `.gitignore`)
        uncollected: Vec<File>,
    },
}

impl Files {
    pub(crate) fn is_match(&self, path: &Path) -> bool {
        match self {
            Files::Globs(globs) => globs.is_match(path),
            Files::Cmd(_) => {
                debug_assert!(false, "`files` command was not run");
                false
            }
            Files::Listed { paths, .. } => paths.contains(path),
        }
    }

    pub(crate) fn uncollected(&self) -> &[File] {
        match self {
            Files::Listed { uncollected, .. } => uncollected,
            Files::Globs(_) | Files::Cmd(_) => &[],
        }
    }
}

/// What a cache entry stands for
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Caching {
    /// One file
    Each,
    /// All of the tool's files
    Together,
    /// Like `Together`, but some of the tool's files are missing (e.g., because
    /// of `--staged`) or can't be read, so the cache can't be used.
    Partial,
}

#[derive(Clone, Debug)]
pub(crate) struct Tool {
    pub(crate) name: Option<String>,
    pub(crate) cmd: String,
    pub(crate) files: Files,
    pub(crate) ignore: Option<GlobSet>,
    pub(crate) args: Args,
    pub(crate) caching: Caching,
    pub(crate) include_unchanged: bool,
    pub(crate) stamp: Stamp,
    pub(crate) cd: Option<PathBuf>,
    pub(crate) configs: Vec<PathBuf>,
    /// Whether this tool may modify files in-place (formatters, linters in fix mode).
    /// When true, `done()` re-reads file content/mtime after running to avoid caching stale state.
    pub(crate) modifies_files: bool,
}

impl Tool {
    pub(crate) fn display_name(&self) -> &str {
        self.name.as_ref().unwrap_or(&self.cmd)
    }
}
