# Caching

Lūn uses a cache to avoid re-running tools on files that haven't changed. By
default, the cache is stored in `.lun/cache` in the project root. `lun cache`
can be used to manage the cache. The cache is automatically kept below a (small)
maximum size.

## Keys

There are two kinds of cache entry. They both include the following:

- File path
- File metadata, including size, owner UID and GID, and permissions (mode)
- Tool command line
- Tool working directory, if specified
- Metadata of the tool configuration file(s), if specified
- Names and content of relevant environment variables[^env]
- Output of the tool's `--version` flag (if `--careful` is used)

`mtime` entries also include the file modification time.
*Content* entries also include the hash of the file content.

[^env]: Variables that start with `EXE_` where `EXE` is the upper-cased version of the name of the tool binary.

## Sharing a cache

Several checkouts of a project (e.g., Git worktrees) can share a cache with
`--cache`, even if Lūn runs in several of them at once. When runs overlap, the
last one to finish wins: entries from the others can be lost, in which case
those commands run again. The exception is `--ninja`, which writes its build
file to the cache directory, so only one run at a time can use it.

## Caching strategy

Essentially, Lūn operates with three "levels" of cache. From fastest to slowest:

- `mtime` entries (enabled by default, can be disabled with `--no-mtime` or
  `mtime = false`)
- content entries
- Git information (disabled by default, can be enabled with `--refs` or `refs
  = [...]`)

For each (file, tool) pair, Lūn queries the caches from fastest to slowest. If
any return a hit, the pair is skipped. Also, in the case that a faster cache
does not have a hit but a slower one does, Lūn will update the faster caches so
that they return a hit next time.

In detail, for each (file, tool) pair, Lūn does the following:

- If `mtime` is enabled, Lūn first checks if there is an `mtime` cache entry for
  the pair. If so, it skips the pair.
- Otherwise, Lūn checks for a content entry. If present, it saves an `mtime`
  entry and skips the pair.
- Otherwise, if `refs` are enabled, Lūn checks to see if the file is unchanged
  from any of those refs. If so, it saves an content entry and an `mtime` entry
  and skips the pair.
- Otherwise, Lūn runs the tool on the file (possibly in a batch with other
  files).
- If successful, it saves a content entry for the pair. If `mtime` is enabled,
  it also saves an `mtime` entry.

## Caching files together

By default, each file has its own cache entry. That is right for tools that
check files one by one, but not for tools whose result depends on several files
at once, such as tests. If a test passes with a new `x` and an old `y`, and then
with an old `x` and a new `y`, both new files have cache entries, so the test is
skipped when both are new, even though it never ran on that combination. This
can happen after merging two branches.

With `cache_together = true`, a tool has a single entry for all of its files. It
is skipped only if it has succeeded on exactly these files with this content.
When it does run, it runs once, on all of its files. Such tools

- don't use `refs`,
- neither use nor fill the cache if only some files are considered, i.e., with
  `--staged`, `--vcs`, `--only-files`, or `--skip-files`, and
- can't have `args = "one"`.

This is not reliable with `--ninja`, see
[#299](https://github.com/langston-barrett/lun/issues/299).
