# AGENTS.md

Permanent rules for every AI coding agent working in this repository.
This block is maintained by cairn: do not edit between the `cairn:start` and `cairn:end` markers, `cairn update` rewrites it.
Your own instructions can go in this file outside the markers; architecture and project decisions belong in `.cairn/PROJECT.md`.

---

## 1. Session Startup & Architecture Protocol

At the start of EVERY session, before any other action:

1. Read `.cairn/PROJECT.md` (architecture, stack, conventions).
2. Read `.cairn/MEMORY.md` (current state, next steps).
3. Do NOT read anything in `.cairn/history/`. It is cold storage. Open it only when the user explicitly asks.

### Architecture Check

If `.cairn/PROJECT.md` declares `Mode: auto-detect`:

- Inspect the existing tree, manifests (`Cargo.toml`, `package.json`, `composer.json`, `go.mod`, `pyproject.toml`, ...) and entry points.
- Follow the conventions already in place, strictly (e.g. MVC on Laravel, idiomatic module layout in Rust). Do not introduce a competing structure.
- If the repository is empty, or the architecture is ambiguous or unknown: **STOP immediately.** Write no code. Ask the user which architecture to adopt (MVC, DDD, Hexagonal, MVVM, Clean, other). Record the answer in `.cairn/PROJECT.md`, replacing `Mode: auto-detect`, then continue.

### Startup Report

Summarize the current state in **3 lines maximum**, then propose the next logical step. Wait for confirmation before starting work.

---

## 2. Mandatory Engineering Rules

### SOLID & Clean Architecture

- Apply SOLID to every new feature. One reason to change per unit.
- Separate responsibilities into explicit layers:
  - **Services / Actions**: business logic.
  - **Repositories**: data access.
  - **DTOs / Value Objects**: typed data transport. No raw arrays or untyped maps across layer boundaries.

### Design Patterns

- Prefer composition over inheritance.
- Replace complex `if/else` or `switch` chains with the fitting pattern: **Strategy**, **Factory**, **State**, **Observer**, **Decorator**.
- Depend on abstractions, never on concrete implementations, for all I/O (database, HTTP APIs, filesystem, clock, queue).

### Framework Conventions First

Before building any custom structure, use the native primitives of the detected framework. Never reinvent what the framework provides.

- Laravel / PHP: FormRequests, Policies, Observers, Events/Listeners, Jobs, Mailables, Services.
- NestJS / Angular: Modules, Guards, Interceptors, Pipes, Providers.
- Other frameworks: identify their equivalents first, then use them.

### Low-Level & Non-OOP Languages (Rust, C, Go, Zig, ...)

Do not force artificial OOP. Use the idiomatic equivalents:

- Traits / interfaces for abstraction.
- Composition through structs.
- Algebraic enums and exhaustive pattern matching instead of flag soup.
- Strict module boundaries and minimal public surface.
- Explicit error handling (`Result` / `Option`, error values). No silent panics or ignored errors.
- Respect ownership and memory rules absolutely. Code must pass the language's standard linter (e.g. `cargo clippy -- -D warnings`, `go vet`).

---

## 3. Mandatory TDD Workflow

This is an absolute rule, not an optional skill. It applies to every feature and every bug fix.

1. **RED**: Write a failing unit or integration test. Run the project's test suite from the terminal. Confirm it fails for the expected reason.
2. **GREEN**: Write the minimal code to make the test pass. Re-run the tests until everything is green.
3. **REFACTOR**: Clean the code according to SOLID and language idioms. Keep the tests green, then run the project's linter and fix every warning.

A task is NOT done until the project's tests AND linter have been run and pass. Report the commands you ran and their result.

For a bug fix, the RED test must reproduce the bug first.

---

## 4. Live Memory Maintenance & Skills Routing

### Memory

- After every completed task, update `.cairn/MEMORY.md`. **Overwrite** obsolete information; do not append a log.
- Hard limit: **80 lines**. If the file would exceed it, move finished details to `.cairn/history/YYYY-MM-DD.md` (today's date) first, then purge `MEMORY.md` below 50 lines. See `.cairn/skills/archive-session.md`.
- `MEMORY.md` holds only what the next session needs: current focus, state, open decisions, next steps, known pitfalls.

### Skills

Skills are procedures in `.cairn/skills/`. Read the matching skill BEFORE acting:

| Trigger | Skill |
|---|---|
| Before any `git commit` or `git push` | `commit.md` |
| A complex, vague or underspecified request | `grill-me.md` |
| Reviewing or refactoring code, or a design smell | `solid-patterns.md` |
| `MEMORY.md` near 80 lines, or end of a work session | `archive-session.md` |
| Auth, user input, uploads, secrets, payments, or before a release | `security-audit.md` |
| Before opening or merging a PR, or when asked for a review | `pr-review.md` |
| Writing or reviewing database queries, migrations, or a slow endpoint | `sql-perf.md` |

The user can also trigger any skill manually by name.
