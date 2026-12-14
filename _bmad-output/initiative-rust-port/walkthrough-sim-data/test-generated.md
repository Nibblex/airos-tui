# Test: the generated files are the bridge's (block 11)

Commit f6cbabf plus the block 10 comments. `rust-anything bridge` run again, with the story's command, on a `git archive` copy of HEAD without `rust/units/sim-data/`; each generated file compared with the committed one (`cmp`).

```text
identical  src/lib.rs
identical  src/js.rs
identical  src/pyconv.rs
identical  src/pynum.rs
identical  python/airos_tui_sim_data/__init__.py
identical  build.rs
identical  README.md
identical  .gitignore
DIFFERS    rust-anything.json
DIFFERS    Cargo.toml
```

The two differences are the story's own: `record --messages` adds `"messages": true` to `rust-anything.json`, and `Cargo.toml` gains `core-i18n` (`default-features = false`), `libm` and the dev-dependency `sha2`, with a comment each. Every other file is the bridge's, byte for byte.
