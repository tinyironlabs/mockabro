# mockabro

`mockabro` is a minimal CSV generator focused on streaming large outputs with deterministic seeds.

## Quickstart

Create a schema file:

```text
# schema.mab
id,int,min=1,max=1000
score,float,min=0,max=100,decimals=2
active,bool,true_pct=80
token,string,len=16,charset=hex
status,choice,values=active|pending|blocked,weights=80|15|5,blank_pct=5
```

Generate CSV to stdout:

```bash
cargo run -- generate --schema schema.mab --rows 5
```

Generate CSV to a file:

```bash
cargo run -- generate --schema schema.mab --rows 1000 --out /tmp/out.csv
```

## `.mab` Schema Format

Schema files are UTF-8, line-based text files.

- Ignore blank lines.
- Ignore lines starting with `#`.
- Each non-comment line format:
  - `name,type[,key=value[,key=value...]]`
- Tokens are split by commas, with whitespace trimmed around tokens.
- In v0.1 there are no quoted commas; parameter values must not contain commas.

Supported field types:

- `int`: `min`, `max`
- `float`: `min`, `max`, `decimals`
- `bool`: `true_pct`
- `string`: `len`, `charset=alpha|alnum|hex`
- `choice`: `values=a|b|c` and optional `weights=10|20|70`
- `uuid`
- `ipv4`
- `first_name`
- `last_name`
- `email`: optional `domain=example.com` (optional `style=...` accepted but ignored in v0.1)

All types also accept `blank_pct=0..100` to emit an empty field that percentage of the time.
For `choice`, `weights` are relative selection weights aligned to `values` order.

CLI flags:

- `--delimiter <char>` sets CSV delimiter (default `,`).
- `--no-header` skips writing the header row.

Example:

```text
id,int,min=1,max=1000
score,float,min=0,max=100,decimals=2
active,bool,true_pct=80
token,string,len=16,charset=hex
status,choice,values=active|pending|blocked,weights=80|15|5,blank_pct=5
```

Popular types example:

```text
uid,uuid
ip,ipv4
first_name,first_name
last_name,last_name
email,email,domain=example.com
```

## License

This project is released under The Unlicense. See `LICENSE`.
