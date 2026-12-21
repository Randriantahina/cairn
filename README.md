# Cairn

> Stack the stones once, so every session finds the path.

**Cairn** is a small, offline Rust CLI that gives AI coding agents (Claude Code, Codex, Cursor, Aider, OpenCode, ...) the same strict engineering rules and a light persistent memory in any repository, whatever the language or framework.

One command writes an `AGENTS.md` the agent reads at every session, a `.cairn/` folder for project memory, best-practice guides for the stacks it detects, and a set of skills the agent follows before committing, reviewing or refactoring.

> **Beta (`0.x`)**: usable today, but templates and flags may still change between minor versions. Feedback welcome in [issues](https://github.com/Randriantahina/cairn/issues).

## Why

- **Every session starts from zero.** Cairn makes the agent read the architecture and the current state first, then summarize them in 3 lines before touching code.
- **Agents drift from good practice.** Cairn enforces clean code and mandatory TDD everywhere, and installs the best practices of your stack only.
- **Agents invent structure.** In auto-detect mode, the agent follows the existing layout; if the repo is empty or ambiguous, it must stop and ask which architecture to use.
- **Memory bloats context.** `MEMORY.md` is capped at 80 lines; each completed task gets an entry in `.cairn/history/`, which is never read at startup.

## Install

**Prebuilt binary** (Linux x86_64 / arm64, macOS x86_64 / arm64):

```sh
curl -fsSL https://raw.githubusercontent.com/Randriantahina/cairn/main/install.sh | sh
```

The script checks the SHA-256 of the archive and installs to `~/.local/bin`.

| Variable | Default | Effect |
|---|---|---|
| `CAIRN_VERSION` | `latest` | Release tag to install, e.g. `v0.1.0` |
| `CAIRN_INSTALL_DIR` | `~/.local/bin` | Destination directory |

**From source** (recent stable Rust):

```sh
cargo install --git https://github.com/Randriantahina/cairn
```

## Quick start

```sh
cd my-project
cairn init                 # asks your stacks, architecture and permissions
```

Then start your agent as usual. It reads `AGENTS.md` (or `CLAUDE.md`, which points to it), loads `.cairn/PROJECT.md` and `.cairn/MEMORY.md`, and proposes the next step.

## Commands

### `cairn init [--arch <ARCH>] [--stack <STACK>,...] [--permissions] [--private-history] [--no-hooks]`

| Option | Values | Effect |
|---|---|---|
| `--arch` | `default`, `mvc`, `layered`, `clean`, `mvvm`, `ddd`, `hexagonal` | Architecture written to `.cairn/PROJECT.md`. When omitted: asked on a terminal, with the one read from the code preselected |
| `--stack` | `laravel`, `flutter`, `react`, `vue`, `tailwind`, `shadcn`, `rust` | Guides to install, without the question |
| `--permissions` | flag | Adds the stacks' test and lint commands to `permissions.allow` in `.claude/settings.json` |
| `--private-history` | flag | Adds `.cairn/history/` to `.gitignore` |
| `--no-hooks` | flag | Skips the Claude Code `Stop` hook in `.claude/settings.json` |

It:
1. creates `.cairn/`, `.cairn/skills/` and `.cairn/history/` (with a `.gitkeep`);
2. writes cairn's rules into `AGENTS.md` between `<!-- cairn:start -->` and `<!-- cairn:end -->`, and wires up `CLAUDE.md`;
3. writes `.cairn/PROJECT.md` and `.cairn/MEMORY.md` **only if they do not exist**;
4. writes every skill into `.cairn/skills/`, with a pointer in `.claude/skills/cairn-*/` so Claude Code triggers it, and the guide of each stack you tick into `.cairn/stacks/`;
5. adds the cairn `Stop` hook to `.claude/settings.json`, keeping your other settings and hooks (see [Autonomous memory](#autonomous-memory)).

Running it again is safe.

Existing agent files are never lost:

| Already in the repo | `AGENTS.md` | `CLAUDE.md` |
|---|---|---|
| nothing | created | symlink to `AGENTS.md` (an `@AGENTS.md` file if symlinks are unsupported) |
| `CLAUDE.md` only | created | kept, `@AGENTS.md` appended so Claude Code loads the rules |
| `AGENTS.md` only | cairn block added on top, your content kept below | symlink to `AGENTS.md` |
| both | cairn block added on top, your content kept below | kept, `@AGENTS.md` appended |

### `cairn update`

Rewrites the cairn block of `AGENTS.md` (your text outside the markers is kept) `.cairn/skills/`, `.cairn/stacks/` and the `cairn-*` Claude skills (only the guides you chose) with the versions embedded in your `cairn` binary. An `AGENTS.md` written by cairn 0.1.0 or 0.1.1, which had no markers, is migrated. It **never** touches `.cairn/PROJECT.md`, `.cairn/MEMORY.md` or `.cairn/history/`. Upgrade the binary, then run `cairn update` in each project.

## What lands in your repository

```text
AGENTS.md               shared   cairn block (rewritten by `cairn update`) + your own text
CLAUDE.md -> AGENTS.md  shared   for Claude Code (or your file + `@AGENTS.md`)
.cairn/
├── PROJECT.md          yours    architecture, stack, layer and import rules
├── MEMORY.md           yours    live memory, 80 lines max
├── history/            yours    one entry per completed task, never read at startup
├── stacks/             managed  best practices of the detected stacks
└── skills/             managed  procedures, overwritten by `cairn update`
.claude/skills/cairn-*  managed  pointers to .cairn/skills/
```

Commit `.cairn/` with your code so every teammate and every agent shares the same rules and memory. Use `--private-history` to keep archives local.

## The rules (`AGENTS.md`)

1. **Session startup & architecture check**: read `PROJECT.md` and `MEMORY.md`, never `history/`; follow the existing architecture or stop and ask; summarize in 3 lines.
2. **Engineering rules**: clean code, the architecture of `PROJECT.md` and no layer beyond it, framework primitives first, no speculative abstraction, basic safety. Nothing framework-specific: that lives in the stack guides.
3. **Mandatory TDD**: failing test first, minimal code, refactor, then tests and linter must pass.
4. **Memory & skills**: `MEMORY.md` holds the current state only; each completed task gets a history entry; skills are triggered by context.

## Autonomous memory

An agent never sees the end of a session, so cairn never waits for it:

- **After each response that changed code**, `MEMORY.md` reflects the current state.
- **When a task is completed**, the agent appends an entry to `.cairn/history/YYYY-MM-DD.md` (what was done, decisions, files, commit) and removes the task from `MEMORY.md`.

These rules work with every agent that reads `AGENTS.md`. In Claude Code, cairn also enforces them: `cairn init` registers `cairn hook stop` as a `Stop` hook. After each response, it checks whether code changed (uncommitted files, or the last commit) after `MEMORY.md` was last written; if so, it sends the agent back to update the memory, once. It does the same when a code commit less than an hour old has no `.cairn/history/` entry, committed with it or written after it. It does nothing where cairn is not installed, outside a cairn project, or outside a git repository.

Projects initialized with 0.1.2 or earlier: run `cairn update`, then `cairn init` once to add the hook (it keeps `PROJECT.md` and `MEMORY.md`).

## Stacks

On a terminal, `cairn init` asks you to tick your stacks (space, then Enter); those it finds in your manifests are already ticked, and unticking an installed one removes its guide. Without a terminal, it installs the detected ones.

It then offers to let Claude Code run your tests and linters without asking (default: no). `.claude/settings.json` is usually committed, so this applies to your teammates too, and a test command runs whatever code the tests contain.

| Guide | Preselected from |
|---|---|
| `laravel` | `laravel/framework` in `composer.json` |
| `flutter` | `pubspec.yaml` |
| `react` | `react` or `next` in `package.json` (not React Native) |
| `vue` | `vue` or `nuxt` in `package.json` |
| `tailwind` | `tailwindcss` in `package.json` |
| `shadcn` | a shadcn `components.json` |
| `rust` | `Cargo.toml` |

`AGENTS.md` imports each installed guide (`@.cairn/stacks/...`), so Claude Code loads them at startup; other agents are told to read them.

When rules disagree: `PROJECT.md`, then the stack guides, then the core. The Laravel guide is partly adapted from [ludoguenet/laravel-standards](https://github.com/ludoguenet/laravel-standards) (MIT).

## Architectures

| `--arch` | Model |
|---|---|
| `default` | Follow the existing layout; ask if empty or ambiguous |
| `mvc` | The framework's conventions, no extra layer |
| `layered` | Controller → Service → Repository → Model |
| `clean` | Feature-first `domain` / `data` / `presentation` |
| `mvvm` | Pure `Views/`, UI-free `ViewModels/`, `Models/` and `Services/` |
| `ddd` | Bounded contexts: `Domain/` (pure), `Application/`, `Infrastructure/`, `Presentation/` |
| `hexagonal` | Core domain, inbound / outbound ports and adapters |

Each model states which layer may import which.

## Skills

| Skill | Triggered when |
|---|---|
| `commit` | Before any commit or push: user approval, Conventional Commits in English, 50-char subject |
| `grill-me` | Vague or large request: 3 to 5 short questions before any code |
| `solid-patterns` | Review, refactor or design smell: SRP / OCP / DIP audit and a test-guarded refactoring plan |
| `archive-session` | Memory near 80 lines, or on request: finished details to `history/`, memory purged below 50 lines |
| `security-audit` | Auth, input, secrets, payments: secrets, SQLi / XSS / CSRF, access control and IDOR |
| `pr-review` | Before a merge: diff review graded `[BLOQUANT]`, `[SUGGESTION]`, `[NITPICK]` |
| `sql-perf` | Queries and migrations: N+1, indexes on `WHERE` / `JOIN` / `ORDER BY`, no unbounded `SELECT *` |

You can also call any skill by name ("grill me", "run pr-review").

## Development

```sh
cargo test
cargo clippy --all-targets -- -D warnings
cargo fmt --check
```

Templates live in `templates/` and are embedded at compile time with `rust-embed`. Pushing a `v*` tag runs `.github/workflows/release.yml`, which tests, builds the four targets and publishes a GitHub Release (`v0.x` tags are marked as pre-releases).

## Why the name

A cairn is a small stack of stones hikers leave along a trail so the next person can find the way. Each session leaves rules, a state and a next step behind, so the next one picks up the path instead of starting from zero.

## License

MIT, see [`LICENSE`](./LICENSE). Changes: [`CHANGELOG.md`](./CHANGELOG.md).
