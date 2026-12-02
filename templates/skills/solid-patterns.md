# Skill: SOLID, Patterns & Idioms Audit

Trigger: a code review, a refactoring request, the REFACTOR step of TDD, or a design smell (long function, growing `switch`, duplicated logic, hard-to-test code).

## Hard Rules

- Refactor ONLY under green tests. If coverage is missing, write characterization tests first.
- Change behavior and structure in separate steps, never in the same commit.
- Prefer the framework's native primitive over a hand-made pattern (see AGENTS.md, Framework Conventions First).
- Do not add a pattern without a concrete smell that justifies it. No speculative abstraction.

## Audit Checklist

For each file or module in scope, check and report:

| Principle | Smell | Fix |
|---|---|---|
| **S**ingle Responsibility | Unit mixes I/O, business rules and formatting; name contains "And"/"Manager"/"Utils" | Extract Service / Repository / DTO / Formatter |
| **O**pen/Closed | Adding a variant means editing a `switch`/`if` chain | Strategy, polymorphism, enum + match with one impl per variant |
| **L**iskov Substitution | Subtype throws "not supported", or callers type-check the subtype | Split the interface, prefer composition |
| **I**nterface Segregation | Implementers leave methods empty | Split into role interfaces / smaller traits |
| **D**ependency Inversion | `new`/direct construction of DB, HTTP, clock, filesystem inside logic | Inject an interface / trait / function parameter |

## Pattern Map

| Smell | Pattern |
|---|---|
| Behavior chosen by type/flag | Strategy |
| Complex or conditional object creation | Factory / Builder |
| Behavior depends on lifecycle status | State (or algebraic enum + match) |
| Side effects scattered after an action | Observer / Events & Listeners |
| Cross-cutting concern (logging, caching, retry) | Decorator / Middleware |
| Incompatible external API | Adapter |

## Language Idioms

- Rust: traits over trait objects unless dynamic dispatch is needed; `?` for errors with `thiserror`/`anyhow`; newtypes for domain values; `#[must_use]` where results matter; zero `clippy` warnings.
- Go: small interfaces defined by the consumer; errors wrapped with `%w`; no getters/setters by default.
- C / Zig: explicit ownership comments, single cleanup path, allocators passed in.
- TypeScript: discriminated unions, `readonly`, no `any`.
- PHP / Laravel: FormRequests for validation, Policies for authz, Actions/Services for logic, Eloquent kept out of controllers.

## Output

Produce a ranked list: `severity | file:line | smell | proposed fix`. Wait for user approval, then apply fixes one at a time, running tests after each.
