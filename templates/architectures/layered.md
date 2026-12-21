# Project Architecture

Mode: layered

Controller -> Service -> Repository -> Model.

## Import Rules (who may import whom)

| Layer | May | Must NEVER |
|---|---|---|
| Controller / Command | validate, authorize, call ONE Service, format the output | query the database, hold business rules |
| Service | hold business rules, orchestrate repositories, decide atomicity | query the database, know about HTTP |
| Repository | query, eager load, persist, run transactions | hold business rules |
| Model | relationships, casts, scopes, accessors | orchestrate |

- A use case with no business rule skips the Service: the Controller calls the Repository.
- Data crosses layers as typed objects (DTOs), not raw arrays or request objects.
- A query carrying a business criterion is split: the Service decides the criterion, a Repository method receives it.
- Reuse an existing Repository method before adding one.
- Admin panels and generated CRUD keep their native patterns; they call a Service only for shared logic.

## Testing

- Services: unit tests with fake repositories when the rules are pure.
- Repositories and endpoints: tests against a real test database.
