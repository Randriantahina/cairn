# Skill: Archive Session

Trigger: `.cairn/MEMORY.md` reaches or would exceed **80 lines**, at the end of a work session, or when the user asks to archive.

Goal: keep `MEMORY.md` small and current; move finished details to cold storage without losing them.

## Procedure

1. Count the lines of `.cairn/MEMORY.md` (`wc -l .cairn/MEMORY.md`).
2. Identify what is **finished or stale**: completed tasks, resolved decisions, past debugging notes, outdated state.
3. Append those details to `.cairn/history/YYYY-MM-DD.md` (today's date, ISO format). Create the file if missing. If it exists, append a new section; never rewrite older content.
4. Rewrite `.cairn/MEMORY.md` with only what the next session needs:
   - Current focus
   - Current state (what works, what is broken)
   - Open decisions
   - Next steps (ordered)
   - Pitfalls still relevant
5. Update the `Last updated:` line in `MEMORY.md`.
6. Verify `MEMORY.md` is at most 80 lines.

## History File Format

```markdown
# Session archive: YYYY-MM-DD

## <Topic or feature>
- Done: ...
- Decision: ... (why: ...)
- Notes: ...
```

## Hard Rules

- Never delete information: archive it first.
- Never read `.cairn/history/` at session startup. It is only for explicit lookups requested by the user.
- Durable architecture decisions belong in `.cairn/PROJECT.md`, not in history.
