---
title: Requirements and compatibility
description: The Rust, Laravel for Rust, database, browser and deployment requirements, with links to package and schema compatibility rules.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
  - shared/support-policy
---

Halogen's Rust edition needs the language and framework versions declared by its release. Your application chooses the database driver.

| Requirement | Supported configuration |
|---|---|
| Rust | 1.99 or later, as `rust-version` declares |
| Laravel for Rust | `^0.3.0` for Halogen 0.2 |
| Renderer | `halogen-react` of the same Halogen release |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

Install `halogen` and `halogen-react` of the same release. `halogen` re-exports the schema's types and the macros, so your application declares neither crate. Commit `Cargo.lock` to record the versions the build resolves.

The repository tests Laravel for Rust at Halogen's minimum supported version, its latest release and its `0.x` branch. The caret requirement accepts compatible framework releases without pinning the minimum.

Before 1.0, a minor release may change public APIs, and only the latest minor receives fixes. Read the [upgrade guides](../upgrade/index.md) before moving between minors and the [changelog](../../shared/changelog.md) for each release's changes.

### Security support [#security-fixes]

Before 1.0, only the latest minor receives security fixes. From 1.0, the latest major and its predecessor receive them. The predecessor's coverage lasts one year after its successor's release. Framework and database vendors set their own support periods.

## Database drivers

| Engine | The application's framework feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL and MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

The `halogen` crate enables the framework's `database` feature and names no driver. Your application's driver feature completes it; a connection URL can't compile in a missing driver.

The [database reference](../reference/databases.md) describes search and ordering on each engine. Accent-insensitive PostgreSQL search needs its extension's migration, while SQLite has its own case-folding rules. Check those differences before promising identical matches across engines.

## Browsers and operating systems

The panel runs in a browser with JavaScript enabled. Encrypted history requires a secure context, provided by HTTPS or localhost. Test accessibility and layout on your users' devices with your deployed theme and controls.

The browser suite in `conformance/browser` runs Chromium. It doesn't establish a tested matrix of browsers and versions. Browser-dependent features, such as passkeys, need checks on the devices you deploy to.

[Laravel for Rust's installation guide](https://laravel.com/rust/docs/0.x/installation) covers development on macOS, Linux and Windows. Build the production binary for its target operating system and architecture, including its database driver and TLS configuration.

## Node and optional capabilities

Serving the panel needs no Node process because the renderer's crate embeds its bundle. A panel that [renders its pages on the server](../deployment/server-rendering.md) runs one on Node 26 or later. Your application's frontend, themes and asset modules have their own build requirements. This repository's npm workspace requires Node 26 or later.

[Optional capabilities](../reference/optional-features.md) lists the Cargo features. Storage, notifications, imports, broadcasting and machine interfaces also need application configuration. Compiling a feature doesn't provision its service.

## Product and schema versions [#the-schema]

The crates and npm packages share one product version. At Go parity, the Go module joins that numbering with `go/vX.Y.Z` tags because it lives under `go/`. That doesn't change a Rust application's requirements.

The wire has a separate version, `v: 1`. The renderer and each plugin declare the schema version they were built for; boot refuses a mismatch with Halogen's. The [support policy](../../shared/support-policy.md#what-plugins-and-themes-rely-on) covers stable extension surfaces and why plugins' schema versions must equal Halogen's. The [schema reference](../../shared/schema.md#versioning) defines compatible payload changes and the renderer's support for the preceding schema version.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Reference: [CSS hooks](../../shared/css-hooks.md)
- Reference: [Databases](../reference/databases.md)
- How-to: [Review a deployment](../deployment/checklist.md)
