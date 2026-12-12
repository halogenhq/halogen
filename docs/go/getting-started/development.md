---
title: Run and develop a panel
description: Run the application, tell Go changes from frontend builds and diagnose configuration failures during local development.
type: how-to
related:
  - getting-started/installation
  - concepts/type-safety
  - concepts/schema-and-renderers
  - deployment/doctor
prerequisites:
  - getting-started/installation
---

Run the application with the panel's embedded renderer while you change Go declarations. Complete [installation](installation.md) first, with a working database and an account that the panel's access ability admits.

## Start the application

From your application's root, run:

```shell
laravel dev
```

Open `/admin` at the printed address. Keep the development environment local and point `DATABASE_URL` at the database created for this application. `laravel dev` also runs a queue worker and Vite for your application's own frontend; the panel's renderer doesn't use Vite.

Saving a `.go` file, `go.mod`, `go.sum` or `.env` rebuilds and restarts the server and the worker. Wait for the restart before diagnosing browser output: a declaration that doesn't compile, or that the panel's `Register` refuses, can't produce an updated panel. Where the `laravel` CLI isn't installed, `go run .` runs the same commands, such as `go run . migrate`.

## Change a resource

A resource's form is ordinary Go. For example, this form function adds a length rule and the required marker:

::include[../../../go/examples/shop/docs/getting-started/development/admin/products.go#getting-started/development/2]{meta='title="admin/products.go"'}

Pass the function to the resource's `Form`, keeping the other fields that a create needs in your application's complete form. Save and revisit the page once the server restarts. A schema change alters its reuse key, so later visits receive the changed description.

The panel's `Register` checks that a create can set every column the model requires: a column that isn't a pointer, the key or a timestamp, and isn't tagged `db:",default"`. If the boot report names a column that a create could leave out, fix the complete form with a required field, a `Default` or a hidden field's `FillOnCreateFunc`, rather than working around the check. [Types, boot checks and request checks](../concepts/type-safety.md) explains how those failures differ from field validation.

## Build frontend assets when their source changes

Ordinary resource declarations use the prebuilt renderer that `halogenhq.dev/halogen/react` embeds. They require no renderer asset build. A custom component, theme or asset module uses your application's own frontend build instead, which the panel loads from your public directory.

In the Halogen repository, the npm workspace lives at the repository's root. `packages/react` builds the panel into `packages/react/dist/panel`; CI copies that output into `go/react/dist`, which the Go module embeds. Applications that use the published module don't reproduce that repository workflow.

The package serves the bundle compiled into the binary, so a renderer change reaches a Go panel through that copy and a rebuild. Go declarations never need a frontend build.

## Read failures at their boundary

| Symptom | Inspect |
|---|---|
| The compiler refuses a field pointer or a setter | The constructor's type parameter, which is the field's type, and the module's API |
| The application refuses to start | The panel's boot report: every problem that `Register` found, joined |
| The login refuses a valid account | `APP_ENV`, email verification and the panel's access ability |
| A record's URL returns `404` | The route key, the tenant and the resource's `QueryFunc` scope |
| A save returns field errors | Server validation and the submitted related keys |
| A search query fails | PostgreSQL's `unaccent` extension, which folded search needs, and the indexes |

Read the application's log alongside the failed request. `APP_DEBUG=true` suits local diagnosis, and a server error's toast then shows its message. Turn it off in production so that detailed write errors don't reach the panel's users.

## Check and reset the development database

Inspect schema and environment findings with:

```shell
laravel halogen:doctor
```

The doctor checks the configured database for each panel that you pass to `console.Commands`; the panel's boot check covers declarations. Run both after adding relationships or changing migrations. Pass the same panel value that `Packages` lists, as Shop's options do in [Install Halogen](installation.md#add-the-dependencies-and-command-provider). With no panel, the command stops with a usage error that says so.

:::warning
`migrate:fresh` drops every table on the configured connection, including tables that no migration created. Verify that `DATABASE_URL` names the disposable development database before resetting it.
:::

```shell
laravel migrate:fresh --seed
```

For Go Shop, the seed recreates the documented team and store records. In your own application, the result follows your own seeders. Keep test configuration isolated from development and production data.

## See also

- Tutorial: [Build your first resource](quickstart.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Testing: [Test forms](../testing/forms.md)
