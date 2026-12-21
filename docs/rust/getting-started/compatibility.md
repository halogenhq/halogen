---
title: Requirements and compatibility
description: The Rust, Laravel Rust, database, browser and deployment requirements, with links to package and schema compatibility rules.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
  - shared/support-policy
---

For Halogen 0.5, use Laravel Rust 0.4 and supply the database driver in your application.

| Requirement | Supported configuration |
|---|---|
| Rust | 1.99 or later, as `rust-version` declares |
| Laravel Rust | 0.4, as `laravel-rust = "0.4.0"` with its patch releases |
| Renderer | `halogen-react` of the same Halogen release |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Build | A C compiler, for the C code of the framework's TLS stack (`aws-lc-sys`) |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js 26 or later, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

The caret requirement `laravel-rust = "0.4.0"` accepts 0.4 patches and excludes 0.5, whose types can differ. Halogen 0.6.0 takes Laravel 0.5. Check the [framework versions](../../shared/support-policy.md#laravel-versions) before changing minors.

Install matching releases of `halogen` and `halogen-react`. Halogen crates require exact versions of each other, so Cargo rejects a mix. Use the schema types and macros re-exported by `halogen` without adding their crates. Commit `Cargo.lock` to record the versions Cargo selects.

Before 1.0, a Halogen minor can change public APIs and only the latest minor receives fixes. Read the [upgrade guides](../upgrade/index.md) and [changelog](../../shared/support-policy.md#changelog). When changing Laravel minors, follow [Laravel's upgrade guide](https://laravel.com/rust/docs/upgrading) too.

CI tests the minimum framework version on pull requests, the latest compatible patch nightly and Laravel's `0.x` branch weekly. The weekly run catches changes ahead of the next minor.

### Security support [#security-fixes]

Before 1.0, security fixes go to the latest minor. From 1.0 they cover the latest major and its predecessor for one year after the successor ships. Framework and database vendors set their own support periods.

## Database drivers

| Engine | The application's framework feature |
|---|---|
| PostgreSQL | `database-postgres` |
| MySQL and MariaDB | `database-mysql` |
| SQLite | `database-sqlite` |

`halogen` enables Laravel's `database` feature. Enable the driver feature in your application before compiling. A connection URL can select only a driver in the binary.

Review [search and ordering by engine](../reference/databases.md). Accent-insensitive search on PostgreSQL requires an extension migration. SQLite folds case differently. Test the matches on the engine you deploy.

## Browsers and operating systems

Use a browser with JavaScript enabled. History encryption requires HTTPS or localhost. Check accessibility, layout, controls and browser features such as passkeys on your users' devices with your deployed theme.

`conformance/browser` exercises Chromium and runs WebKit nightly. This coverage doesn't establish a browser version matrix.

[Laravel Rust's installation guide](https://laravel.com/rust/docs/installation) covers macOS, Linux and Windows. Build for the production operating system and architecture with your database driver and TLS configuration.

## Node and optional capabilities

The renderer embeds its bundle, so the application serves the panel without Node. Use Node 26 or later for [server rendering](../../test-and-deploy/performance.md#server-rendering) and for Halogen's npm packages when building themes or asset modules.

Check [optional capabilities](../reference/optional-features.md) for Cargo features. Configure services separately for storage, notifications, imports, broadcasting and machine interfaces.

## Product and schema versions [#the-schema]

The crates, npm packages and Go module share a product version starting with 0.5.0. The `go/` directory gives the module its tag prefix. `go/v0.5.0` and `v0.5.0` name the same commit. The Go tag adds no dependency to a Rust application.

Rust and Go emit `v: 1` for the same declarations. The renderer and plugins must declare the matching schema version or the panel refuses to boot. The [support policy](../../shared/support-policy.md#what-plugins-and-themes-rely-on) explains plugin compatibility. The [schema reference](../../shared/schema.md#versioning) covers payload changes and how a renderer reads the preceding schema version.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Release and support policy](../../shared/support-policy.md)
- Reference: [Databases](../reference/databases.md)
- Reference: [Plugin registration and lifecycle](../../extending/build-a-plugin.md#registration)
- Reference: [Production checklist](../../test-and-deploy/deployment.md#checklist)
