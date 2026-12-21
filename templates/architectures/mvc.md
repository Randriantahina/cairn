# Project Architecture

Mode: mvc

The framework's own MVC conventions. Add no layer the framework does not ask for.

## Rules

- Controllers: thin. Validate, authorize, delegate, respond.
- Models: relationships, casts, query scopes and rules that concern their own data.
- A use case that is complex, or has a second caller (command, job, webhook), moves to one class with one public method (Action / Service).
- No repository that only wraps the ORM. No interface with a single implementation.
- Views render what they are given: no queries, no business rules.

## Testing

- Feature tests through the real framework and a real test database; unit tests for pure logic.
