# Cairn

> Stack the stones once, so every session finds the path.

`cairn` is a standalone Rust CLI that installs governance rules and a light persistent memory for AI coding agents into any repository. It works for any language or framework, fully offline: every template is compiled into the binary.

What it enforces:
- **Engineering rules**: SOLID, design patterns, framework conventions first, native idioms for Rust / Go / C / Zig.
- **Mandatory TDD**: Red-Green-Refactor, tests and linter run before a task counts as done.
- **Architecture**: auto-detect (follow what exists, ask when the repo is empty or ambiguous), or DDD, Hexagonal, MVVM.
- **Memory**: one `MEMORY.md` capped at 80 lines; when full, the session is archived to `.cairn/history/` and memory purged below 50 lines.
- **Skills**: procedures the agent reads before acting: commit, grill-me, SOLID audit, archive-session, security audit, PR review, SQL performance.

Compatible with every agent that reads `AGENTS.md`, plus Claude Code through a `CLAUDE.md` symlink.

## Install

```sh
curl -fsSL https://raw.githubusercontent.com/Randriantahina/cairn/main/install.sh | sh
```

Installs to `~/.local/bin` (override with `CAIRN_INSTALL_DIR`; pin a release with `CAIRN_VERSION=v0.2.0`). Prebuilt binaries: Linux x86_64 / arm64 (static musl), macOS x86_64 / arm64.

From source:

```sh
cargo install --git https://github.com/Randriantahina/cairn
```

## Usage

```sh
cairn init                                  # auto-detect architecture
cairn init --arch ddd                       # default | ddd | hexagonal | mvvm
cairn init --arch hexagonal --private-history   # also git-ignore .cairn/history/
cairn update                                # refresh rules and skills
```

### `cairn init`
- Creates `.cairn/`, `.cairn/skills/` and `.cairn/history/` (with a `.gitkeep`).
- Writes `AGENTS.md` at the root and links `CLAUDE.md -> AGENTS.md` (falls back to a `@AGENTS.md` pointer file when symlinks are unsupported; an existing `CLAUDE.md` is kept).
- Writes `.cairn/PROJECT.md` from the chosen architecture and `.cairn/MEMORY.md`. **Both are kept if they already exist.**
- Writes every skill into `.cairn/skills/`.
- With `--private-history`, adds `.cairn/history/` to `.gitignore`.

### `cairn update`
Rewrites `AGENTS.md` and `.cairn/skills/` with the versions embedded in the binary. It **never** touches `.cairn/PROJECT.md`, `.cairn/MEMORY.md` or `.cairn/history/`.

## Layout written in your repository

```text
AGENTS.md               # managed: permanent rules (overwritten by update)
CLAUDE.md -> AGENTS.md
.cairn/
├── PROJECT.md          # yours: architecture and conventions
├── MEMORY.md           # yours: live memory, 80 lines max
├── history/            # yours: archived sessions, never read at startup
└── skills/             # managed: commit, grill-me, solid-patterns, archive-session,
                        #          security-audit, pr-review, sql-perf
```

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Templates live in `templates/`. Releases are built by `.github/workflows/release.yml` when a `v*` tag is pushed.

## Why the name
A cairn is a small stack of stones that hikers leave along a trail so the next person can find the way. Each session leaves rules, a state and a next step behind, so the next session picks up the path instead of starting from zero.

## License
MIT, see [`LICENSE`](./LICENSE). Changes: [`CHANGELOG.md`](./CHANGELOG.md).
