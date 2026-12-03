# Skill: Archive Session

Trigger: `.cairn/MEMORY.md` reaches or would exceed **80 lines**, or the user asks to archive.

Routine archiving happens per task (see AGENTS.md, Memory): each completed task already has its entry in `.cairn/history/`. This skill is the safety net when `MEMORY.md` grows anyway.

Goal: move what is finished or stale into cold storage, then purge `MEMORY.md` **below 50 lines** so it has room to grow before the 80-line hard limit.

## Procedure

1. Count the lines of `.cairn/MEMORY.md` (`wc -l .cairn/MEMORY.md`).
2. Identify what is **finished or stale**: completed tasks, resolved decisions, past debugging notes, outdated state.
3. Write what was done, decisions and why, and the notes being removed to `.cairn/history/YYYY-MM-DD.md` (today's date, ISO format). Create the file if missing. If it exists, append a new section; never rewrite older content.
4. Purge `.cairn/MEMORY.md`, keeping only what the next session needs:
   - Current focus
   - Current state (what works, what is broken)
   - Open decisions
   - Next steps (ordered)
   - Pitfalls still relevant
5. Update the `Last updated:` line in `MEMORY.md`.
6. Verify `MEMORY.md` is **under 50 lines** (`wc -l`). If not, archive more.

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
