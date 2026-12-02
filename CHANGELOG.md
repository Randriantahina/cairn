# Changelog

Format: [Keep a Changelog](https://keepachangelog.com/), versions follow SemVer.

## [0.2.0] - Unreleased

Cairn is rebuilt as a standalone Rust CLI. The Claude Code plugin is removed.

### Added
- `cairn init [--arch default|ddd|hexagonal|mvvm] [--private-history]`.
- `cairn update`: refreshes `AGENTS.md` and skills, never project data.
- Embedded templates: `AGENTS.md` (startup protocol, engineering rules, TDD, memory), `MEMORY.md`, four architecture models, seven skills (commit, grill-me, solid-patterns, archive-session, security-audit, pr-review, sql-perf).
- `CLAUDE.md -> AGENTS.md` symlink with a pointer-file fallback.
- Cross-platform release workflow and `install.sh`.

### Removed
- The `/cairn:init` and `/cairn:sync` plugin skills and their templates.

## [0.1.0]

### Added
- `/cairn:init` and `/cairn:sync` Claude Code plugin skills, rule templates, permission fragments, hooks and CI starters.
