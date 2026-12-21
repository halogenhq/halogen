---
title: Requirements and compatibility
description: Check Go, Laravel Go, database, browser and deployment requirements before installing the panel.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
  - shared/support-policy
---

For Halogen 0.5, use Laravel Go 0.4 and supply the database driver in your application.

| Requirement | Supported configuration |
|---|---|
| Go | 1.27 or later, as the module's `go` directive declares |
| Laravel Go | 0.4, from `go.laravel.com` v0.4.0 |
| Renderer | `halogenhq.dev/halogen/react`, a package of the same module |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js 26 or later, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

Install `halogenhq.dev/halogen` with `go get halogenhq.dev/halogen@v0.5.0`. The module contains the panel, builders, console commands and React renderer. A versionless request can select a later release. Check the selected versions with `go list -m halogenhq.dev/halogen go.laravel.com`. Commit `go.mod` and `go.sum` together.

The module requires `go.laravel.com v0.4.0`. Go keeps a higher 0.4 patch required by your application. Minimum version selection sets no upper bound. Another requirement can select 0.5 or a pseudo-version from Laravel's `0.x` branch, as a Laravel Cloud starter can. Those builds may contain incompatible changes.

Keep Laravel Go on 0.4 until you move to Halogen 0.6.0 for Laravel 0.5. Read [Laravel's upgrade guide](https://laravel.com/go/docs/upgrading) when you change framework minors. For a panel built from a Halogen development commit, follow [Upgrade to 0.5](../upgrade/0-5.md).

CI tests the minimum framework version on pull requests, the latest compatible patch nightly and Laravel's `0.x` branch weekly. The weekly run catches changes ahead of the next minor.

### Security support [#security-fixes]

Before 1.0, security fixes go to the latest minor. From 1.0 they cover the latest major and its predecessor for one year after the successor ships. Framework and database vendors set their own support periods.

## Database drivers

| Engine | Driver in `laravel.Options.Drivers` |
|---|---|
| PostgreSQL | `postgres.Driver`, from `go.laravel.com/db/postgres` |
| MySQL and MariaDB | `mysql.Driver`, from `go.laravel.com/db/mysql`, with a `mysql://` or a `mariadb://` URL |
| SQLite | `sqlite.Driver`, from `go.laravel.com/db/sqlite` |

List your drivers in `laravel.Options.Drivers`. Halogen imports none and selects SQL by the connection's dialect. The `DATABASE_URL` scheme chooses a registered driver. Use `mariadb://` to distinguish MariaDB from MySQL. If no driver accepts the URL, startup fails with the name of the driver to add.

CI runs the examples on SQLite and the oldest and latest supported PostgreSQL, MySQL and MariaDB releases. Records with missing values sort last on every engine. PostgreSQL needs the `unaccent` extension migration to fold accents as well as case. MySQL and MariaDB use accent-insensitive collations. SQLite folds only ASCII case. Check the results on your target engine.

## Browsers and operating systems

Use a browser with JavaScript enabled. History encryption requires HTTPS or localhost. Check accessibility, layout, controls and browser features such as passkeys on your users' devices with your deployed theme.

`conformance/browser` exercises Chromium and runs WebKit nightly. This coverage doesn't establish a browser version matrix.

[Laravel Go's installation guide](https://laravel.com/go/docs/installation) covers macOS, Linux and Windows. Set `GOOS` and `GOARCH` for the production binary. Go compiles the listed database drivers into it.

## Node and optional capabilities

The renderer embeds its bundle with `//go:embed`, so the application serves the panel without Node. Use Node 26 or later for [server rendering](../../test-and-deploy/performance.md#server-rendering) and for Halogen's npm packages when building themes or asset modules.

Your application's frontend has its own build. `laravel dev` runs Vite alongside the server. Use `npm run build` for production assets.

Panel features require no build tags. Go links the packages the application uses. Reserve `halogen_dev_mcp` for the [development server](coding-agents.md) and omit it from deployment builds.

## Product and schema versions [#the-schema]

The crates, npm packages and Go module share a product version starting with 0.5.0. The `go/` directory gives the module its tag prefix. `go/v0.5.0` and `v0.5.0` name the same commit. The renderer and panel always come from one module version. See the [changelog](../../shared/support-policy.md#changelog) for each release.

Rust and Go emit `v: 1` for the same declarations. The renderer and plugins must declare the matching schema version or the panel refuses to boot. The [support policy](../../shared/support-policy.md#what-plugins-and-themes-rely-on) explains plugin compatibility. The [schema reference](../../shared/schema.md#versioning) covers payload changes and how a renderer reads the preceding schema version.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Release and support policy](../../shared/support-policy.md)
- Reference: [Schema structure, identifiers and versioning](../../shared/schema.md)
- Explanation: [Laravel foundations](new-to-laravel.md)
