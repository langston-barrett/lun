use std::io::Write;
use std::{num::NonZeroUsize, path::Path, sync::Arc};

use tracing::{debug, trace};

use crate::{
    cache, file as files, git,
    progress::Progress,
    run::{batch, cmd},
    tool,
};

fn is_match(tool: &tool::Tool, f: &files::File, cwd: &Path) -> bool {
    let path = f.path.as_path();
    if !tool.files.is_match(path) {
        return false;
    }
    if let Some(ignore) = &tool.ignore {
        // Try matching against the path as-is, or stripped of cwd prefix for relative patterns
        let rel_path = path.strip_prefix(cwd).unwrap_or(path);
        if ignore.is_match(path) || ignore.is_match(rel_path) {
            debug!("{}: ignored", f.path.display());
            return false;
        }
    }
    trace!("{}: match", f.path.display());
    true
}

// The workings of this function are described in `doc/cache.md`.
fn need_file<C: cache::Cache + ?Sized>(
    cache: &mut C,
    refs: &[git::Ref],
    mtime_enabled: bool,
    tool: &Arc<tool::Tool>,
    file: &mut files::File,
) -> bool {
    let mtime_key = cache::Key::from_mtime(file, tool);
    if mtime_enabled && !cache.needed(&mtime_key) {
        debug!(
            "{}: not needed for {} (mtime)",
            file.path.display(),
            tool.display_name(),
        );
        if !tool.include_unchanged {
            return false;
        }
    }

    if let Err(e) = file.fill_content_stamp() {
        debug!("{}: failed to read content ({e})", file.path.display());
        return false;
    }

    let content_key = cache::Key::from_content(file, tool);
    if !cache.needed(&content_key) {
        debug!(
            "{}: not needed for {} (content)",
            file.path.display(),
            tool.display_name(),
        );
        if mtime_enabled {
            cache.done(&mtime_key);
        }
        false
    } else if let Ok(false) = git::file_changed_from_refs(&file.path, refs) {
        cache.done(&content_key);
        if mtime_enabled {
            cache.done(&mtime_key);
        }
        false
    } else {
        debug!(
            "{}: needed for {}",
            file.path.display(),
            tool.display_name(),
        );
        true
    }
}

/// Plan a tool that caches its files together: it runs on all or none of them.
///
/// `refs` are not consulted: they can't tell whether a file was deleted.
fn set_command<C: cache::Cache + ?Sized>(
    cache: &mut C,
    mtime_enabled: bool,
    mut tool: tool::Tool,
    mut files: Vec<&mut files::File>,
) -> Option<cmd::Command> {
    if files.is_empty() {
        return None;
    }
    // The tool may depend on the order of its arguments.
    files.sort_by(|a, b| a.path.cmp(&b.path));
    if tool.caching == tool::Caching::Together {
        let mtime_key = mtime_enabled
            .then(|| cache::Key::from_set(files.iter().map(|f| f.mtime_stamp()), &tool));
        if let Some(key) = &mtime_key
            && !cache.needed(key)
        {
            debug!("not needed: {} (mtime)", tool.display_name());
            return None;
        }
        let read = files.iter_mut().try_for_each(|f| f.fill_content_stamp());
        if let Err(e) = read {
            debug!("not using the cache for {}: {e}", tool.display_name());
            tool.caching = tool::Caching::Partial;
        } else {
            let content_key = cache::Key::from_set(files.iter().map(|f| f.content_stamp()), &tool);
            if !cache.needed(&content_key) {
                debug!("not needed: {} (content)", tool.display_name());
                if let Some(key) = &mtime_key {
                    cache.done(key);
                }
                return None;
            }
        }
    }
    Some(cmd::Command {
        tool: Arc::new(tool),
        files: files.into_iter().map(|f| f.clone()).collect(),
    })
}

fn tool_commands<C: cache::Cache + ?Sized, W: Write + ?Sized>(
    tool: &tool::Tool,
    files: &mut [files::File],
    cache: &mut C,
    refs: &[git::Ref],
    mtime_enabled: bool,
    cwd: &Path,
    progress: &mut Progress<'_, W>,
) -> Option<cmd::Command> {
    debug!("Planning for {}", tool.display_name());
    let mut uncollected = tool.files.uncollected().to_vec();
    uncollected.retain(|f| is_match(tool, f, cwd));
    if tool.caching != tool::Caching::Each {
        let matching = files
            .iter_mut()
            .filter(|f| {
                progress.increment();
                progress.write("Planning");
                is_match(tool, f, cwd)
            })
            .chain(uncollected.iter_mut())
            .collect();
        return set_command(cache, mtime_enabled, tool.clone(), matching);
    }
    let tool = Arc::new(tool.clone());
    let refs = git::unchanged_refs_all(&tool.configs, refs);
    let mut any_needed = false;
    let files = files
        .iter_mut()
        .inspect(|_| {
            progress.increment();
            progress.write("Planning");
        })
        .chain(uncollected.iter_mut())
        .filter_map(|f| {
            if is_match(&tool, f, cwd) {
                let needed = need_file(cache, &refs, mtime_enabled, &tool, f);
                any_needed |= needed;
                if needed || tool.include_unchanged {
                    Some(f.clone())
                } else {
                    None
                }
            } else {
                None
            }
        })
        .collect::<Vec<_>>();

    if tool.include_unchanged && !any_needed {
        return None; // #173
    }

    if files.is_empty() {
        None
    } else {
        Some(cmd::Command {
            tool: tool.clone(),
            files,
        })
    }
}

#[allow(clippy::too_many_arguments)]
pub(crate) fn plan<C: cache::Cache + ?Sized, W: Write + ?Sized>(
    cache: &mut C,
    tools: &[tool::Tool],
    files: &[files::File],
    refs: &[git::Ref],
    config_path: Option<&Path>,
    cwd: &Path,
    cores: NonZeroUsize,
    no_batch: bool,
    mtime_enabled: bool,
    progress: &mut Progress<'_, W>,
) -> Vec<batch::Batch> {
    debug!("Collected {} files", files.len());
    if files.is_empty() && tools.iter().all(|t| t.files.uncollected().is_empty()) {
        return Vec::new();
    }
    let refs = match config_path {
        Some(path) => git::unchanged_refs_all(&[path], refs),
        None => refs.to_vec(),
    };
    debug!("{} refs with matching config file", refs.len());
    let mut files = Vec::from(files);
    let mut commands = Vec::with_capacity(tools.len());
    for tool in tools {
        let Some(cmd) = tool_commands(tool, &mut files, cache, &refs, mtime_enabled, cwd, progress)
        else {
            debug!(
                "No needed files for {}",
                tool.name.as_ref().unwrap_or(&tool.cmd)
            );
            continue;
        };
        debug_assert!(
            cmd.tool.caching == tool::Caching::Partial
                || cmd.files.iter().all(|f| f.content_stamp.is_some())
        );
        commands.push(cmd);
    }
    batch::create_jobs(commands, cores, no_batch)
}
