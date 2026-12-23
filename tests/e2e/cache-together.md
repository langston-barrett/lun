# `cache_together`

Test that `cache_together = true` caches the result for all files together: a
combination of files is only skipped if that very combination has passed.

## Files

### `lun.toml`

```toml
[[linter]]
name = "test"
cmd = "true"
files = ["*.txt"]
args = "none"
cache_together = true
```

### `x.txt`

```
new
```

### `y.txt`

```
old
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[1/1] test (1/1)
[1/1] 2 files linted
```

## Command

Nothing changed.

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[0/0] 0 files linted
```

## Command

```sh
printf old > x.txt && printf new > y.txt
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[1/1] test (1/1)
[1/1] 2 files linted
```

## Command

```sh
printf new > x.txt
```

## Command

Each file has passed before, but not both together.

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[1/1] test (1/1)
[1/1] 2 files linted
```

## Command

```sh
printf old > y.txt && touch x.txt
```

## Command

The first combination again: the cache does not depend on `mtime`s.

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[0/0] 0 files linted
```

## Command

```sh
rm y.txt
```

## Command

A file was removed.

```sh
lun run
```

```
[0/?] Collecting files
[1/2] Planning
[2/2] Planning
[1/1] test (1/1)
[1/1] 1 file linted
```

## Command

Only some files are collected, so the cache is not used...

```sh
lun run --only-files=*x.txt
```

```
[0/?] Collecting files
[1/1] Planning
[1/1] test (1/1)
[1/1] 1 file linted
```

## Command

```sh
printf other > x.txt
```

## Command

```sh
lun run --only-files=*x.txt
```

```
[0/?] Collecting files
[1/1] Planning
[1/1] test (1/1)
[1/1] 1 file linted
```

## Command

...and not filled.

```sh
lun run
```

```
[0/?] Collecting files
[1/2] Planning
[2/2] Planning
[1/1] test (1/1)
[1/1] 1 file linted
```
