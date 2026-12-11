---
title: Run and develop a panel
description: Run the application, distinguish Rust changes from frontend builds and diagnose configuration failures during local development.
type: how-to
related:
  - getting-started/installation
  - concepts/type-safety
  - concepts/schema-and-renderers
  - deployment/doctor
prerequisites:
  - getting-started/installation
---

Run the application with the panel's embedded renderer while you change Rust declarations. Complete [installation](installation.md) first, with a working database and an account permitted by the panel access rule.

## Start the application

From your application root, run:

```shell
laravel dev
```

Use the printed address and open `/admin`. Keep the development environment local and point `DATABASE_URL` at the database created for this application. The starter application's frontend development process is separate from the panel renderer.

The development command rebuilds Rust code as the application changes. Wait for a successful build before diagnosing browser output; a rejected declaration cannot produce an updated panel.

## Change a resource

A resource form is ordinary compiled Rust. For example, this complete builder function adds a length rule and required marker:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::name).required().max_length(255),
    ))
}
# fn main() {}
```

Use the function inside the resource declaration, keeping the other required create fields in your application's complete form. Rebuild and revisit the page. A schema change alters its reuse key, so later visits receive the changed description.

If boot reports a create value with no supply path, fix the complete form rather than suppressing the check. [Types, boot checks and request checks](../concepts/type-safety.md) explains how those failures differ from field validation.

## Build frontend assets when their source changes

Ordinary resource declarations use the prebuilt renderer carried by `halogen-react`. They require no renderer asset build. A custom component, theme or asset module uses its generated application build commands instead.

In the Halogen repository, the npm workspace lives at the repository root. `packages/react` builds the panel into `packages/react/dist/panel`; CI copies that output into `rust/halogen-react/dist`. Applications consuming the published crate don't reproduce that repository workflow.

The renderer's debug asset path can read an available renderer distribution directory without embedding each change again. That supports renderer development; it isn't a reason to build frontend assets after every Rust edit.

## Read failures at their boundary

| Symptom | Inspect |
|---|---|
| Compiler rejects a column or method | Typed builder bounds and the resolved crate's API |
| Application refuses to boot | The combined panel boot report |
| Login refuses a valid account | Environment, verification and panel access policy |
| Record URL returns `404` | Route key, tenant and resource query scope |
| Save returns field errors | Server validation and submitted related keys |
| Search query fails | Engine-specific extensions and indexes |

Read application logs alongside the failed request. `APP_DEBUG` is appropriate for local diagnosis; disable it for production so detailed write errors don't enter user feedback.

## Check and reset the development database

Inspect schema and environment findings with:

```shell
laravel halogen:doctor
```

The doctor checks the configured database; panel boot checks declarations. Run both after adding relationships or changing migrations.

:::warning
`migrate:fresh` drops every table on the configured connection. Verify that it is the disposable development database before resetting it.
:::

```shell
laravel migrate:fresh --seed
```

For repository Shop, the seed recreates the documented team and store records. In your own application, the result follows your own seeders. Keep test configuration isolated from development and production data.

## See also

- How-to: [Inspect configuration with the doctor](../deployment/doctor.md)
- Explanation: [Declarations and rendering](../concepts/schema-and-renderers.md)
- Testing: [Smoke-test resources](../testing/smoke-tests.md)
- Tutorial: [Manage products and categories](../tutorial/products.md)
