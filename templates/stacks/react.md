# Stack guide: React

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.

## Components and state

- Components and hooks are pure; never mutate props or state.
- Call hooks only at the top level.
- Derive during render; do not copy props or computed values into state.
- Effects only synchronize with external systems. Logic caused by a user action goes in the event handler.
- Reset state by changing `key`, not with an effect. Never chain effects that set state.
- One owner per state; shareable view state (filters, page, tab) lives in the URL.
- Fetch with the framework or the project's query library; a fetch in an effect needs cancellation.
- Do not add `useMemo` / `useCallback` without a measured need or a compiler-free reason.

## Next.js (when used)

- Server Components by default; `"use client"` only on interactive leaves.
- Pass only the needed fields to client components. Secrets stay server-side (`server-only`); only `NEXT_PUBLIC_` variables reach the browser.
- Validate and authorize inside every server action and route handler.

## Security

- XSS injection: no `dangerouslySetInnerHTML` on untrusted content without a vetted sanitizer; reject `javascript:` URLs.
- Never put secrets or authorization decisions in the client; the server re-checks everything.

## TypeScript, UX, accessibility

- Strict types, discriminated unions, no `any`.
- Handle loading, empty, error and double submit.
- Semantic elements (`button`, `label`, headings), keyboard access, visible focus.

## Testing and quality

- Test behavior with Testing Library, querying by role and label; mock only the network or router boundary.
- Before done: tests, type check, lint (with `eslint-plugin-react-hooks`), build.
