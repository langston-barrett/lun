# `cache_together` with `args = "one"`

## Files

### `lun.toml`

```toml
[[linter]]
name = "echo"
cmd = "echo"
files = ["*.toml"]
args = "one"
cache_together = true
```

## Command

```sh
lun run
```

```
`cache_together` conflicts with `args = "one"` for `echo`
```
