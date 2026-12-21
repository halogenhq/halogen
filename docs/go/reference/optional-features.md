---
title: Optional capabilities
description: Choose the packages, registrations and database drivers that a Laravel Go application needs for its panel.
type: reference
related:
  - getting-started/installation
  - getting-started/compatibility
  - reference/databases
  - panels/notifications
prerequisites:
  - concepts/schema-and-renderers
---

Look in [`bootstrap/app.go`](../getting-started/installation.md#add-the-dependencies-and-command-provider) first. The application lists its packages, commands and database drivers there. The panel and its resources decide which capabilities users can reach, and a package that the application doesn't import stays out of its binary. One capability waits for a build tag, the development server, which no deployed binary needs.

## Server capabilities

The package paths below are relative to `halogenhq.dev/halogen`.

| Capability | What to register or declare |
|---|---|
| Console commands | List `console.New[models.User]()` in `laravel.Options.Packages`. `halogen:doctor` inspects and `halogen:prune` cleans the panels that the application lists. |
| File exports | Register `Resource.Export`. The `export` package offers CSV by default. To offer Excel, include `xlsx.Workbook{}` from `export/xlsx` in `Exporter.Formats`. Include `export.CSV{}` too if users need both. |
| File imports | Register `Resource.Import` with an importer from `imports`, which reads CSV. To read the first sheet of an Excel workbook too, give the panel `WorkbookImports(xlsx.Reader{})` from `imports/xlsx`. Every import of that panel reads workbooks then, a plugin's among them. |
| Model search | Set `Table.SearchMode` to `schema.SearchModeEngine` and list the model in `laravel.Options.Searchable`, as [search-engine matching](../../tables/search.md#engine) shows. Follow the [framework's search guide](https://laravel.com/go/docs/0.x/search) for indexing. |
| Second factors | Give the panel a profile and pass a configuration from `accounts.NewMultiFactorAuthentication` to `Panel.MultiFactorAuthentication`. The `accounts` package offers authenticator apps with recovery codes, email codes and passkeys, and takes [a provider of your own](../../users-and-access/mfa.md#add-a-provider-of-your-own). `Panel.PasskeyLogin` lets a passkey [sign its user in](../../users-and-access/mfa.md#sign-in-with-a-passkey). |
| AI access | Give the panel `ai.NewAccessTokens` and `ai.NewOAuthServer` from `ai`, and its MCP server from `mcp`. `halogen:install --ai` writes the stores and their migrations. See [Give clients scoped access](../../integrations/access.md) and [Serve an MCP server](../../integrations/mcp-server.md). |
| Coding agents | Run `go run -tags halogen_dev_mcp . halogen:mcp`. The tag compiles the [development server](../getting-started/coding-agents.md) into that build alone, with its MCP SDK and the documentation that it searches. |
| Contract checks | Import `halogentest` in your tests. Its page readers validate the props, flash and errors they read against the embedded contract. |
| Test fakes | `halogentest.NewFakeIdentityProvider` signs the assertions of [an identity provider that grants access](../../integrations/oauth.md), and `halogentest.NewFakeAuthenticator` answers [passkey ceremonies](../../test-and-deploy/test-actions.md#answer-the-challenge). |

Imports and queued exports, including workbooks, need [database notifications](../../panels/notifications.md#database). Give the notification store to `Panel.DatabaseNotifications`. Run a worker for an asynchronous queue.

## Fewer dependencies

Choose the drivers your application uses. For example, a PostgreSQL application that runs its tests on SQLite needs both drivers. An application that runs both environments on PostgreSQL can leave out SQLite.

The Excel workbook's library, excelize, comes with `export/xlsx` and `imports/xlsx` alone. An application, or a plugin, that imports neither builds without it, whatever else of the module it uses.

Keep `halogentest` imports in `_test.go` files. To inspect the packages your application builds, run `go list -deps .` in the module directory that holds `main.go`. Shop's list includes the renderer and command package. Its test helpers belong to the test build.

## Other package capabilities

The `react` package embeds the compiled bundle. Choose it with `Panel.Renderer`, and the panel serves its assets.

The `schema` package defines the wire types and exposes the embedded JSON Schema files through `schema.Contract()`. The [schema version](../../shared/schema.md) identifies the wire format. The Go module version selects the builders, schema package and renderer together.

## What Laravel needs beside them

List the driver values in `laravel.Options.Drivers`. Halogen uses the dialect of the connection that Laravel Go opens.

| Database | Package | Driver | URL scheme |
|---|---|---|---|
| PostgreSQL | `go.laravel.com/db/postgres` | `postgres.Driver` | `postgres://` |
| MySQL | `go.laravel.com/db/mysql` | `mysql.Driver` | `mysql://` |
| MariaDB | `go.laravel.com/db/mysql` | `mysql.Driver` | `mariadb://` |
| SQLite | `go.laravel.com/db/sqlite` | `sqlite.Driver` | `sqlite:` |

Check [database compatibility](databases.md) before choosing search indexes or a text collation.

## Checking the installed API [#feature-gates-on-docsrs]

Run `go list -m halogenhq.dev/halogen` in your application to identify the selected version or local replacement. Read signatures from that copy with `go doc`. For example, `go doc halogenhq.dev/halogen/console.New` shows what registers the commands.

## See also

- Reference: [Requirements and compatibility](../getting-started/compatibility.md)
- How-to: [Run and develop a panel](../getting-started/development.md)
- Testing: [Test forms](../../test-and-deploy/test-resources.md#forms)
