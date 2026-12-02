# Skill: SQL Performance

Trigger: writing or reviewing code that queries a database (raw SQL, ORM, query builder), a migration, or a slow endpoint / page.

## Hard Rules

- NEVER `SELECT *` on a query that can return an unbounded number of rows. Select explicit columns, and paginate (`LIMIT`/`OFFSET`, keyset/cursor pagination, `paginate()`, `cursorPaginate()`).
- NEVER run a query inside a loop over the results of another query (N+1).
- Every column used in a frequent `WHERE`, `JOIN` or `ORDER BY` must be covered by an index, or the absence must be justified.
- Measure before and after: show the query count and the `EXPLAIN` plan, not guesses.

## 1. Detect N+1

Smells:
- Accessing a relation inside a loop: `foreach ($posts as $post) { $post->author->name }`, `for post in posts: post.author`, `posts.map(p => p.author)`.
- A query count growing with the number of rows rendered.

Fixes:
- Eager load: `with('author')` (Laravel), `select_related` / `prefetch_related` (Django), `include` (Prisma), `relations` / `leftJoinAndSelect` (TypeORM), `JOIN` or `WHERE id IN (...)` in raw SQL / sqlx.
- Aggregate in SQL: `withCount`, `GROUP BY`, sub-selects, instead of counting in application code.
- Guard against regressions: enable lazy-loading prevention in dev/test (`Model::preventLazyLoading()`), or assert the query count in tests.

## 2. Verify Indexes

For each query in scope:
1. List the columns in `WHERE`, `JOIN ... ON`, `ORDER BY` and `GROUP BY`.
2. Check the schema / migrations for a matching index.
3. Composite indexes: order columns by equality filters first, then range, then sort (`(tenant_id, status, created_at)`).
4. Foreign keys always have an index.
5. Run `EXPLAIN` (or `EXPLAIN ANALYZE` on a non-production copy). Red flags: full table scan (`Seq Scan`, `type: ALL`), `Using filesort`, `Using temporary`, large `rows` estimates.
6. Add missing indexes through a migration, never by hand on the server.

Index costs writes: do not index low-selectivity columns alone (booleans) or columns never filtered on.

## 3. Other Checks

- Functions on indexed columns disable the index (`WHERE LOWER(email) = ...`, `WHERE DATE(created_at) = ...`): use a functional index or rewrite as a range.
- Leading-wildcard `LIKE '%term'` cannot use a B-tree index: use full-text search.
- Batch writes: bulk insert / upsert instead of one query per row; chunk large updates (`chunkById`).
- Large exports and jobs stream with cursors (`lazy()`, `cursor()`, server-side cursors) instead of loading everything in memory.
- Wrap multi-statement writes in a transaction; keep transactions short.
- Cache only after the query itself is optimal.

## Output

```text
file:line - problem (N+1 | missing index | SELECT * unbounded | ...)
  Evidence: query count / EXPLAIN excerpt
  Fix: concrete change (eager load, migration with index, explicit columns + pagination)
```

Apply fixes under the TDD workflow: a test that asserts the query count or result first, then the fix.
