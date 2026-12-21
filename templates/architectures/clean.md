# Project Architecture

Mode: clean

Feature-first Clean Architecture. Each feature owns its three layers.

## Structure

```text
features/<name>/
├── domain/         # Entities, repository interfaces, use cases. Pure language code.
├── data/           # DTOs, data sources, mappers, repository implementations.
└── presentation/   # Screens, widgets / components, view models.
core/               # Config, network, routing, theme, dependency injection.
```

## Import Rules (who may import whom)

| Layer | May import | Must NEVER import |
|---|---|---|
| domain | domain, language stdlib | data, presentation, any framework, HTTP or storage library |
| data | domain, core | presentation |
| presentation | domain, core | data |

- Flow: View -> ViewModel -> Repository interface -> implementation -> data source.
- Implementations are wired in one composition root, never constructed inline.
- A feature never imports another feature's data or presentation; shared code moves to `core/`.
- Skip the use-case class when it would only forward a call.

## Testing

- domain and view models: unit tests with hand-written fakes. This is where most tests live.
- data: tests against a mock server. presentation: a few widget tests on critical screens.
