# Stack guide: Vue

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.

## Components

- `<script setup>` with TypeScript when the project uses it.
- Multi-word PascalCase component names, one per file.
- Typed props; props are never mutated, changes go up through events or `v-model`.
- Stable unique `:key` on `v-for`; never `v-if` and `v-for` on the same element.
- Keep templates simple: move logic to `computed`.

## State and logic

- Derive with `computed`; use `watch` only for side effects.
- Reusable stateful logic goes in `useX` composables that return a plain object of refs and clean up their side effects.
- One owner per state. Keep server data out of global stores unless the project decided otherwise.
- With Inertia: data comes from props, forms use `useForm`, server validation is authoritative.

## Security

- XSS injection: no `v-html` on untrusted content without a vetted sanitizer; reject `javascript:` URLs; never compile a template from user input.
- Never put secrets or authorization decisions in the client; the server re-checks everything.

## UX, testing and quality

- Handle loading, empty, error and double submit; never `v-html` with untrusted content.
- Semantic elements, keyboard access, visible focus.
- Test behavior with Vue Testing Library or Test Utils, mocking only the network boundary.
- Before done: tests, type check (`vue-tsc` when present), lint, build.
