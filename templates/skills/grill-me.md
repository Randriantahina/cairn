# Skill: Grill Me

Trigger: a complex, vague or underspecified request, a new feature, or any change touching more than one layer. The user can also call it manually ("grill me").

Goal: remove ambiguity BEFORE writing code. Cheap questions now beat expensive rewrites later.

## Hard Rules

- Write NO code and edit NO file while grilling.
- Ask **3 to 5 short questions** per round, numbered, most important first. One question per line, no essays.
- Focus on the three areas that cause rewrites: **architecture** (where the code lives), **framework conventions** (which native primitive to use), **edge cases** (what breaks).
- For each question, propose a recommended default the user can accept with "ok".
- Do not ask what the codebase, `.cairn/PROJECT.md` or `.cairn/MEMORY.md` already answers: read them first.
- Stop grilling as soon as the remaining unknowns would not change the design.

## Question Checklist

Pick only the relevant ones:

1. **Goal**: What problem does this solve, and for whom? What does "done" look like?
2. **Scope**: What is explicitly out of scope for this iteration?
3. **Inputs / Outputs**: Data shapes, sources, formats, volumes.
4. **Behavior**: Happy path, then edge cases: empty, invalid, duplicate, concurrent, very large.
5. **Errors**: What fails, how it is reported, what is retried.
6. **Placement**: Which layer / module / bounded context owns this? Any existing code to reuse or replace?
7. **Contracts**: Public API, DB schema, events or CLI flags that change. Backward compatibility?
8. **Non-functional**: Performance, security, permissions, i18n, accessibility.
9. **Tests**: Which acceptance scenarios prove it works? (They become the RED tests.)

## Output

When grilling ends, write a short spec and ask for confirmation:

```text
## Spec: <feature>
Goal: ...
In scope: ...
Out of scope: ...
Acceptance tests:
1. Given ... when ... then ...
2. ...
Design: <layers/files touched, patterns used>
Open risks: ...
```

After confirmation, start the TDD workflow with the first acceptance test, and record the decisions in `.cairn/MEMORY.md`.
