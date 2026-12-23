# `files` command that writes a listed file

Test that the file is checked as it is after the command has run.

## Files

### `lun.toml`

```toml
[[linter]]
name = "echo"
cmd = "echo"
files = { cmd = "sh list.sh" }
```

### `list.sh`

```
cp in.txt out.gen
echo out.gen
```

### `in.txt`

```
a
```

### `out.gen`

```
```

## Command

```sh
true
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/4] Planning
[2/4] Planning
[3/4] Planning
[4/4] Planning
[1/1] echo (1/1)
[1/1] 1 file linted
```

## Command

```sh
printf b > in.txt
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/4] Planning
[2/4] Planning
[3/4] Planning
[4/4] Planning
[1/1] echo (1/1)
[1/1] 1 file linted
```

## Command

```sh
true
```

## Command

```sh
lun run
```

```
[0/?] Collecting files
[1/4] Planning
[2/4] Planning
[3/4] Planning
[4/4] Planning
[0/0] 0 files linted
```
