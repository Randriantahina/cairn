# Skill: PR Review

Trigger: before opening or merging a pull request, when the user asks for a review, or after finishing a feature.

## Hard Rules

- Review the actual diff, not your memory of the change.
- Be strict. Do not approve with an open `[BLOQUANT]`.
- Every finding names a file and line and gives a concrete fix. No vague remarks ("could be cleaner").
- Do not rewrite the code during the review. Report, then fix only after user approval.

## Procedure

1. Get the diff: `git diff <base>...HEAD` (base: `main` unless the project states otherwise), or `git diff --staged` for uncommitted work. List changed files with `git diff --stat`.
2. Read `.cairn/PROJECT.md` for the architecture and layer rules.
3. Run the project's tests and linter. A failure is a `[BLOQUANT]`.
4. Review each file against the checklist below.

## Checklist

### Architecture
- Code sits in the right layer / module / bounded context.
- No forbidden import across layers (see `.cairn/PROJECT.md`).
- Framework primitives used instead of custom reinventions.

### SOLID & Design
- Each new unit has a single responsibility.
- No new `if/else` or `switch` chain on a type or status that should be a Strategy / State / enum match.
- I/O goes through abstractions (interfaces, traits), injected.
- No duplicated logic that already exists elsewhere in the codebase.

### Tests
- Every behavior change has a test. Every bug fix has a regression test.
- Tests cover edge cases and error paths, not only the happy path.
- Tests assert behavior, not implementation details. No sleeps, no order dependence.

### Dead Code & Hygiene
- No unused functions, imports, variables, files, feature flags or commented-out code.
- No debug output (`dbg!`, `console.log`, `dd()`, `var_dump`, `print`) or leftover TODOs without an issue.
- Names are precise; public API is minimal.

### Safety
- Errors handled explicitly; no swallowed exceptions or `unwrap()` on fallible input.
- No secrets; inputs validated; authorization checked (see `security-audit.md` if relevant).
- No N+1 queries or unbounded queries (see `sql-perf.md` if relevant).

## Output

```text
## Verdict: APPROVE | REQUEST CHANGES

[BLOQUANT] file:line - problem. Fix: ...
[SUGGESTION] file:line - problem. Fix: ...
[NITPICK] file:line - problem. Fix: ...

Tests: <command> -> <result>
Lint:  <command> -> <result>
```

- `[BLOQUANT]`: must be fixed before merge (bug, failing test, missing test, layer violation, security issue).
- `[SUGGESTION]`: should be fixed; improves design or maintainability.
- `[NITPICK]`: optional; style or naming.
