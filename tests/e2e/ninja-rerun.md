# `--ninja`: run again if a file changed

Test that Ninja doesn't take a command to be up to date because it succeeded
before. In debug mode, Lūn runs again with an empty cache and compares the
results, so this fails if the changed file isn't checked.

## Files

### `lun.toml`

```toml
[[linter]]
name = "grep"
cmd = "grep -q good"
files = ["*.txt"]
```

### `a.txt`

```
good
```

## Command

```sh
lun run --ninja
```

```
[0/?] Collecting files
[1/2] Planning
[2/2] Planning
```

## Command

```sh
printf bad > a.txt
```

## Command

```sh
lun run --ninja
```

```
[0/?] Collecting files
[1/2] Planning
[2/2] Planning
```
