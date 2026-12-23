# Changelog

<!-- https://keepachangelog.com/en/1.0.0/ -->

## [0.14.0] - 2026-12-23

[0.14.0]: https://github.com/langston-barrett/lun/releases/tag/v0.14.0

### Added

- Add `clang-format` to known formatters
- Add `clang-tidy` to known linters
- Add `cache_together` to cache the result for all files of a tool together
- Allow `files` to be the output of a command: `files = { cmd = "..." }`

### Fixed

- Run commands that have exactly one argument, even if it isn't a file
- Don't read a cache that another run has only half written
- Run formatters and fixers again if a problem that they fixed comes back
- Don't cache a file as unchanged from `refs` if `git` fails
- Only run on staged files with `--staged`, instead of on all files

## [0.13.0] - 2026-02-26

[0.13.0]: https://github.com/langston-barrett/lun/releases/tag/v0.13.0
### Added

- Add `hlint` to known linters

### Fixed

- Don't create cache directory when `--no-cache`/`--fresh` is used
- Fix `--color` flag and `files = ["*"]` for `cargo test`

## [0.12.0] - 2026-02-03

[0.12.0]: https://github.com/langston-barrett/lun/releases/tag/v0.12.0
### Added

- Add `cargo test` to known linters

## [0.11.0] - 2026-02-02

[0.11.0]: https://github.com/langston-barrett/lun/releases/tag/v0.11.0

### Changed

- Major overhaul of progress reporting:

  - New output format: `[5/32] clippy (1/1), ttlint (2-3/8), ruff (6/10)...`
  - Stream output of longest-running command after 1s
  - Always output a summary line, even in case of failure(s)
  - Colors!
  - Added duration to final report (see `--print-timings`)
  - `[0/?] Collecting files` line is now erased when commands start running
  - Terminal width is detected and used to limit output
  - Only 10% of `[M/N] Planning` messages are printed
  - `--watch` now properly clears the terminal

### Fixed

- Fixed a bug where tools with `include_unchanged = true` always reran.

## [0.10.0] - 2026-01-29

[0.10.0]: https://github.com/langston-barrett/lun/releases/tag/v0.10.0

- Add `--vcs` file for only running on files from `git ls-files`.

## [0.9.0] - 2026-01-28

[0.9.0]: https://github.com/langston-barrett/lun/releases/tag/v0.9.0

- BREAKING CHANGE: Improvements to specification of arguments. Replace
  `granularity` with `args` and `include_unchanged`.

## [0.8.1] - 2026-01-26

[0.8.1]: https://github.com/langston-barrett/lun/releases/tag/v0.8.1

- Fix bug in `ignore`

## [0.8.0] - 2026-01-26

[0.8.0]: https://github.com/langston-barrett/lun/releases/tag/v0.8.0

- Add `bash -n`, `jq null`, and `make -n` to known linters
- Add `known` subcommand that prints known tools
- Search for configuration file in parent directories
- Fixes and improvements for progress reporting

## [0.7.1] - 2026-01-19

[0.7.1]: https://github.com/langston-barrett/lun/releases/tag/v0.7.1

- Fix a bug in the `--check` command for `cargo fmt`

## [0.7.0] - 2026-01-19

[0.7.0]: https://github.com/langston-barrett/lun/releases/tag/v0.7.0

- Ignore image files by default (see `no_default_ignores` to override this)
- `lun init` now uses `[[tool]]`
- Fix two newline-related bugs in command-line output
- Fix a bug where setting `configs = []` in a `[[tool]]` was ignored

## [0.6.0] - 2025-12-20

[0.6.0]: https://github.com/langston-barrett/lun/releases/tag/v0.6.0

- Also include relevant environment variables in cache keys
- More statistics in `cache stats`
- Add `cache entry` subcommand for freeform cache usage
- Add [tagref](https://github.com/stepchowfun/tagref/) to known tools
- Add `[[tool]]` list to config for quickly specifying known tools

## [0.5.0] - 2025-12-16

[0.5.0]: https://github.com/langston-barrett/lun/releases/tag/v0.5.0

- Add `--no-cache` flag to disable cache
- Add `--no-refs` flag to ignore any refs from CLI or config file
- Add `--fresh` flag equivalent to `--no-cache --no-refs`
- Add cache size limit (config: `cache_size`, cli: `--cache-size`)
- Add cache management commands (`cache {gc,rm,stats}`)

## [0.4.0] - 2025-12-15

[0.4.0]: https://github.com/langston-barrett/lun/releases/tag/v0.4.0

- Reduce mixing of output in logs
- Overhaul handling of file modification times. Enable `mtime` by default.

## [0.3.0] - 2025-12-15

[0.3.0]: https://github.com/langston-barrett/lun/releases/tag/v0.3.0

- **BREAKING**: Split `[[tool]]` into `[[linter]]` and `[[formatter]]` arrays.
- Add `taplo` to the known tools
- Add global `ignore` array
- Add working directory configuration to tools (`cd`)

## [0.2.0] - 2025-12-15

[0.2.0]: https://github.com/langston-barrett/lun/releases/tag/v0.2.0

- `tool.files` now requires a list of globs
- Add `tool.ignore` for ignoring a list of globs
- Add more flags and tools to `--init`
- Ignore mtimes if `lun.toml` has changed
- Fix GitHub Actions

## [0.1.1] - 2025-12-14

[0.1.1]: https://github.com/langston-barrett/lun/releases/tag/v0.1.1

- Fix publishing of release artifacts.

## [0.1.0] - 2025-12-14

[0.1.0]: https://github.com/langston-barrett/lun/releases/tag/v0.1.0

Initial release!
