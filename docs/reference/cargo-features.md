---
title: Cargo features
description: Optional Cargo features, default selections and the application database driver.
type: reference
related:
  - getting-started/installation
  - reference/rust-api
  - production/deployment
  - tables/search
---

Cargo features select Halogen's optional dependencies and APIs.

## `halogen`

The default build enables `xlsx`, `custom-components`, `generators` and `passkeys`.

| Feature | Default | Adds | Brings |
|---|---|---|---|
| `xlsx` | On | Excel workbook [exports](../resources/exports.md) through `ExportFormat::Xlsx`, and `.xlsx` [imports](../resources/imports.md) | `rust_xlsxwriter`, `calamine`, `zip`, `tempfile` |
| `custom-components` | On | `halogen::custom` for [custom fields, columns, entries, widgets and pages](../extending/custom-components.md), render hooks with `HookComponent`, and `halogen::TS` for their props | `ts-rs` |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` [command](commands.md) | `syn` |
| `passkeys` | On | `halogen::auth::PasskeyAuthentication` for WebAuthn passkeys as a second factor of [multi-factor authentication](../users-and-access/mfa.md) | `webauthn-rs`, `uuid` |
| `search` | Off | `SearchMode::Engine` delegates a list's [search](../tables/search.md) to a `#[model(searchable)]` model's search engine | Enables `halogen-macros/search` |

For model search engines, enable `search` in Halogen and Laravel for Rust:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", features = ["search"] }
halogen-react = "0.2"
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

## Fewer dependencies

Set `default-features = false`, then enable the features your application needs. This example retains XLSX imports and exports:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", default-features = false, features = ["xlsx"] }
halogen-react = "0.2"
```

Without `generators`, the binary omits installer and generator commands. Without `custom-components`, it omits `halogen::custom`, `Panel::custom_page`, `Panel::render_hook` and `render_hook_using`.

## `halogen-react`, `halogen-schema` and `halogen-macros`

| Crate | Features |
|---|---|
| `halogen-react` | None. It embeds its bundle; components load in the browser when a page first shows them. |
| `halogen-schema` | None |
| `halogen-macros` | `search`, enabled by `halogen`'s `search`. Don't enable it directly. |

## What Laravel for Rust needs beside them

Halogen enables Laravel for Rust's `database` feature. The application supplies its driver:

| Database | `laravel-rust` feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL, MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

Shop exposes `postgres`, `mysql` and `sqlite` features and defaults to `postgres`. Each enables the corresponding framework driver. [Databases](../production/databases.md) lists engine requirements, including PostgreSQL's `unaccent` extension.

## Feature gates on docs.rs

The docs.rs build includes the default features and PostgreSQL driver. Enable `search` to include `SearchMode::Engine` in locally generated documentation:

```shell
cargo doc --open -p halogen --features search
```

[Installation](../getting-started/installation.md) gives the application dependencies. [Rust API (docs.rs)](rust-api.md) locates public items, [Search a table](../tables/search.md) explains search configuration, and [Deploy a panel](../production/deployment.md) covers the application binary.
