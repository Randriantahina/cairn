# Project Architecture

Mode: hexagonal

Ports & Adapters. The core domain sits at the center and knows nothing about the outside world.

## Structure

```text
core/
├── domain/             # Entities, Value Objects, domain rules. Pure.
└── application/        # Use case implementations (implement inbound ports)
ports/
├── inbound/            # Use case INTERFACES the outside world calls
└── outbound/           # Repository / Gateway / Notifier INTERFACES the core needs
adapters/
├── inbound/            # HTTP controllers, CLI, message consumers, schedulers
└── outbound/           # SQL repositories, HTTP API clients, file storage, mailers
config/                 # Composition root: wires adapters to ports
```

## Import Rules (who may import whom)

| Module | May import | Must NEVER import |
|---|---|---|
| core/domain | stdlib only | ports, adapters, config, any framework or I/O library |
| core/application | core/domain, ports/inbound, ports/outbound | adapters, config |
| ports/inbound | core/domain (types), DTOs | adapters, core/application |
| ports/outbound | core/domain (types) | adapters, core/application |
| adapters/inbound | ports/inbound, DTOs | core/application implementations, adapters/outbound |
| adapters/outbound | ports/outbound, core/domain (types) | adapters/inbound, core/application |
| config | everything | (nothing imports config except the entry point) |

- Inbound adapters call the core ONLY through inbound ports.
- The core reaches the outside ONLY through outbound ports.
- Adapters never talk to each other directly.

## Rules

- Each port is a small, focused interface (Interface Segregation). One gateway per external system.
- Map external formats (HTTP payloads, SQL rows, API JSON) to domain types inside the adapter. Never leak them into the core.
- Swapping an adapter (Postgres -> SQLite, REST -> gRPC) must require zero change in `core/`.

## Testing

- Core: unit tests with in-memory fakes of outbound ports.
- Outbound adapters: integration tests against the real dependency (test DB, sandbox).
- Inbound adapters: tests that drive the port with a stub use case.
- One end-to-end test per critical flow through `config` wiring.
