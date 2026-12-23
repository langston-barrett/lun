# `files` command: missing

## Files

### `lun.toml`

```toml
[[linter]]
name = "echo"
cmd = "echo"
files = { cmd = "cat list.txt" }
```

### `list.txt`

```
nope.py
```

## Command

```sh
lun run
```

```
`files` command printed something that is not a file: <TEMP>/nope.py
cat list.txt
```
