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

Halogen's Rust edition needs the language and framework versions that its release declares. Your application chooses the database driver.

| Requirement | Supported configuration |
|---|---|
| Rust | 1.99 or later, as `rust-version` declares |
| Laravel for Rust | 0.4, as `laravel-rust = "0.4.0"` with its patch releases |
| Renderer | `halogen-react` of the same Halogen release |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Build | A C compiler, for the C code of the framework's TLS stack (`aws-lc-sys`) |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js 26 or later, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

Halogen 0.5 runs on Laravel for Rust 0.4. Its crates require `laravel-rust = "0.4.0"`, which takes the framework's 0.4 patch releases and refuses 0.5, whose types differ, so a Laravel minor arrives with a Halogen minor that requires it. The [support policy](../../shared/support-policy.md#laravel-versions) lists each line's framework.

Install `halogen` and `halogen-react` of the same release. Each of Halogen's crates requires the others at its own exact version, so Cargo refuses a mix of releases. `halogen` re-exports the schema's types and the macros, so your application declares neither crate. Commit `Cargo.lock` to record the versions that the build resolves.

The repository tests Laravel for Rust at Halogen's minimum on each pull request, at its latest patch release each night and on its `0.x` branch, where the next minor takes shape, each week. Before 1.0, a minor release may change public APIs, and only the latest minor receives fixes. Read the [upgrade guides](../upgrade/index.md) before moving between minors, with Laravel for Rust's own [upgrade guide](https://laravel.com/rust/docs/upgrading) for the framework's changes, and the [changelog](../../shared/changelog.md) for each release's changes.

### Security support [#security-fixes]

Before 1.0, only the latest minor receives security fixes. From 1.0, the latest major and its predecessor receive them, the predecessor for one year after its successor's release. The framework and the database vendors set their own support periods.

## Database drivers

| Engine | The application's framework feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL and MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

The `halogen` crate enables the framework's `database` feature and names no driver. Your application's driver feature completes it, and a connection URL can't compile in a driver that the binary lacks.

The [database reference](../reference/databases.md) describes search and ordering on each engine. Accent-insensitive search on PostgreSQL needs its extension's migration, while SQLite has its own case-folding rules. Check those differences before promising identical matches across engines.

## Browsers and operating systems

The panel runs in a browser with JavaScript enabled. Encrypted history needs a secure context, which HTTPS or localhost provides. Test accessibility and layout on your users' devices with your deployed theme and controls.

The browser suite in `conformance/browser` runs Chromium, and WebKit each night. It doesn't establish a tested matrix of browsers and versions. A feature that depends on the browser, such as passkeys, needs checks on the devices you deploy to.

[Laravel for Rust's installation guide](https://laravel.com/rust/docs/installation) covers development on macOS, Linux and Windows. Build the production binary for its target operating system and architecture, with its database driver and TLS configuration.

## Node and optional capabilities

Serving the panel needs no Node process, since the renderer's crate embeds its bundle. A panel that [renders its pages on the server](../deployment/server-rendering.md) runs one on Node 26 or later. Halogen's npm packages, which your themes and asset modules build against, require Node 26 or later as well.

[Optional capabilities](../reference/optional-features.md) lists the Cargo features. Storage, notifications, imports, broadcasting and machine interfaces also need the application's configuration: compiling a feature doesn't provision its service.

## Product and schema versions [#the-schema]

The crates and npm packages share one product version. The Go module joins that numbering with `go/vX.Y.Z` tags once the Go edition reaches the Rust edition's features, since it lives under `go/`. That doesn't change a Rust application's requirements.

The wire has a version of its own, `v: 1`. The renderer and each plugin declare the schema version they were built for, and boot refuses a mismatch with Halogen's. The [support policy](../../shared/support-policy.md#what-plugins-and-themes-rely-on) covers the stable extension surfaces and why a plugin's schema version must equal Halogen's. The [schema reference](../../shared/schema.md#versioning) defines compatible payload changes and the renderer's support for the preceding schema version.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Release and support policy](../../shared/support-policy.md)
- Reference: [Databases](../reference/databases.md)
- Reference: [Plugin registration and lifecycle](../plugins/reference.md)
- Reference: [Production checklist](../deployment/checklist.md)
