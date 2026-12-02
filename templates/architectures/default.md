# Project Architecture

Mode: auto-detect

<!-- When the architecture is settled, replace "Mode: auto-detect" with the
     chosen architecture and fill in the sections below. -->

## Detection Procedure

1. Identify the language and framework from the manifests at the root:
   `Cargo.toml`, `package.json`, `composer.json`, `go.mod`, `pyproject.toml`,
   `pom.xml`, `build.gradle`, `pubspec.yaml`, `*.csproj`, `mix.exs`.
2. Map the existing directory tree. Look for an established pattern:
   - MVC (`app/Models`, `app/Http/Controllers`, `resources/views` on Laravel; `models/`, `views/`, `controllers/` elsewhere).
   - Framework modules (NestJS `*.module.ts`, Angular feature modules, Django apps).
   - Idiomatic layout (Rust `src/` modules and `lib.rs`/`main.rs`, Go `cmd/` + `internal/` + `pkg/`).
   - Layered or DDD (`Domain/`, `Application/`, `Infrastructure/`).
3. Read 2 or 3 representative files to confirm naming, error handling and test conventions.

## Decision Rules

- **Clear existing pattern**: follow it strictly. Place new code where similar code already lives. Do not introduce a second architecture.
- **Empty repository, or ambiguous / mixed / unknown structure**: STOP. Write no code. Ask the user to choose: MVC, DDD, Hexagonal, MVVM, Clean, or framework default. Record the answer here.

## Detected Architecture

- Language:
- Framework:
- Pattern:
- Test command:
- Lint command:

## Layer Rules

<!-- Fill once detected. State which directory may import which. Example:
- Controllers may import Services and FormRequests. Never Repositories directly.
- Services may import Repositories (through interfaces) and DTOs.
- Models never import Controllers or Services. -->

## Conventions

<!-- Naming, file placement, error handling, test placement. -->
