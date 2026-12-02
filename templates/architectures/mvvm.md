# Project Architecture

Mode: mvvm

Model-View-ViewModel for UI applications (mobile, desktop, SPA).

## Structure

```text
Views/          # Screens and components. Pure rendering + binding to a ViewModel.
ViewModels/     # Reactive state and commands. One ViewModel per screen/feature.
Models/         # Entities, DTOs, Value Objects. Plain data, no UI, no I/O.
Services/       # API clients, repositories, storage, platform services (behind interfaces).
```

## Import Rules (who may import whom)

| Layer | May import | Must NEVER import |
|---|---|---|
| Views | ViewModels, Models (read-only display types), UI toolkit | Services, repositories, HTTP/DB clients |
| ViewModels | Models, Service INTERFACES | Views, any UI toolkit type (widgets, context, DOM, navigation primitives) |
| Models | stdlib only | Views, ViewModels, Services, UI toolkit |
| Services | Models | Views, ViewModels |

## View Rules

- Zero business logic. No validation rules, no calculations, no API calls.
- A View only: renders state exposed by its ViewModel, and forwards user events to ViewModel commands.
- Formatting purely for display (date, currency) is allowed if the toolkit provides it.

## ViewModel Rules

- Exposes observable state (streams, signals, `StateFlow`, `ObservableObject`, stores) and commands (methods).
- Zero UI imports: it must be unit-testable without rendering anything.
- Receives Services through constructor injection, typed as interfaces.
- State is immutable from the View's side: Views read, ViewModels write.
- Navigation is expressed as state or events, never by calling the UI navigator directly.

## Service Rules

- Every Service is defined by an interface consumed by ViewModels; implementations are injected at the composition root.
- Services return Models, never raw JSON or DB rows.

## Testing

- ViewModels: unit tests with fake Services. This is where most tests live.
- Services: integration tests against a mock server or test DB.
- Views: a few widget/component/snapshot tests for critical screens.
