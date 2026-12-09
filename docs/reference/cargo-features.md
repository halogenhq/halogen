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

Cargo features select the optional dependencies and APIs included in a Halogen build.

## `halogen`

The default build enables `xlsx`, `custom-components`, `generators` and `passkeys`.

| Feature | Default | Adds | Brings |
|---|---|---|---|
| `xlsx` | On | `ExportFormat::Xlsx`, which writes [exports](../resources/exports.md) as Excel workbooks, and the reading of `.xlsx` files in [imports](../resources/imports.md) | `rust_xlsxwriter`, `calamine`, `zip`, `tempfile` |
| `custom-components` | On | `halogen::custom`, the [custom fields, columns, entries, widgets and pages](../extending/custom-components.md) whose components are yours, render hooks with their `HookComponent`, and `halogen::TS`, which types their props | `ts-rs` |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` [command](commands.md) | `syn` |
| `passkeys` | On | `halogen::auth::PasskeyAuthentication`, passkeys as a second factor of [multi-factor authentication](../users-and-access/mfa.md), on WebAuthn | `webauthn-rs`, `uuid` |
| `search` | Off | `SearchMode::Engine`, which hands a list's [search](../tables/search.md) to the search engine of a `#[model(searchable)]` model | Turns on `halogen-macros/search` |

Enable `search` in both Halogen and Laravel for Rust when a model uses a search engine:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.1", features = ["search"] }
halogen-react = "0.1"
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

## Fewer dependencies

Set `default-features = false`, then list the features the application needs. This configuration retains XLSX imports and exports:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.1", default-features = false, features = ["xlsx"] }
halogen-react = "0.1"
```

Without `generators`, the binary has no installer or generator commands. Without `custom-components`, it has no `halogen::custom`, `Panel::custom_page`, `Panel::render_hook` or `render_hook_using`.

## `halogen-react`, `halogen-schema` and `halogen-macros`

| Crate | Features |
|---|---|
| `halogen-react` | None. The crate embeds its whole bundle; each component of it loads in the browser when a page first shows it. |
| `halogen-schema` | None |
| `halogen-macros` | `search`, which `halogen`'s `search` turns on. Don't enable it yourself. |

## What Laravel for Rust needs beside them

Halogen enables Laravel for Rust's `database` feature. The application supplies its driver:

| Database | `laravel-rust` feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL, MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

Shop exposes `postgres`, `mysql` and `sqlite` features and defaults to `postgres`. Each enables the corresponding framework driver. [Databases](../production/databases.md) lists engine requirements, including PostgreSQL's `unaccent` extension.

## Feature gates on docs.rs

The docs.rs build includes the default features and PostgreSQL driver. To include `SearchMode::Engine` in locally generated documentation, enable `search`:

```shell
cargo doc --open -p halogen --features search
```

[Installation](../getting-started/installation.md) gives the application dependencies. Use [Rust API (docs.rs)](rust-api.md) to locate an item, [Search a table](../tables/search.md) to configure search, and [Deploy a panel](../production/deployment.md) to prepare the binary.
