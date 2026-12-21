# Stack guide: Flutter and Dart

Managed by cairn (`cairn update` rewrites it). `.cairn/PROJECT.md` wins when they disagree.
Based on the official Flutter architecture recommendations and Effective Dart.

## Architecture

- Separate the UI layer (views, view models) from the data layer (repositories, services).
- MVVM: a widget renders and forwards events; its view model holds state and logic.
- Widgets contain no business logic: only show/hide conditions, layout, animation and simple navigation.
- One repository per data type, the source of truth, behind an abstract class. Repositories never call each other: combine them in a view model or use case.
- Services wrap one data source and hold no state.
- A domain / use-case layer only when logic is complex or shared, unless PROJECT.md says `clean`.
- Data flows one way; models are immutable.
- Inject dependencies; no global singletons.
- Keep the state management, routing and code generation the project already uses. For a new app, prefer `go_router`.

## Dart

- Sound null safety: avoid `!`, `dynamic` and unjustified `late`.
- `final` fields, `const` constructors, `sealed` classes with exhaustive `switch`.
- Type public declarations; avoid positional boolean parameters.
- `async` / `await`; catch with `on <Type>`, never catch `Error`, use `rethrow`.
- Relative imports inside the package; never import another package's `src/`.
- `UpperCamelCase` types, `lowerCamelCase` members, `snake_case` files.

## Widgets and performance

- Split large `build` methods into widget classes, not helper methods.
- No I/O or heavy work in `build()`; keep `setState` as low as possible.
- `ListView.builder` for long lists. Avoid `Opacity` in animations, needless clipping and intrinsic sizing.
- Dispose controllers and subscriptions; check `context.mounted` after an `await`.
- Measure in profile mode before optimizing.

## Security

- SQL injection: parameterized queries (`whereArgs`, drift), never interpolation.
- Build URLs with `Uri`, never by concatenation; validate deep-link parameters.
- WebViews: no untrusted HTML, restrict navigation and JavaScript channels.
- HTTPS only; no token or personal data in logs or crash reports.

## Accessibility and safety

- Tap targets of 48x48 at least, contrast 4.5:1, semantic labels on icon-only controls.
- The UI stays usable with very large text; never convey meaning by color alone.
- Tokens in secure storage, never in preferences or logs; no secret in the source or the bundle.
- Every screen handles loading, empty and error states. User-facing text goes through localization.

## Testing and quality

- Unit tests for every view model, repository and service, with hand-written fakes.
- Widget tests for important views and routing; integration tests for critical journeys.
- Before done: `dart format`, `flutter analyze` with zero warnings, `flutter test` (`dart` for pure Dart).
