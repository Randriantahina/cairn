# Skill: Commit

Trigger: before ANY `git commit` or `git push`.

## Hard Rules

- NEVER run `git commit` or `git push` without explicit user approval for that specific commit or push. Approval for one commit does not cover the next.
- NEVER commit with failing tests or linter errors.
- NEVER commit secrets, `.env` files, credentials or local editor/agent settings.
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
2. Run the project's tests and linter. Stop if anything fails.
3. Split unrelated changes into separate atomic commits.
4. Propose the message(s) to the user and WAIT for approval.
5. Commit. Push only if the user approved the push too.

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
