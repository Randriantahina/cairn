# Stack guide: shadcn/ui (and shadcn-vue)

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.

- Components are copied into the project: read `components.json` for paths and style.
- Use an existing component before building one; add missing ones with the project's shadcn CLI, do not retype them.
- Edit the component source and keep its composable interface; add variants rather than overriding classes from outside.
- Style with semantic tokens (`bg-primary`, `text-muted-foreground`, `border`), never raw palette colors.
- New token: define it in `:root` and `.dark`, then expose it with `@theme inline`.
- Keep the accessibility of the primitives: labels, dialog titles, keyboard behavior.
