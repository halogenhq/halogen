---
title: Cargo features
description: The Cargo features of each Halogen crate, which are on by default, and the Laravel for Rust features a panel needs beside them.
type: reference
related:
  - getting-started/installation
  - reference/rust-api
  - production/deployment
  - tables/search
---

The `halogen` crate puts each part that brings dependencies or generated code of its own behind a feature. Four are on by default, so a panel works with `cargo add halogen halogen-react` and nothing more.

## `halogen`

| Feature | Default | Adds | Brings |
|---|---|---|---|
| `xlsx` | On | `ExportFormat::Xlsx`, which writes [exports](../resources/exports.md) as Excel workbooks, and the reading of `.xlsx` files in [imports](../resources/imports.md) | `rust_xlsxwriter`, `calamine`, `zip`, `tempfile` |
| `custom-components` | On | `halogen::custom`, the [custom fields, columns, entries, widgets and pages](../extending/custom-components.md) whose components are yours, render hooks with their `HookComponent`, and `halogen::TS`, which types their props | `ts-rs` |
| `generators` | On | `halogen:install`, `halogen:stubs` and every `make:halogen-*` [command](commands.md) | `syn` |
| `passkeys` | On | `halogen::auth::PasskeyAuthentication`, passkeys as a second factor of [multi-factor authentication](../users-and-access/mfa.md), on WebAuthn | `webauthn-rs`, `uuid` |
| `search` | Off | `SearchMode::Engine`, which hands a list's [search](../tables/search.md) to the search engine of a `#[model(searchable)]` model | Turns on `halogen-macros/search` |

`search` works with Laravel for Rust's own `search` feature, which your app enables beside it:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", features = ["search"] }
halogen-react = "0.2"
laravel-rust = { version = "0.3", features = ["database-postgres", "search"] }
```

## Fewer dependencies

An app that writes no XLSX file, renders no component of its own, runs no generator and offers no passkeys turns the defaults off and names what it uses. Fewer crates then compile, in development and in CI:

```toml {title="Cargo.toml"}
[dependencies]
halogen = { version = "0.2", default-features = false, features = ["xlsx"] }
halogen-react = "0.2"
```

Turning `generators` off removes the commands from your binary, so keep it on in the app you develop in, or turn it on for development alone. Turning `custom-components` off removes `Panel::custom_page`, `Panel::render_hook` and `render_hook_using` along with `halogen::custom`, since none of them has a component to render.

## `halogen-react`, `halogen-schema` and `halogen-macros`

| Crate | Features |
|---|---|
| `halogen-react` | None. The crate embeds its whole bundle; each component of it loads in the browser when a page first shows it. |
| `halogen-schema` | None |
| `halogen-macros` | `search`, which `halogen`'s `search` turns on. Don't enable it yourself. |

## What Laravel for Rust needs beside them

`halogen` enables Laravel for Rust's `database` feature and names no database driver. Your app's driver feature completes it, as the framework's packages guide describes:

| Database | `laravel-rust` feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL, MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

Shop picks its engine with features of its own, `postgres` by default, `mysql` and `sqlite`, each of which turns on the matching `laravel-rust` feature. [Databases](../production/databases.md) covers what each engine needs, such as PostgreSQL's `unaccent` extension.

## Feature gates on docs.rs

docs.rs builds `halogen` with its default features and the PostgreSQL driver. An item behind a feature carries a note, such as "Available on crate feature `xlsx` only", and `SearchMode::Engine`, behind `search`, isn't listed there. Build the docs with every feature you use to read them all:

```shell
cargo doc --open -p halogen --features search
```

## See also

- How-to: [Installation](../getting-started/installation.md)
- Reference: [Rust API (docs.rs)](rust-api.md)
- How-to: [Search a table](../tables/search.md)
- How-to: [Deploy a panel](../production/deployment.md)
