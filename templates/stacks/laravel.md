# Stack guide: Laravel

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.
Partly adapted from [ludoguenet/laravel-standards](https://github.com/ludoguenet/laravel-standards) (MIT).
If Laravel Boost is installed, use it for version-specific documentation and follow the installed versions.

## Architecture

- Conventions first. Add a layer only when PROJECT.md declares it or a real need appears.
- Thin controllers: Form Request, Policy, delegate, respond. No `DB::transaction()` or `Http::` calls in them.
- Unless PROJECT.md says `layered`, `ddd` or `hexagonal`: no repository over Eloquent; reusable queries are model scopes or query objects.
- A complex or reused use case is an Action: one class, one public `handle()`, verb name. It never receives `Request`, returns a response or calls `abort()`.
- A Service wraps one capability or integration. No `InvoiceService` that does everything.
- An interface needs two real implementations or a network-bound fake. Vendor SDKs live in one adapter each.
- Events only for several independent reactions. A step that must happen is a direct call.
- Admin panels (Filament) and Livewire keep their native patterns and call shared logic.

## Code

- Validate all state-changing input in a Form Request; read only `validated()` / `safe()`.
- Rules in array syntax, with a max size on strings and scoped `Rule::exists` / `Rule::enum`.
- Authorize with Policies and Gates, also in jobs and commands. No inline `user_id` comparisons.
- Never `$request->all()` into `create` / `update`. Ownership, status and prices are set server-side.
- `Model::shouldBeStrict()` outside production. Eager load to avoid N+1.
- Closed value sets are backed enums with casts. Type every parameter and return.
- `env()` only in `config/`. Domain exceptions are mapped once, in the exception handler.

## Data integrity

- The database enforces truth: foreign keys with an explicit delete rule, unique indexes, `NOT NULL` by default.
- Several writes: `DB::transaction()`, with no HTTP, mail or file call inside.
- Never check-then-save on contended data: guarded `update` with the expected state in `where`, or `lockForUpdate()`.
- Critical writes and webhooks are idempotent (unique key or provider event id).
- Jobs are idempotent, declare tries and backoff, and are dispatched after commit.
- Migrations stay compatible with the running code: add, migrate, then remove, across deploys.
- Money is integer cents.

- Contended rows: lock them in primary-key order to avoid deadlocks. SQLite ignores `lockForUpdate`: verify locking on the production engine, or say it was not.

## API

- Every model response goes through an API Resource listing its fields; `whenLoaded()` for relations.
- Right status codes (201, 204, 403, 404, 409, 422, 429). Never 200 with an error.
- Paginate every list with a maximum page size; allow-list filters and sort keys.
- Removing or retyping a field needs a new API version.

## Performance

- No unbounded `get()`: paginate, and use `chunkById()` / `lazyById()` for loops that modify what they filter.
- Count and aggregate in the database (`exists`, `count`, `sum`); index what you filter and sort on, checked with `explain`.
- Cache only measured, read-heavy values: key with every dimension (tenant, user, locale), explicit TTL, invalidation on every write. Never cache balances, stock or authorization.

## Production

- Constant log messages with data in the context array; never `$request->all()`, headers, tokens or model dumps.
- CI blocks on tests, Pint, static analysis, `composer audit` and the asset build; no `|| true` on a gate.
- `APP_DEBUG=false`. Keep a health route checking local dependencies only; monitor failed jobs.
- Database and file backups are automated, off-site and restore-tested; check them before a destructive migration.

## Security

- SQL injection: Eloquent and bindings only; never interpolate input into `*Raw` or `DB::raw`; allow-list sort columns and directions.
- Command injection: `Process` with an argument array, never `exec` / `shell_exec` on a built string. No `eval` or `unserialize` on input, no `Blade::render` of user text.
- Path traversal: generate file names; never build a path from user input.
- Sensitive columns use the `encrypted` cast and `#[Hidden]` / `$hidden`.
- LLM output is untrusted: escape it, authorize every tool as the acting user, require approval for irreversible ones.
- Keep CSRF protection on session routes.
- Escape output; `{!! !!}` only for trusted HTML. Bind every raw query.
- Uploads: validate type and size, random name, private disk, download through an authorized controller.
- Rate limit authentication, password reset, mail sending and paid calls.
- User-supplied URLs: allow-list the host and block private ranges. Verify webhook signatures.
- A security check that cannot complete denies.

## Testing and quality

- Enforce layer rules with architecture tests (`arch()` with Pest) when the project can.
- Feature tests by default (Pest or PHPUnit, whichever the project uses) with factories and states.
- Protected endpoints: guest, another user or tenant, invalid input, valid case.
- Multi-write operations: one test forcing a failure and asserting nothing changed.
- Fake external services (`Http::preventStrayRequests()`, `Queue::fake()`); never fake the database.
- Before done: tests, `vendor/bin/pint`, and Larastan / PHPStan when installed.
