# Stack guide: Rust

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.

- Idiomatic modules with a minimal public surface; no imitation of OOP layers.
- Traits where a second implementation or a test fake needs them.
- Model states with enums and exhaustive `match`; newtypes for domain values.
- `Result` and `?`; no `unwrap` / `expect` on recoverable errors in production code.
- No injection: bound SQL parameters, `Command` with separate arguments, paths confined to a base directory.
- Borrow before cloning; `unsafe` only with a documented safety argument.
- Before done: `cargo fmt --check`, `cargo clippy --all-targets -- -D warnings`, `cargo test`.
