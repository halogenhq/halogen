---
title: Types, boot checks and request checks
description: Locate configuration failures in the compiler, panel boot or request handling, with examples of each boundary.
type: explanation
related:
  - reference/boot-errors
  - testing/smoke-tests
  - concepts/authorization
  - deployment/doctor
prerequisites:
  - concepts
---

When a product form fails, start with the information the check needs. Rust knows the type of the stock column. Panel boot knows which resources you registered. Only a request can tell you whether a particular user may save this product with these values.

## Typed columns

Laravel for Rust's `#[model]` gives each stored field a typed column. The column identifies both its model and its value type. A `Form<Product>` can use that information throughout the component tuple.

::include[../../../rust/examples/shop/src/docs/concepts/type_safety.rs#concepts/type-safety/1]{meta='title="src/admin/resources/products.rs"'}

The first `TextInput` limits an SKU to 32 characters. The second takes a numeric minimum and displays **units** beside the stock. The toggle edits the boolean `featured` flag.

If you rename a field, Rust points to callers that use the old column. A column from another model also fails the form's model bound, even if its value has the right type.

## What the compiler catches

This version keeps the same form signature but gives the toggle a product name.

::include[../../../rust/examples/shop/tests/compile_fail/concepts/type_safety/compiler_catches.rs#concepts/type-safety/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a boolean component can't show a column of type `String`
```

Use `Product::featured` for the toggle. To edit `Product::name`, import `TextInput` from `halogen::form`. The setter can impose a bound too. Applying a numeric minimum to a string gives this diagnostic.

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

The resource macro also checks method names. This `OrderResource` uses the order number for its title, form and table. The last method is intended to run before a save.

::include[../../../rust/examples/shop/tests/compile_fail/concepts/type_safety/compiler_catches_2.rs#concepts/type-safety/5]{lang="rust,compile_fail" meta='title="src/admin/resources/orders.rs"'}

```text
error: `before_safe` isn't a function that the resource reads: did you mean `before_save`?
```

Rename the method to `before_save` and use the [hook signature](../resources/lifecycle-hooks.md) for the operation. Rejecting an unknown method prevents an apparent hook from compiling without ever running.

The macro checks the policy's `view_any`, `create`, `update` and `delete` methods. Independent View authorization adds `view`. Soft deletes require `restore` and `force_delete`. Actions carry their resource type too, so registering an order action on products gives a [compiler error](../reference/compile-errors.md).

## What the boot check catches

Two valid resource declarations can choose the same slug. A relationship field can name a valid model whose resource the panel never registers. Boot checks the declarations together and reports the conflicts before the panel serves requests.

Boot also checks whether Create can supply every required value. For example, a string input can have the right type but leave the SKU optional.

```text
the panel at `/admin` can't boot:
- ProductResource: a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

If the user must enter the SKU, keep it visible and enabled on Create and require a value. Use a default or server fill when the application supplies it. Change the model only if the database permits the omission.

The [boot report](../reference/boot-errors.md) also covers labels, reserved paths, expression cycles, renderer compatibility and tenant ownership. The installer writes a test that imports Laravel for Rust's testing prelude and passes the configured admin panel to Halogen's assertion.

::include[../../../rust/examples/shop/tests/panel_boots.rs#concepts/type-safety/8]{meta='title="tests/panel_boots.rs"'}

The application context lets the assertion check configuration such as plugin sections and assets. Run `halogen:doctor` after migrations to check the connected database and deployment settings.

## What a request checks

A successful boot leaves decisions that depend on live data. Test them by sending requests through the registered panel.

| What the request supplies | What can happen |
|---|---|
| Route key and tenant | An unreachable record gives `404`. |
| Acting user | The policy can refuse a page or return a denial message on save. |
| Field values | Type and validation errors prevent persistence. |
| Protected fields | The server excludes unauthorized changes. |
| Record version | A stale save returns conflict details and leaves storage intact. |
| List query | Only declared sorts, filters and searches participate. |

Default page sizes go up to 100. The selection limit defaults to 1,000. You can offer larger pages within the table's `max_selectable_records`. A bounded result can still require an expensive query. [Measure the work](performance.md) on representative data.

## Why it works this way

A Filament field name identifies a binding by string. Rust's column type lets the builder reject an incompatible control where you declare it. The trade-off is compilation time and, for a nested builder, a diagnostic that may mention several generic types.

Panel registration can check relationships that span files. Requests can catch a changed role or an edit that arrived after another save. The Go edition checks some Rust bounds at registration using its own model metadata.

Keep tests at each relevant level. A boot test can prove the form supplies the SKU. Only a request as a staff member can show whether the policy protects the catalog.

## See also

- **Reference** [Resource boot errors](../reference/boot-errors.md)
- **How-to** [Validate input](../forms/validation.md)
- **How-to** [Inspect deployment configuration](../deployment/doctor.md)
- **Testing** [Test authorization](../testing/authorization.md)
