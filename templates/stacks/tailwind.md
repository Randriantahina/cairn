# Stack guide: Tailwind CSS

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.
Check the installed major version before writing classes.

## Classes

- Compose utilities in the markup. Extract a component (or loop) when a pattern repeats, before custom CSS.
- Write complete class names; never build them from fragments (`text-${color}-500`).
- No conflicting utilities on one element: choose conditionally in code.
- Use theme tokens; arbitrary values only for true one-offs.
- Mobile first, then `sm:`, `md:`, `lg:`. Support dark mode if the project has it.

## Version 4

- `@import "tailwindcss";` and design tokens in `@theme`; no `@tailwind` directives, no assumed `tailwind.config.js`.
- Renamed: `shadow-sm` -> `shadow-xs`, `shadow` -> `shadow-sm` (same for `rounded`, `blur`), `outline-none` -> `outline-hidden`.
- Opacity as `bg-black/50`; CSS variables as `bg-(--brand)`; prefer `gap` over `space-x-*`.
