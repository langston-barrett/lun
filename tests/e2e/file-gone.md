# File that is gone before the tool runs

Test that a tool isn't run on a file that no longer exists, and that this isn't
cached as a success.

## Files

### `lun.toml`

```toml
[[linter]]
name = "remove"
cmd = "rm"
files = ["*.txt"]

[[linter]]
name = "list"
cmd = "ls"
files = ["*.txt"]
```

### `a.txt`

```
a
```

## Command

`ls` would fail.

```sh
lun run
```

```
[0/?] Collecting files
[1/4] Planning
[2/4] Planning
[3/4] Planning
[4/4] Planning
[1/2] remove (1/1)
[2/2] list (1/1)
[2/2] 1 file linted
```

## Command

```sh
printf a > a.txt
```

## Command

The file is back. `ls` was not run on it, so it is run now.

```sh
lun run
```

```
[0/?] Collecting files
[1/4] Planning
[2/4] Planning
[3/4] Planning
[4/4] Planning
[1/1] list (1/1)
[1/1] 1 file linted
```
