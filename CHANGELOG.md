# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/), versions follow SemVer.
While the version is `0.x`, cairn is in beta: templates and flags may change between minor versions.

## [0.2.0] - 2026-12-21

### Added
- Stack guides in `.cairn/stacks/` for Laravel, Flutter, React, Vue, Tailwind, shadcn/ui and Rust, chosen in a tick list at `cairn init` (detected ones preselected) or with `--stack`.
- `AGENTS.md` imports the installed guides so Claude Code always loads them.
- Injection, logging, testing, performance and production rules.
- Optional test and lint permissions for Claude Code (`--permissions`, default no).
- Architectures `mvc`, `layered` and `clean`; `cairn init` reads the architecture from the code or asks.
- cairn skills are exposed to Claude Code in `.claude/skills/cairn-*/`.

### Changed
- The core rules no longer impose Services / Repositories / DTOs nor name any framework. Run `cairn update`, and set the architecture in `.cairn/PROJECT.md` if your project relies on those layers.

## [0.1.5] - 2026-12-20

### Added
- Dart and Flutter guidance: idioms in `solid-patterns`, framework conventions and `pubspec.yaml` in `AGENTS.md`, ignored folders in `commit`.

## [0.1.4] - 2026-12-03

### Added
- The `Stop` hook also checks the history: a code commit less than an hour old with no `.cairn/history/` entry, committed with it or written after it, sends the agent back once to write it.
- `commit` skill: stage `MEMORY.md` and today's history entry with the code when the commit completes a task.

## [0.1.3] - 2026-12-03

### Changed
- History is written per task, not per session: an agent never sees the end of a session, so history was almost never written. Each completed task now appends an entry to `.cairn/history/YYYY-MM-DD.md`, and `MEMORY.md` holds the current state only.

### Added
- `cairn hook stop`: a Claude Code `Stop` hook that sends the agent back once when code changed after `MEMORY.md` was last updated.
- `cairn init` registers it in `.claude/settings.json`, keeping existing settings and hooks; `--no-hooks` skips it.

## [0.1.2] - 2026-12-02

### Fixed
- `init` no longer overwrites an existing `AGENTS.md`: cairn's rules go between `<!-- cairn:start -->` / `<!-- cairn:end -->` markers and the rest of the file is kept. `update` only rewrites that block.
- An existing `CLAUDE.md` now gets an `@AGENTS.md` import, so Claude Code loads the cairn rules instead of silently ignoring them.
- `update` migrates the unmarked `AGENTS.md` written by 0.1.0 and 0.1.1 without duplicating the rules.

## [0.1.1] - 2026-12-02

### Fixed
- `commit` skill: check `.gitignore` covers build output, dependencies and local files before staging, and stage files explicitly. Found while testing on a Rust project with no `.gitignore`, where `target/` was about to be committed.
- `install.sh`: install the newest release by default, pre-releases included (GitHub's `/releases/latest` skips them).

### Added
- CI workflow running fmt, clippy, tests and shellcheck on `main` and pull requests.

## [0.1.0] - 2026-12-02

First beta. Cairn is a standalone Rust CLI.

### Added
- `cairn init [--arch default|ddd|hexagonal|mvvm] [--private-history]`.
- `cairn update`: refreshes `AGENTS.md` and skills, never project data.
- Embedded templates: `AGENTS.md` (startup protocol, engineering rules, TDD, memory), `MEMORY.md`, four architecture models, seven skills (commit, grill-me, solid-patterns, archive-session, security-audit, pr-review, sql-perf).
- `CLAUDE.md -> AGENTS.md` symlink with a pointer-file fallback.
- Cross-platform release workflow (Linux x86_64/arm64, macOS x86_64/arm64) and `install.sh`.

### Removed
- The unreleased Claude Code plugin prototype (`/cairn:init`, `/cairn:sync`) that preceded the CLI.
