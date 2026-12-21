---
title: Run and develop a panel
description: Run the application, distinguish Rust changes from frontend builds and diagnose configuration failures during local development.
type: how-to
related:
  - getting-started/installation
  - concepts/type-safety
  - concepts/schema-and-renderers
  - test-and-deploy/doctor
prerequisites:
  - getting-started/installation
---

After [installation](installation.md), sign in with an account your panel admits. Keep `DATABASE_URL` pointed at the database for this application. You can change a resource and check it in the browser using the renderer that ships with the crate.

## Start the application

Start development from the application root.

```shell
laravel dev
```

Open `/admin` at the printed address. Wait for the Rust build to finish and the application to restart after each edit. If the build fails, check the first compiler diagnostic before troubleshooting what the browser shows.

## Change a resource

Import `Form` and `TextInput` from `halogen::form` and `Product` from your models module. This `form` function takes and returns a `Form<Product>`. It makes the name required and limits it to 255 characters.

::include[../../../rust/examples/shop/docs/getting-started/src/development.rs#getting-started/development/2]{meta='title="src/admin/resources/products.rs"'}

Use the imports at module level and put the function in `impl ProductResource`. Keep the other fields your product needs on Create. After the rebuild, revisit the form. The schema's reuse key changes with its declaration. Look for the required mark and length counter on **Name**.

If boot reports a missing value for Create, check how the form supplies that column. [Types and boot checks](../concepts/type-safety.md) explains why the application can stop before a user submits a form.

## Build frontend assets when their source changes

`halogen-react` embeds the panel bundle. Changing a Rust field or column takes a Rust rebuild. When you edit an application theme, custom component or asset module, run the build command generated for that asset.

If you're working on Halogen itself, the npm workspace starts at the repository root. The renderer builds into `packages/react/dist/panel`. CI copies it to `rust/halogen-react/dist`. In debug mode the renderer can read an available distribution directory from disk.

## Read failures at their boundary

Read the application log alongside the failing request. Start with the earliest failure you can reproduce.

| Symptom | First place to look |
|---|---|
| Rust rejects a setter | The bound on the method and the model column's type |
| Startup stops | The [panel boot report](../reference/boot-errors.md) |
| Login fails for a known user | Environment, verification and panel admission |
| A record URL gives `404` | Route key, tenant membership and resource scope |
| Save shows a field error | The submitted value, related key and validation rule |
| Search fails | Database extensions and indexes |

Use `APP_DEBUG` locally to see detailed errors. Turn it off in production to keep internal write errors out of user messages.

## Check and reset the development database

After changing migrations or relationships, check the declarations at boot and inspect the connected database with the doctor.

```shell
laravel halogen:doctor
```

For a repeatable starting point, recreate a disposable database and run the application's seeders.

:::warning
`migrate:fresh` drops every table on the configured connection. Check `DATABASE_URL` before running it.
:::

```shell
laravel migrate:fresh --seed
```

Shop recreates its team, catalog, customers and orders. Your own seeders determine what appears in your panel. Keep [test databases](../../test-and-deploy/set-up-tests.md) separate from development and production data.

## See also

- **How-to** [Inspect configuration with the doctor](../../test-and-deploy/doctor.md)
- **Explanation** [Declarations and rendering](../concepts/schema-and-renderers.md)
- **Testing** [Smoke-test resources](../../test-and-deploy/set-up-tests.md#smoke-tests)
- **Tutorial** [Manage products and categories](../tutorial/products.md)
