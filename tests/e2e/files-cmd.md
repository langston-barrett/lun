# `files = { cmd = "..." }`

Test that `files` can be the output of a command. Files may be ignored by git,
and other tools don't see them.

## Files

### `lun.toml`

```toml
[[linter]]
name = "newline"
cmd = "echo"
files = { cmd = "cat list.txt" }
args = "none"
cache_together = true

[[linter]]
name = "nul"
cmd = "echo"
files = { cmd = "printf ./a.py\\0dir/b.py\\0" }

[[linter]]
name = "glob"
cmd = "echo"
files = ["*.gen"]
```

### `.git/HEAD`

```
```

### `.gitignore`

```
*.gen
```

### `list.txt`

```
a.py
./dir/b.py
c.gen
```

### `a.py`

```
a
```

### `dir/b.py`

```
b
```

### `c.gen`

```
c
```

### `unlisted.py`

```
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/18] Planning
[2/18] Planning
[3/18] Planning
[4/18] Planning
[5/18] Planning
[6/18] Planning
[7/18] Planning
[8/18] Planning
[9/18] Planning
[10/18] Planning
[11/18] Planning
[12/18] Planning
[13/18] Planning
[14/18] Planning
[15/18] Planning
[16/18] Planning
[17/18] Planning
[18/18] Planning
[1/2] newline (1/1)
[2/2] nul (1/1)
[2/2] 3 files linted
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/18] Planning
[2/18] Planning
[3/18] Planning
[4/18] Planning
[5/18] Planning
[6/18] Planning
[7/18] Planning
[8/18] Planning
[9/18] Planning
[10/18] Planning
[11/18] Planning
[12/18] Planning
[13/18] Planning
[14/18] Planning
[15/18] Planning
[16/18] Planning
[17/18] Planning
[18/18] Planning
[0/0] 0 files linted
```

## Command

```sh
printf changed > c.gen
```

## Command

A listed file changed that git ignores.

```sh
lun run
```

```
[0/?] Collecting files
[1/18] Planning
[2/18] Planning
[3/18] Planning
[4/18] Planning
[5/18] Planning
[6/18] Planning
[7/18] Planning
[8/18] Planning
[9/18] Planning
[10/18] Planning
[11/18] Planning
[12/18] Planning
[13/18] Planning
[14/18] Planning
[15/18] Planning
[16/18] Planning
[17/18] Planning
[18/18] Planning
[1/1] newline (1/1)
[1/1] 3 files linted
```

## Command

```sh
printf changed > unlisted.py
```

## Command

A file changed that is not listed.

```sh
lun run
```

```
[0/?] Collecting files
[1/18] Planning
[2/18] Planning
[3/18] Planning
[4/18] Planning
[5/18] Planning
[6/18] Planning
[7/18] Planning
[8/18] Planning
[9/18] Planning
[10/18] Planning
[11/18] Planning
[12/18] Planning
[13/18] Planning
[14/18] Planning
[15/18] Planning
[16/18] Planning
[17/18] Planning
[18/18] Planning
[0/0] 0 files linted
```

## Command

```sh
printf a.py > list.txt
```

## Command

The list changed.

```sh
lun run
```

```
[0/?] Collecting files
[1/18] Planning
[2/18] Planning
[3/18] Planning
[4/18] Planning
[5/18] Planning
[6/18] Planning
[7/18] Planning
[8/18] Planning
[9/18] Planning
[10/18] Planning
[11/18] Planning
[12/18] Planning
[13/18] Planning
[14/18] Planning
[15/18] Planning
[16/18] Planning
[17/18] Planning
[18/18] Planning
[1/1] newline (1/1)
[1/1] 1 file linted
```
