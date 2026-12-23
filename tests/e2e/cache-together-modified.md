# `cache_together`: file modified during the run

Test that the result isn't cached if a file changed while the tool ran.

## Files

### `lun.toml`

```toml
[[linter]]
name = "copy"
cmd = "cp"
files = ["*.txt"]
args = "all"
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

`y.txt` changes.

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[1/1] copy (1/1)
[1/1] 2 files linted
```

## Command

`y.txt` is written again, but its content stays the same.

```sh
lun run
```

```
[0/?] Collecting files
[1/3] Planning
[2/3] Planning
[3/3] Planning
[1/1] copy (1/1)
[1/1] 2 files linted
```

## Command

The last result was cached.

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
