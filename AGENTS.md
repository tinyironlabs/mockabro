# mockabro (mock-a-bro)

A minimal, schema-driven CSV generator designed for **very large** outputs.
Primary goals: streaming generation, deterministic seeds, and minimal dependencies.

## Maintaining this document (AGENTS.md)
- AGENTS.md is the source of truth for v0.1 behavior, formats, and constraints.
- Codex MUST update the "Milestones / TODO" checklist whenever it completes a milestone:
  - Mark completed items as `[x]`
  - If partially completed, add a short sub-bullet explaining what remains.
- Codex MAY update AGENTS.md only to clarify ambiguities or keep it in sync with implemented code.
- Codex MUST NOT remove constraints (e.g. "no crates except X") or change schema/output formats unless explicitly instructed.

This repo intentionally mirrors the “domain module” style:
each module owns its `core.rs`, `types.rs`, `errors.rs`, etc.

---

## Constraints (must follow)
- Prefer std-only.
- Allowed dependencies in v0.1:
  - `rand` (seeded RNG)
  - `csv` (correct CSV writing/escaping + delimiter support)
- Do NOT add clap/anyhow/serde/toml/regex/notify/tokio in v0.1.
- Use explicit module-local error enums (`src/<mod>/errors.rs`).
- Do not panic on user input; return structured errors and print friendly CLI messages.
- Must support streaming: do NOT build the whole dataset in memory.

---

## CLI is the product
- `mockabro` generates CSV to stdout or a file.
- Must be deterministic when `--seed` is set.
- Must be fast for large `--rows` (millions).

---

## Commands (v0.1 target)

### Generate
`mockabro generate --schema <path> --rows <N> [--out <path>] [--seed <u64>] [--delimiter <char>] [--no-header]`

Behavior:
- Default rows: 10
- Default seed: 1
- Default delimiter: `,`
- Default output: stdout
- With `--no-header`, do not write the header row.
- Errors must be user-friendly and include enough context (bad flag, missing value, invalid number, schema parse error).

### Schema helpers (optional in v0.1)
- `mockabro schema validate --schema <path>`: parse schema + report errors (no output data)
- `mockabro schema example`: prints an example schema to stdout

---

## Schema format (v0.1)
File extension suggestion: `.mab`

Text file, line-based:
- Ignore blank lines and lines starting with `#`
- Each remaining line:
  `name,type[,key=value[,key=value...]]`
- Split by commas (no quoted commas in v0.1)
- Keys/values are ASCII-ish; values must not contain commas.

Common params (all generators should eventually support these):
- `blank_pct=0..100` -> emit empty field that % of the time

Planned types (incremental milestones):
- `int`     params: `min`, `max`
- `float`   params: `min`, `max`, `decimals`
- `bool`    params: `true_pct`
- `string`  params: `len`, `charset=alpha|alnum|hex`
- `choice`  params: `values=a|b|c` and optional `weights=10|20|70`

Realistic extras (later milestones, still no new crates):
- `uuid` (v4-ish)
- `ipv4`
- `first_name`, `last_name` (small embedded lists)
- `email` (derived from first/last if available)
- `date`, `datetime` (optional; may be a feature flag if it would require extra deps)

---

## Output contracts
- Output must be valid CSV.
- Use `csv::Writer` so quoting/escaping is correct.
- Delimiter must be configurable via `--delimiter` (single ASCII char).
- Deterministic bytes for same inputs:
  same schema + same seed + same rows + same delimiter => identical output.

---

## Repo structure (v0.1)
src/
  main.rs
  prelude.rs (optional)
  cli/
    mod.rs
    parse.rs
    errors.rs
  schema/
    mod.rs
    types.rs
    parse.rs
    errors.rs
  generator/
    mod.rs
    types.rs
    core.rs
    errors.rs
tests/
  (optional) parser + determinism tests

---

## Milestones / TODO (Codex checklist)
- [x] Implement manual CLI parsing (no clap)
- [x] Implement CSV writer plumbing (stdout/file, delimiter, header toggle)
- [x] Implement schema parser (.mab) with line numbers in errors
- [x] Implement core generators: int/float/bool/string/choice (+ blank_pct)
- [x] Determinism tests (seeded output snapshot for small schema)
- [x] Add realistic generators (uuid/ipv4/first_name/last_name/email) without new deps
- [ ] Add README with schema spec + examples + perf notes
