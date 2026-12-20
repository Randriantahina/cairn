# Skill: Commit

Trigger: before ANY `git commit` or `git push`.

## Hard Rules

- NEVER run `git commit` or `git push` without explicit user approval for that specific commit or push. Approval for one commit does not cover the next.
- NEVER commit with failing tests or linter errors.
- NEVER commit secrets, `.env` files, credentials or local editor/agent settings.
- NEVER commit build output, dependencies or caches (`target/`, `node_modules/`, `vendor/`, `dist/`, `build/`, `__pycache__/`, `.venv/`, coverage reports). They belong in `.gitignore`.
- NEVER stage with `git add -A` or `git add .` before checking `git status` for untracked files that should be ignored.
- NEVER use `--no-verify`, `--force` or `--amend` on pushed commits unless the user asks for it explicitly.

## Message Format

Conventional Commits, written in **English**:

```text
<type>(<optional scope>): <subject>

- <why this change, bullet 1>
- <why this change, bullet 2>
```

- `type`: `feat`, `fix`, `refactor`, `test`, `docs`, `chore`, `perf`, `ci`, `build`, `style`.
- Subject: imperative present tense ("add", not "added" / "adds"), lowercase, no trailing period, **50 characters max** for the whole first line.
- Body: optional. A bullet list explaining **why**, not what. Wrap at 72 characters.
- Breaking change: add `!` after the type (`feat!:`) and a `BREAKING CHANGE:` footer.

## Procedure

1. Run `git status` and `git diff --staged` (or `git diff`) to see exactly what will be committed.
2. Check `.gitignore`: it must exist and cover the stack's build output, dependencies and local files (e.g. Rust `target/`; Node `node_modules/`, `dist/`; PHP `vendor/`; Python `__pycache__/`, `.venv/`; Dart / Flutter `.dart_tool/`, `build/`; plus `.env`). If it is missing or incomplete, create or fix it first, as its own `chore: add gitignore` commit, and re-run `git status` until no generated file is listed.
3. Run the project's tests and linter. Stop if anything fails.
4. Split unrelated changes into separate atomic commits. Stage files explicitly by path. When the commit completes a task, stage `.cairn/MEMORY.md` and today's `.cairn/history/` entry with the code.
5. Propose the message(s) and the list of staged files to the user and WAIT for approval.
6. Commit. Push only if the user approved the push too.

## Examples

Good:
```text
fix(auth): reject expired refresh tokens

- Expired tokens were accepted until the next cache flush
```

Bad:
```text
Fixed some bugs and updated stuff.
```
