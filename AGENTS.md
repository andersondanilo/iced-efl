# Agent Instructions

## Commits and pull requests

Commit messages and PR titles must follow Conventional Commits, e.g. `feat(widget): add button widget`. See [ADR 0001](docs/adr/0001-use-conventional-commits-and-pr-titles.md).

## Architecture decisions

Record architecture decisions as ADRs in `docs/adr/`, in Nygard format, numbered sequentially (`NNNN-title-with-dashes.md`). Add each new ADR to the index in `docs/adr/README.md`.

## Building

enkindle needs the EFL. This machine uses a source build in `~/.local/efl-1.30`, which reports version 1.29.99, so builds need:

```
export ENKINDLE_PREFIX=$HOME/.local/efl-1.30 ENKINDLE_EFL_DEV=1
```

`vendor/enkindle-build` is a patched copy (via `[patch.crates-io]`) that accepts 1.29.99 when `ENKINDLE_EFL_DEV=1` is set. Drop the patch once a real EFL ≥ 1.30 is installed.

Examples need a display: `cargo run --example counter`.
