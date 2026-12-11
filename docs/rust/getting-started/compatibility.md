---
title: Requirements and compatibility
description: Check Rust, Laravel for Rust, database, browser and deployment requirements before installing the panel.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
---

Halogen's Rust edition follows the language and framework requirements declared by its release, with the application choosing its database driver.

| Requirement | Supported configuration |
|---|---|
| Rust | 1.99 or later, as declared by `rust-version` |
| Laravel for Rust | `^0.3.0` for Halogen 0.2 |
| Renderer | `halogen-react` from the same Halogen release |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Panel server | Application binary serving the renderer's embedded assets |
| Browser | Modern browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js when building application frontend assets or extensions |

## Framework and package versions [#one-version-for-every-piece]

Install `halogen` and `halogen-react` together. The schema and macros are re-exported by `halogen`; ordinary applications don't need separate declarations for those crates. Keep a committed `Cargo.lock` to identify the resolved versions.

The repository checks Laravel for Rust at its minimum compatible version, the latest compatible release and its `0.x` branch. A caret requirement accepts compatible framework updates; it doesn't require an exact lock to the minimum.

Before 1.0, minor releases may change public APIs and the latest minor receives fixes. Read the [upgrade guides](../upgrade/index.md) before changing the dependency line. The [changelog](../../shared/changelog.md) identifies each release's changes.

### Security support [#security-fixes]

Before 1.0, only the latest minor receives security fixes. From 1.0, coverage includes the latest major and its predecessor, with predecessor security support lasting one year after its successor's release. The framework and database vendors have their own support periods.

## Database drivers

| Engine | Application's framework feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL and MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

The `halogen` crate enables the framework's `database` capability without naming a driver. Your application completes that configuration. Selecting a connection URL doesn't enable a missing compiled feature.

The [database reference](../reference/databases.md) documents engine-specific search and ordering. PostgreSQL accent-insensitive search needs its extension migration; SQLite search has different folding behaviour. Check those details before promising the same matching rules across engines.

## Browsers and operating systems

The panel is a browser application with JavaScript enabled. Its history encryption needs a secure context, provided by HTTPS or localhost. Test your required devices and browser accessibility with the deployed theme and custom controls.

The repository's browser suite in `conformance/browser` runs Chromium. That evidence doesn't establish a tested version matrix for every browser. Browser-dependent features such as passkeys need their own deployment and device checks.

Development follows the framework's operating-system setup. See [Laravel for Rust installation](https://laravel.com/rust/docs/0.x/installation) for macOS, Linux and Windows instructions. Build the production binary for its target operating system and architecture; the database driver and TLS configuration remain part of that build.

## Node and optional capabilities

Serving the panel needs no Node process. The renderer crate carries its bundle. Your starter application's own frontend, themes and custom asset modules have separate build requirements. This repository's npm workspace declares Node 24 or later.

Use [optional capabilities](../reference/optional-features.md) for Cargo feature choices. Storage, notifications, imports, broadcasting and machine interfaces also need their corresponding application configuration; enabling a compiled feature doesn't provision those services.

## Product and schema versions [#the-schema]

The crates and npm packages share the product version. The Go module joins the same release numbering at Go parity, using `go/vX.Y.Z` tags because it lives under `go/`. Its edition doesn't change a Rust application's dependency requirement.

The wire carries `v: 1` independently of the product version. A renderer declares its supported schema version, and boot rejects a mismatch. The [shared schema reference](../../shared/schema.md) defines compatible payload changes and the preceding-version renderer requirement.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Databases](../reference/databases.md)
- Reference: [Optional capabilities](../reference/optional-features.md)
- How-to: [Review a deployment](../deployment/checklist.md)
