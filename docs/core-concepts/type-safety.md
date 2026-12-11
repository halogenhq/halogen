---
title: What the compiler and the boot check catch
description: What typed columns reject at compilation, what panel boot verifies, and which checks require a live request.
type: concept
related:
  - reference/boot-errors
  - testing/smoke-tests
  - core-concepts/authorization
  - production/doctor
prerequisites:
  - core-concepts
---

Halogen checks declarations at compilation, their combinations at boot, and live values and access during requests. Each layer handles what the layer before it can't know. Which layer rejected a panel tells you whether to fix its Rust types, its configuration or the request itself.

## Columns are typed

Laravel for Rust's `#[model]` attribute gives `Product` a column constant for each field. `Product::name` carries both its model and its value type, `String`. Halogen's builders take those columns as they are, for every model, and use their types to restrict their inputs and options:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::sku).required().max_length(32),
        TextInput::new(Product::stock).min_value(0).suffix("units"),
        Toggle::new(Product::featured),
    ))
}
# fn main() {}
```

Here `stock` is an integer column, so `min_value(0)` sets an integer bound. `featured` is a boolean column, which `Toggle` accepts. A form's components must also belong to its model.

## What the compiler catches

A component's bounds reject a column it can't represent. Binding a toggle to the product's name fails:

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::name),))
}
# fn main() {}
```

The diagnostic starts with:

```text
error[E0277]: a boolean component can't show a column of type `String`
```

An option can impose a type bound too. Calling `TextInput::new(Product::name).min_value(0)` is rejected with:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

Column names resolve as Rust items. A misspelled `Product::nmae` fails at that name, and a field over `Customer::name` in `Form<Order>` fails the form's model bound. Actions have resource types too, so Shop's `MarkAsShipped` can't be called as a product action.

The resource macro knows its hook names, so a misspelled one can't quietly become a function that nothing calls:

```rust,compile_fail,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((TextInput::new(Order::number).required(),))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number),))
    }

    fn before_safe(_order: &Order, _user: &User) -> laravel::Result<()> {
        Ok(())
    }
}
# fn main() {}
```

Its diagnostic names the hook you meant:

```text
error: `before_safe` isn't a function that the resource reads: did you mean `before_save`?
```

A policy without a method that the resource needs fails to build too. The diagnostic names the abilities it needs: `view_any`, `create`, `update` and `delete`, with `view` when the resource enables it, and `restore` and `force_delete` for soft deletes. The macro's diagnostics point at the declaration to fix, not at each call site that it generates.

## What the boot check catches

Well-typed declarations can still make an invalid panel. Two resources can choose the same slug, a relationship can lack the resource that scopes its choices, or a form can leave out a value that a create must supply. Boot gathers these problems and refuses to serve the panel.

For example, an SKU field that isn't required can leave a non-nullable column without a value:

```text
the panel at `/admin` can't boot:
- ProductResource: a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

The check also covers empty labels, reserved paths, fields the resource can't save, invalid regular expressions, fields whose expressions read one another in a cycle, renderer compatibility, tenant ownership, and features that depend on others, such as imports on database notifications. [Boot checks and errors](../reference/boot-errors.md) gives the messages and their fixes.

The generated boot test runs those checks without starting a server:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

Boot checks declarations. Checks of the database and the environment, such as whether a unique field has a unique index, belong to [`halogen:doctor`](../production/doctor.md).

## What only a request can tell

A panel that compiles and boots must still handle input and permissions that change while it runs:

| Check | Result of a failure |
|---|---|
| Decode a field as its column's type and validate its rules | A field error, and no write |
| Find the record inside the scope | `404` for a record outside it |
| Authorize the operation | A denied page, or a write returned with feedback |
| Evaluate the fields' expressions and field authorization | Hidden or unauthorized input is ignored |
| Bound list and selection input | At most 100 records per page, 1,000 per selection and 1,000 search characters |

These caps bound particular operations; they don't replace indexes, query design or rate limits. [Authorization](authorization.md) explains the access checks, and [Validate input](../forms/validation.md) covers the request's rules.

## Why it works this way

A typed column makes its model and value type available where the builder uses it. Renaming a model's column shows its callers at compile time, and a numeric constraint can't target a text column by accident. Filament's string-based column declarations leave those checks until the application runs.

The columns are the framework's own. Halogen reads them through traits that it implements for every Laravel for Rust model, so a model declares nothing for the panel beyond its `#[model]` struct.

Boot handles the combinations that the type system doesn't describe, and requests handle the database's state, the user and the submitted values. Keeping those layers apart means no compile-time check has to predict who will have access at runtime.

The trade-off is more work during a Rust build. Component tuples hold up to 32 entries; a longer form or table calls `.components(..)` or `.columns(..)` again.

## See also

- Reference: [Boot checks and errors](../reference/boot-errors.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Validate input](../forms/validation.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
