# `files` command: fail

## Files

### `lun.toml`

```toml
[[linter]]
name = "echo"
cmd = "echo"
files = { cmd = "cat nope.txt" }
```

### `list.txt`

```
a
```

## Command

```sh
lun run
```

```
`files` command failed: cat nope.txt
cat: nope.txt: No such file or directory
```
