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

Halogen checks column compatibility during compilation, declaration combinations at boot and live input during requests. Knowing which layer owns a guarantee helps you fix the declaration or request responsible for a failure.

## Typed columns

`#[model]` gives each stored field a typed column. A builder sees both its model and value type. Stock accepts a numeric bound, while a toggle accepts the boolean featured flag:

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


A form's component tuple preserves those types. Binding another model's column to this form fails its model bound. Renaming a model field also identifies its Rust callers during compilation.

## What the compiler catches

A toggle cannot represent a product name:

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components((Toggle::new(Product::name),))
}
# fn main() {}
```

```text
error[E0277]: a boolean component can't show a column of type `String`
```


Numeric modifiers impose their own bounds:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```


Resource hooks are checked names. A typo such as the following cannot become an unused helper that appears to work:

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

```text
error: `before_safe` isn't a function that the resource reads: did you mean `before_save`?
```


The macro also requires the policy methods used by its capabilities. Ordinary resources need `view_any`, `create`, `update` and `delete`. Separate View authorization and soft deletes add their corresponding methods. Typed actions belong to their resource; a shipping action cannot become a product action by changing a string.

## What the boot check catches

Two valid resource types can still choose the same route. A relationship can refer to a model without a registered resource to scope its choices. Boot gathers invalid combinations before serving requests.

A required create value must have a supply path, such as a required field, a default or an explicit server fill. One diagnostic is:

```text
the panel at `/admin` can't boot:
- ProductResource: a create could leave out `sku`, whose column the model requires: show the field on create, with no expression that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```


Boot also checks labels, reserved paths, expression cycles, renderer compatibility and tenant ownership. The [resource boot reference](../reference/boot-errors.md) explains declaration failures; the other boot references cover panels, fields and extensions.

The installer generates a test that exercises these checks:

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```


Database indexes and deployment configuration belong to `halogen:doctor`. A well-typed declaration doesn't prove that a production migration ran.

## What a request checks

| Input or condition | Failure behaviour |
|---|---|
| Record key and resource scope | `404` for unreachable records |
| User's policy ability | Denied request or write feedback |
| Typed field value and validation rules | Field errors; no write |
| Field authorization | Disallowed values excluded from writing |
| Submitted record version | Conflict feedback instead of overwriting a stale version |
| List query | Only declared sorts, filters and searchable columns participate |

Default page-size choices stop at 100, and the selection limit defaults to 1,000. A configured table can offer larger pages within its `max_selectable_records`. These are bounded query choices, rather than proof that an arbitrary query is inexpensive.

A valid panel can still receive a stale version or encounter revoked access. Tests need those cases as well as a boot assertion.

## Why it works this way

Rust's type system has the column information where a builder uses it. Reusing the framework's columns avoids a parallel list of field names. Filament's string declarations leave this class of error until runtime.

Boot can inspect the registered panel as a whole. Request checks then use the user, database and submitted values that compilation cannot predict. The Go edition preserves these guarantees through its own language mechanisms, including boot checks where Rust uses bounds.

The cost is Rust compilation and diagnostic complexity. A compiler rejection prevents an invalid declaration; it doesn't establish that a business policy allows the right people. Test policy outcomes separately.

## See also

- Reference: [Resource boot errors](../reference/boot-errors.md)
- How-to: [Validate input](../forms/validation.md)
- How-to: [Inspect deployment configuration](../deployment/doctor.md)
- Testing: [Test authorization](../testing/authorization.md)
