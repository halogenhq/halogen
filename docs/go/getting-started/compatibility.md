---
title: Requirements and compatibility
description: Check Go, Laravel for Go, database, browser and deployment requirements before installing the panel.
type: reference
related:
  - getting-started/installation
  - reference/databases
  - reference/optional-features
  - shared/schema
  - shared/support-policy
---

Halogen's Go edition is the Go module `halogenhq.dev/halogen`. It follows the language and framework requirements that its `go.mod` declares, and your application chooses its database drivers.

| Requirement | Supported configuration |
|---|---|
| Go | 1.27 or later, as the module's `go` directive declares |
| Laravel for Go | 0.4, from `go.laravel.com` v0.4.0 |
| Renderer | `halogenhq.dev/halogen/react`, a package of the same module |
| Database | PostgreSQL, MySQL, MariaDB or SQLite |
| Panel server | The application's binary, which serves the renderer's embedded assets |
| Browser | A current browser with JavaScript; HTTPS or localhost for encrypted history |
| Frontend development | Node.js 26 or later, to build the application's own frontend, themes or asset modules |

## Framework and package versions [#one-version-for-every-piece]

One `go get halogenhq.dev/halogen` brings the panel, its builders, its console commands and the React renderer, since each is a package of the one module. The panel and the renderer always come from the same commit, and your application's `go.sum` records which one it resolved.

Each Halogen minor runs on the Laravel for Go minor of the same number: Halogen 0.4 on Laravel for Go 0.4. The module's `go.mod` requires that minor's first release, and Go's minimum version selection keeps your application's own requirement when it's higher, so a 0.4 patch release works. Go sets no upper bound, so an application that requires Laravel for Go 0.5 builds Halogen 0.4 against it, which may not compile: take the Halogen minor of the same number instead. The [support policy](../../shared/support-policy.md#laravel-versions) lists each line's framework.

Until Laravel tags v0.4.0, `main` requires a commit of Laravel for Go's `0.x` branch by its pseudo-version, and an application that requires a newer commit, as Laravel Cloud's Go starter does, builds Halogen against that one. The repository tests the module against Laravel for Go's minimum on each pull request, and against its latest patch release and its `0.x` branch each day, so a framework commit that breaks the build shows there first. Read Laravel for Go's own [upgrade guide](https://laravel.com/go/docs/0.x/upgrade) when its minor changes.

The Go module carries no release tag until the Go edition reaches the Rust edition's features. Until then, `go get` resolves a pseudo-version of the repository's `main` branch, and any commit may change public APIs. From its first tag, the module takes `go/vX.Y.Z` tags beside each `vX.Y.Z` release of the crates and npm packages, since it lives under `go/` in the repository. The [changelog](../../shared/changelog.md) identifies each release's changes, and [Upgrade to 0.4 from 0.3](../upgrade/0-4.md) gives the Go edition's steps.

### Security support [#security-fixes]

Before 1.0, only the latest minor receives security fixes. From 1.0, the latest major and its predecessor receive them, the predecessor for one year after its successor's release. The framework and the database vendors set their own support periods.

## Database drivers

| Engine | Driver in `laravel.Options.Drivers` |
|---|---|
| PostgreSQL | `postgres.Driver`, from `go.laravel.com/db/postgres` |
| MySQL and MariaDB | `mysql.Driver`, from `go.laravel.com/db/mysql`, with a `mysql://` or a `mariadb://` URL |
| SQLite | `sqlite.Driver`, from `go.laravel.com/db/sqlite` |

Halogen's module imports no driver package. Your application lists the drivers it uses in `laravel.Options.Drivers`, and Halogen reads the connection's dialect where a query differs between engines. `DATABASE_URL`'s scheme selects among the listed drivers. When no listed driver handles it, the application stops as it starts, with an error that names the driver to add. Connect to MariaDB with the `mariadb://` scheme, which tells the driver that the server is MariaDB rather than MySQL.

The repository's tests run Halogen's example applications on SQLite and on the oldest and the latest release of PostgreSQL, MySQL and MariaDB that it supports. Search folds case and accents on PostgreSQL through `unaccent`, which needs its extension's migration, and on MySQL and MariaDB through their accent-insensitive collations, while SQLite folds the case of ASCII letters alone. Records without a value sort last on every engine. Check those differences before promising identical matches across engines.

## Browsers and operating systems

The panel is a browser application with JavaScript enabled. Its history encryption needs a secure context, which HTTPS or localhost provides. Test accessibility and layout on your users' devices with your deployed theme and controls.

The repository's browser suite in `conformance/browser` runs Chromium, and WebKit each night. It doesn't establish a tested matrix of browsers and versions.

Development follows the framework's operating-system setup: see [Laravel for Go's installation guide](https://laravel.com/go/docs/0.x/installation) for macOS, Linux and Windows. Build the production binary for its target operating system and architecture with `GOOS` and `GOARCH`, and the database drivers it lists are compiled into it.

## Node and optional capabilities

Serving the panel needs no Node process. The renderer's package embeds its bundle with `//go:embed`, and the panel serves it from the application's binary. A panel that [renders its pages on the server](../deployment/server-rendering.md) runs one on Node 26 or later. Your application's own frontend has a build of its own: `laravel dev` runs Vite beside the server, and `npm run build` builds the assets for production. Halogen's npm packages, which your themes and asset modules build against, require Node 26 or later.

The Go module has no build tags or optional packages to switch on for a panel's features. Go links only the packages that your application imports, so a capability costs nothing in the binary until your code uses it. The one build tag, `halogen_dev_mcp`, compiles the [development server](coding-agents.md) for a coding agent, and a deployed binary leaves it out.

## Product and schema versions [#the-schema]

The wire carries `v: 1`, apart from the product version, so the Go and the Rust editions emit the same schema for the same declaration, and one renderer draws both. The [shared schema reference](../../shared/schema.md) defines compatible payload changes and the renderer's support for the preceding schema version.

A Go application's renderer is a package of the module that declares its panel, so the two can't come from different releases.

## See also

- How-to: [Install Halogen](installation.md)
- Reference: [Release and support policy](../../shared/support-policy.md)
- Reference: [Schema structure, identifiers and versioning](../../shared/schema.md)
- Explanation: [Laravel foundations](new-to-laravel.md)
