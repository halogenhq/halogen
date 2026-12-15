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

Cargo features select optional server capabilities; panel declarations turn their behavior on.

## Server capabilities

The default set is `xlsx`, `generators` and `passkeys`. Add `search` to both Halogen and the framework when you use model search engines. Keep `contract-checks` and `testing` in development dependencies, for [test validation and the test kit's fakes](../testing/set-up.md#check-every-page-against-the-contract).

| Feature | Default | Adds | Brings |
|---|---|---|---|
| `xlsx` | On | `halogen::export::Xlsx`, the Excel workbook format of [exports](../resources/exports.md), and `.xlsx` [imports](../resources/imports.md) | `rust_xlsxwriter`, `calamine`, `zip`, `tempfile` |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` [command](commands.md) | `syn` |
| `passkeys` | On | `halogen::auth::PasskeyAuthentication` for WebAuthn passkeys as a second factor of [multi-factor authentication](../users-and-access/mfa.md) | `webauthn-rs`, `uuid` |
| `contract-checks` | Off | `halogen::testing` validates every page, flash and JSON response that a feature test reads against Halogen's contract. `halogen:install` enables it in the application's dev-dependencies | `jsonschema` |
| `testing` | Off | `halogen::testing`'s fakes of the parties whose keys sign what the panel verifies: `FakeIdentityProvider`, which signs the ID-JAGs of [enterprise-managed authorization](../integrations/enterprise.md), and with `passkeys`, `FakeAuthenticator`, which answers [passkey ceremonies](../testing/accounts.md#answer-the-challenge) | `p256`, `serde_cbor_2` |
| `search` | Off | `SearchMode::Engine` delegates a list's [search](../tables/search.md) to a `#[model(searchable)]` model's search engine | Enables `halogen-macros/search` |

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", features = ["search"] }
halogen-react = "0.4"
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }

[dev-dependencies]
halogen = { version = "0.4", features = ["contract-checks", "testing"] }
```

Without `xlsx`, exports offer `Csv` and any [format of your own](../resources/exports.md#write-a-format-of-your-own), and imports read CSV alone.

## Fewer dependencies

Disable the default features and select only the capabilities you use. Leaving out `generators` removes the installer and generator commands from the binary.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", default-features = false, features = ["xlsx"] }
halogen-react = "0.4"
```

## Other package capabilities

The renderer and schema crates expose no feature choices. Enable macro search support through `halogen`, never directly.

| Crate | Features |
|---|---|
| `halogen-react` | None. It embeds its bundle; components load in the browser when a page first shows them. |
| `halogen-schema` | None |
| `halogen-macros` | `search`, enabled by `halogen`'s `search`. Don't enable it directly. |

## What Laravel for Rust needs beside them

Halogen enables the framework's database support without a driver. Your application selects PostgreSQL, MySQL/MariaDB or SQLite. Shop’s `postgres`, `mysql` and `sqlite` features forward that choice and default to PostgreSQL.

| Database | `laravel-rust` feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL, MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

## Feature gates on docs.rs

Published API documentation uses the default features and PostgreSQL. Generate local docs with your application’s features to inspect gated APIs, such as engine search and the test kit's fakes.

```shell
cargo doc --open -p halogen --features search,testing
```

## See also

- How-to: [Deploy a panel](../deployment/deployment.md)
- Testing: [Set up tests](../testing/set-up.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
