# Command with one argument that isn't a file

Test that the argument of a command isn't mistaken for a missing file.

## Files

### `lun.toml`

```toml
[[linter]]
name = "fail"
cmd = "ls no-such-file"
files = ["*.txt"]
args = "none"
```

### `a.txt`

```
a
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/2] Planning
[2/2] Planning
[1/1] fail (1/1)
FAILED:
ls no-such-file
ls: cannot access 'no-such-file': No such file or directory
[0/1] 1 error
```
