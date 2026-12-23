# `files = { cmd = "..." }`, all files ignored by git

Test that listed files are used even if no others are found, and even if they
are images, which are ignored by default.

## Files

### `lun.toml`

```toml
[[linter]]
name = "echo"
cmd = "echo"
files = { cmd = "printf a.svg\\nb.txt" }
ignore = ["*.txt"]
```

### `.git/HEAD`

```
```

### `.gitignore`

```
*
```

### `a.svg`

```
a
```

### `b.txt`

```
b
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/1] echo (1/1)
[1/1] 1 file linted
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[0/0] 0 files linted
```

## Command

The file can be selected.

```sh
lun run --fresh --only-files=*.svg
```

```
[0/?] Collecting files
[1/1] echo (1/1)
[1/1] 1 file linted
```

## Command

```sh
lun run --fresh --skip-files=*.svg
```

```
[0/?] Collecting files
[0/0] 0 files linted
```
