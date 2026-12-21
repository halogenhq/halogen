---
title: Types, boot checks and request checks
description: Locate configuration failures in the compiler, panel boot or request handling, with examples of each boundary.
type: explanation
related:
  - reference/boot-errors
  - test-and-deploy/set-up-tests
  - users-and-access/authorization
  - test-and-deploy/doctor
prerequisites:
  - concepts
---

When a product form fails, start with what the check needs to know. Rust knows the type of the stock column. The panel's boot knows which resources you registered. Only a request tells whether one user may save this product with these values.

## Typed columns

Laravel Rust's `#[model]` gives each stored field a typed column, which names its model and its value's type. A `Form<Product>` reads both throughout its tuple of components.

::include[../../../rust/examples/shop/docs/concepts/src/type_safety.rs#concepts/type-safety/1]{meta='title="src/admin/resources/products.rs"'}

The first `TextInput` limits an SKU to 32 characters. The second takes a numeric minimum and shows **units** beside the stock. The toggle edits the boolean `featured` flag.

Rename a field and Rust points at each caller of the old column. A column of another model fails the form's model bound, even when its value has the right type.

## What the compiler catches

This version keeps the form's signature but gives the toggle the product's name.

::include[../../../rust/examples/shop/tests/compile_fail/concepts/type_safety/compiler_catches.rs#concepts/type-safety/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `String`
```

Use `Product::featured` for the toggle, or edit `Product::name` with `TextInput` from `halogen::form`. A setter bounds its column too, and a numeric minimum on a string gives:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

A resource's hooks are the methods of its `impl halogen::ResourceHooks`, so the compiler checks their names and signatures against the trait. This `OrderResource` takes the order number for its title, form and table. Its last method is meant to run before a save.

::include[../../../rust/examples/shop/tests/compile_fail/concepts/type_safety/compiler_catches_2.rs#concepts/type-safety/5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

```text
error[E0407]: method `before_safe` is not a member of trait `halogen::ResourceHooks`
```

Rename it `before_save`, which the compiler suggests, with the [hook's signature](../../resources/lifecycle-hooks.md). A hook that the trait doesn't have can't compile, so none sits in the `impl` without ever running.

The macro checks the policy's `view_any`, `create`, `update` and `delete`. A View page with an ability of its own adds `view`, and soft deletes add `restore` and `force_delete`. An action carries its resource's type too, so an order's action on products is a [compiler error](../reference/compile-errors.md).

## What the boot check catches

Two valid resources can choose one slug. A relationship field can name a valid model whose resource the panel never registers. The boot check reads the declarations together and reports the conflicts before the panel serves a request.

It also checks that Create can supply every required value. A string input of the right type can still leave the SKU optional:

```text
the panel at `/admin` can't boot:
- ProductResource: a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

When the user enters the SKU, keep the field visible and enabled on Create and require a value. When the application supplies it, give a default or fill it on the server. Change the model only when the database allows the omission.

The [boot report](../reference/boot-errors.md) covers labels, reserved paths, cycles of expressions, the renderer's compatibility and tenant ownership too. The installer writes a test that imports Laravel Rust's testing prelude and hands the admin panel to Halogen's assertion.

::include[../../../rust/examples/shop/tests/panel_boots.rs#concepts/type-safety/8]{meta='title="tests/panel_boots.rs"'}

The application's context lets the assertion check configuration such as plugins' sections and assets. Run `halogen:doctor` after the migrations to check the connected database and the deployment's settings.

## What a request checks

A panel that boots leaves the decisions that depend on live data. Test them with requests through the registered panel.

| What the request supplies | What can happen |
|---|---|
| Route key and tenant | A record out of reach is a `404`. |
| Acting user | The policy refuses a page, or a save with its message. |
| Field values | Type and validation errors keep the write out. |
| Protected fields | The server drops the changes the user may not make. |
| Record version | A stale save answers the conflict and writes nothing. |
| List query | Only the declared sorts, filters and searches apply. |

A page holds up to 100 records by default, and a selection up to 1,000. A table offers larger pages within its `max_selectable_records`. A bounded result can still need an expensive query, so [measure the work](../../test-and-deploy/performance.md#where-the-time-goes) on representative data.

## Why it works this way

A Filament field names its binding with a string. Rust's column type lets the builder refuse an incompatible control where you declare it, at the cost of compile time and, for a nested builder, a diagnostic that can name several generic types.

The panel's registration checks relationships across files. Requests catch a changed role or an edit that arrived after another save. In Go, the panel checks some of Rust's bounds at registration from its own model metadata.

Keep a test at each level. A boot test proves that the form supplies the SKU. Only a request as a member of staff shows that the policy protects the catalog.

## See also

- **Reference** [Resource boot errors](../reference/boot-errors.md)
- **How-to** [Validate input](../../forms/validation.md)
- **How-to** [Inspect deployment configuration](../../test-and-deploy/doctor.md)
- **Testing** [Test authorization](../../test-and-deploy/test-resources.md#authorization)
