# Project Architecture

Mode: ddd

Domain-Driven Design with isolated Bounded Contexts.

## Structure

```text
<context>/              # One directory per Bounded Context (e.g. Billing/, Catalog/)
├── Domain/             # Entities, Value Objects, Aggregates, Domain Events,
│                       # Domain Services, Repository INTERFACES
├── Application/        # Use Cases (one class/function per use case), Commands,
│                       # Queries, DTOs, Application Services
├── Infrastructure/     # Repository implementations, ORM mappings, API clients,
│                       # message bus, framework adapters
└── Presentation/       # HTTP controllers, CLI commands, GraphQL resolvers,
                        # request validation, response mapping
```

## Import Rules (who may import whom)

| Layer | May import | Must NEVER import |
|---|---|---|
| Domain | Domain (same context), language stdlib | Application, Infrastructure, Presentation, any framework, ORM, HTTP or DB library |
| Application | Domain | Infrastructure, Presentation, framework HTTP layer |
| Infrastructure | Domain, Application | Presentation |
| Presentation | Application (Use Cases, DTOs) | Infrastructure directly, Domain entities in responses |

- Dependencies point inward: Presentation -> Application -> Domain <- Infrastructure.
- Infrastructure implements interfaces declared in Domain (repositories) or Application (gateways).
- Wire implementations at the composition root (container, `main`, service provider) only.

## Bounded Context Rules

- A context never imports another context's Domain or Infrastructure.
- Cross-context communication goes through: Domain Events, an Application-level public API, or an Anti-Corruption Layer in Infrastructure.
- Shared code lives in `Shared/` (or `SharedKernel/`) and stays minimal: IDs, Money, common Value Objects.

## Domain Rules

- Pure code: no annotations from the ORM or framework, no I/O, no global clock (inject it).
- Enforce invariants inside Aggregates. Constructors and factories reject invalid state.
- Value Objects are immutable and compared by value.
- Use the Ubiquitous Language: names come from the business, not from tables.

## Testing

- Domain: fast unit tests, no mocks needed.
- Application: unit tests with in-memory repository fakes.
- Infrastructure: integration tests against real adapters (test DB, sandboxed APIs).
- Presentation: thin HTTP/CLI tests on the happy path and validation errors.
