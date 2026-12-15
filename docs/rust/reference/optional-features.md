---
title: Optional capabilities
description: Select Cargo features, default dependencies and the application’s database driver.
type: reference
related:
  - reference/index
  - concepts/type-safety
  - concepts/writes
prerequisites:
  - concepts/schema-and-renderers
---

Cargo features choose the server's optional capabilities, and the panel's declarations turn their behavior on.

## Server capabilities

The default set is `xlsx`, `generators` and `passkeys`. `search` adds a model's search engine to a list's search, and `contract-checks` belongs in the development dependencies, for [test validation](../testing/set-up.md).

| Feature | Default | Adds | Brings |
|---|---|---|---|
| `xlsx` | On | `halogen::export::Xlsx`, the Excel workbook format of [exports](../resources/exports.md), and `.xlsx` [imports](../resources/imports.md) | `rust_xlsxwriter`, `calamine`, `zip`, `tempfile` |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` [command](commands.md) | `syn` |
| `passkeys` | On | `halogen::auth::PasskeyAuthentication` for WebAuthn passkeys as a second factor of [multi-factor authentication](../users-and-access/mfa.md) | `webauthn-rs`, `uuid` |
| `contract-checks` | Off | `halogen::testing` validates every page, flash and JSON response that a feature test reads against Halogen's contract. `halogen:install` enables it in the application's dev-dependencies | `jsonschema` |
| `search` | Off | `Table::search_engine(Post::search)`, which hands a list's [search](../tables/search.md) to a `#[model(searchable)]` model's search engine | laravel-rust's `search` |

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", features = ["search"] }
halogen-react = "0.4"
laravel-rust = { version = "0.3", features = ["database-postgres"] }
```

Without `xlsx`, exports offer `Csv` and any [format of your own](../resources/exports.md#write-a-format-of-your-own), and imports read CSV alone.

## Fewer dependencies

Turn the default features off and choose the capabilities you use. Leaving out `generators` takes the installer and the generator commands out of the binary.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", default-features = false, features = ["xlsx"] }
halogen-react = "0.4"
```

## Other package capabilities

The renderer, the schema and the macros have no features of their own.

| Crate | Features |
|---|---|
| `halogen-react` | None. It embeds its bundle, and components load in the browser when a page first shows them. |
| `halogen-schema` | None |
| `halogen-macros` | None |

## What Laravel for Rust needs beside them

Halogen enables the framework's database support without a driver, and your application chooses PostgreSQL, MySQL or MariaDB, or SQLite. Shop’s `postgres`, `mysql` and `sqlite` features forward that choice, PostgreSQL by default.

| Database | `laravel-rust` feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL, MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

## Feature gates on docs.rs

The published API documentation builds the default features on PostgreSQL. Build the documentation locally with your application's features to read the gated items, such as `Table::search_engine`.

```shell
cargo doc --open -p halogen --features search
```

## See also

- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Set up tests](../testing/set-up.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
