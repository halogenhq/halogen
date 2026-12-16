---
title: Requirements and compatibility
description: Check Go, Laravel for Go, database, browser and deployment requirements before installing the panel.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
---

Halogen's Go edition is the Go module `halogenhq.dev/halogen`. It follows the language and framework requirements that its `go.mod` declares, and the application chooses its database drivers.

| Requirement | Supported configuration |
|---|---|
| Go | 1.27 or later, as the module's `go` directive declares |
| Laravel for Go | `go.laravel.com` v0.3.0 or later, the minimum that the module's `go.mod` requires |
| Renderer | `halogenhq.dev/halogen/react`, a package of the same module |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

One `go get halogenhq.dev/halogen` brings the panel, its builders, its console commands and the React renderer, since each is a package of the one module. The panel and the renderer therefore always come from the same commit, and the module's `go.sum` entry records which one your application resolved.

`go.mod` requires `go.laravel.com` at the lowest release that Halogen supports, so Go's minimum version selection keeps your application's own requirement when it's higher. The repository tests the module against Laravel for Go's minimum, its latest release and its `0.x` branch.

The Go module carries no release tag until the Go edition reaches the Rust edition's features. Until then, `go get` resolves a pseudo-version of the repository's `main` branch, and any commit may change public APIs. From its first tag, the module takes `go/vX.Y.Z` tags beside each `vX.Y.Z` release of the crates and npm packages, since it lives under `go/` in the repository. The [changelog](../../shared/changelog.md) identifies each release's changes.

### Security support [#security-fixes]

Before 1.0, only the latest minor receives security fixes. From 1.0, coverage includes the latest major and its predecessor, with predecessor security support lasting one year after its successor's release. The framework and database vendors have their own support periods.

## Database drivers

| Engine | Driver in `laravel.Options.Drivers` |
|---|---|
| PostgreSQL | `postgres.Driver`, from `go.laravel.com/db/postgres` |
| MySQL and MariaDB | `mysql.Driver`, from `go.laravel.com/db/mysql`, with a `mysql://` or a `mariadb://` URL |
| SQLite | `sqlite.Driver`, from `go.laravel.com/db/sqlite` |

Halogen's module imports no driver package. Your application lists the drivers it uses in `laravel.Options.Drivers`, and Halogen reads the connection's dialect where a query differs between engines. `DATABASE_URL`'s scheme selects among the listed drivers; when no listed driver handles it, the application stops as it starts, with an error that names the driver to add. Connect to MariaDB with the `mariadb://` scheme, which tells the driver that the server is MariaDB rather than MySQL.

The repository's tests run Halogen's example applications on SQLite and on the oldest and the latest release of PostgreSQL, MySQL and MariaDB that it supports. Search folds case and accents on PostgreSQL through `unaccent`, which needs its extension's migration, and on MySQL and MariaDB through their accent-insensitive collations, while SQLite folds the case of ASCII letters alone. Records without a value sort last on every engine. Check those differences before promising identical matches across engines.

## Browsers and operating systems

The panel is a browser application with JavaScript enabled. Its history encryption needs a secure context, provided by HTTPS or localhost. Test your required devices and browser accessibility with the deployed theme and custom controls.

The repository's browser suite in `conformance/browser` runs Chromium. That evidence doesn't establish a tested version matrix for every browser.

Development follows the framework's operating-system setup. See [Laravel for Go installation](https://laravel.com/go/docs/installation) for macOS, Linux and Windows instructions. Build the production binary for its target operating system and architecture with `GOOS` and `GOARCH`; the database drivers it lists are compiled into it.

## Node and optional capabilities

Serving the panel needs no Node process. The renderer's package embeds its bundle with `//go:embed`, and the panel serves it from the application binary. A panel that [renders its pages on the server](../deployment/server-rendering.md) runs one on Node 26 or later. Your starter application's own frontend has its separate build: `laravel dev` runs Vite beside the server, and `npm run build` builds the assets for production.

The Go module has no build tags or optional packages to switch on. Go links only the packages that your application imports, so a capability costs nothing in the binary until your code uses it.

## Product and schema versions [#the-schema]

The wire carries `v: 1` independently of the product version, so the Go edition and the Rust edition emit the same schema for the same declaration, and one renderer draws both. The [shared schema reference](../../shared/schema.md) defines compatible payload changes and the preceding-version renderer requirement.

A Go application's renderer is a package of the module that declares its panel, so a version mismatch between the two can't occur within one application.

## See also

- How-to: [Install Halogen](installation.md)
- Explanation: [Laravel foundations](new-to-laravel.md)
- Reference: [Schema structure, identifiers and versioning](../../shared/schema.md)
