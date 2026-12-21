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

The default set is `xlsx`, `generators` and `passkeys`. `search` goes in the dependencies of an application whose lists search a model's search engine, and `dev-mcp` in none: the command that starts the development server turns it on. `contract-checks` and `testing` belong in its development dependencies, for [test validation](../../test-and-deploy/set-up-tests.md#check-every-page-against-the-contract) and the test kit's fakes.

| Feature | Default | Adds | Brings |
|---|---|---|---|
| `xlsx` | On | `halogen::export::Xlsx`, the Excel workbook format of [exports](../../resources/exports.md#exports), and `.xlsx` [imports](../../resources/exports.md#imports) | `rust_xlsxwriter`, `calamine`, `zip`, `tempfile` |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` [command](commands.md) | `syn`, `proc-macro2` |
| `passkeys` | On | `halogen::auth::PasskeyAuthentication` for WebAuthn passkeys as a second factor of [multi-factor authentication](../../users-and-access/mfa.md), and `Panel::passkey_login` for [signing in with one](../../users-and-access/mfa.md#sign-in-with-a-passkey) | `webauthn-rs`, `uuid` |
| `search` | Off | `Table::search_engine(Post::search)`, which hands a list's [search](../../tables/search.md) to a `#[model(searchable)]` model's search engine | laravel-rust's `search` |
| `dev-mcp` | Off | [`halogen:mcp`](commands.md#halogenmcp), the development server for [coding agents](../getting-started/coding-agents.md), with the documentation that it searches, and `halogen::testing::DevMcp`, which calls it in a test | rmcp's `transport-io` |
| `contract-checks` | Off | `halogen::testing` validates every page, flash and JSON response that a feature test reads against Halogen's contract. `halogen:install` enables it in the application's dev-dependencies | `jsonschema` |
| `testing` | Off | `halogen::testing`'s fakes of the parties whose keys sign what the panel verifies: `FakeIdentityProvider`, which signs the ID-JAGs of [enterprise-managed authorization](../../integrations/oauth.md#enterprise), and with `passkeys`, `FakeAuthenticator`, which answers [passkey ceremonies](../../test-and-deploy/test-actions.md#answer-the-challenge) | `p256`, `serde_cbor_2` |

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", features = ["search"] }
halogen-react = "0.4"
laravel-rust = { version = "0.4", features = ["database-postgres"] }

[dev-dependencies]
halogen = { version = "0.4", features = ["contract-checks", "testing"] }
```

Without `xlsx`, exports offer `Csv` and any [format of your own](../../resources/exports.md#write-a-format-of-your-own), and imports read CSV alone.

## Fewer dependencies

Turn the default features off and choose the capabilities you use. Leaving out `generators` takes the installer and the generator commands out of the binary.

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.4", default-features = false, features = ["xlsx"] }
halogen-react = "0.4"
```

## Other package capabilities

The renderer and the schema have no features of their own.

| Crate | Features |
|---|---|
| `halogen-react` | None. It embeds its bundle, and components load in the browser when a page first shows them. |
| `halogen-schema` | None |
| `halogen-macros` | `dev-mcp`, which `halogen`'s feature of that name turns on |

## What Laravel needs beside them

Halogen enables the framework's database support without a driver, and your application chooses PostgreSQL, MySQL or MariaDB, or SQLite. Shop’s `postgres`, `mysql` and `sqlite` features forward that choice, PostgreSQL by default.

| Database | `laravel-rust` feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL, MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

## Feature gates on docs.rs

The published API documentation builds the default features on PostgreSQL. Build the documentation locally with your application's features to read the gated items, such as `Table::search_engine` and the test kit's fakes.

```shell
cargo doc --open -p halogen --features search,testing
```

## See also

- How-to: [Deploy a panel](../../test-and-deploy/deployment.md)
- Testing: [Set up tests](../../test-and-deploy/set-up-tests.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
