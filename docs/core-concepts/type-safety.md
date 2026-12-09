---
title: What the compiler and the boot check catch
description: The three layers of checks in a Halogen panel, the compiler, the boot check and the request, with the messages each one gives.
type: concept
related:
  - reference/boot-errors
  - testing/smoke-tests
  - core-concepts/authorization
  - production/doctor
prerequisites:
  - core-concepts
---

A panel has three chances to catch a mistake before it reaches a user: when it compiles, when it boots and when a request runs. Halogen moves each check to the earliest of them that can see it. This page shows what each layer catches, with the messages it gives, so you know where to look when one fires.

## Columns are typed

Every model that a panel shows calls `halogen::columns!(Product);` once, beside its definition in `src/models/product.rs`. From then on, `Product::name` is a typed column: it knows its model, `Product`, and its value's type, `String`. Every builder takes columns, never strings, and its bounds say which columns it accepts:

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

`TextInput::new(Product::stock)` binds to an `i32`, so it offers `min_value` with an integer. `Toggle` takes only a `bool` column.

## What the compiler catches

**A component over the wrong column.** A toggle over a text column doesn't compile:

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
 --> src/admin/resources/products.rs:7:34
  |
7 |     form.components((Toggle::new(Product::name),))
  |                      ----------- ^^^^^^^^^^^^^ this column isn't `bool`
  |                      |
  |                      required by a bound introduced by this call
  |
  = help: the trait `halogen::Boolean` is not implemented for `String`
  = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

**An option that makes no sense for the column.** `min_value` bounds a number, so it isn't there on a text column. `TextInput::new(Product::name).min_value(0)` fails with:

```text
error[E0277]: a number modifier or constraint can't apply to a column of type `String`
  = note: `min_value`, `max_value`, `step` and `NumberConstraint::new` take an integer, `f32`, `f64` or `Decimal` column, or an `Option` of one; `numeric()` and `integer()` check that text reads as a number
```

**A misspelled column.** `Product::nmae` is an unknown associated constant, and rustc suggests `name`. A misspelling gives one error, at the misspelled name, not one per place the macro uses the column.

**A component of another model.** A `Form<Order>` takes `Order`'s columns. A field over `Customer::name` in it "isn't a component of a `Form<Order>`", and the error points at that field.

**A misspelled hook.** `#[halogen::resource]` knows the functions a resource may declare, so a typo is an error rather than a hook that never runs:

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
  --> src/admin/resources/orders.rs:21:8
   |
21 |     fn before_safe(_order: &Order, _user: &User) -> laravel::Result<()> {
   |        ^^^^^^^^^^^
```

**An incomplete policy.** A resource calls its policy's methods by name, so a policy without one of them fails to build and names what it needs:

```text
error[E0277]: `CustomerPolicy` lacks a method that `#[halogen::resource]` authorizes with
  --> src/admin/resources/customers.rs:7:14
   |
 7 |     policy = CustomerPolicy,
   |              ^^^^^^^^^^^^^^ this policy needs `view_any`, `create`, `update` and `delete`
   |
   = note: a resource's policy has `pub fn view_any(user: &User)`, `pub fn create(user: &User)`, `pub fn update(user: &User, record: &Post)` and `pub fn delete(user: &User, record: &Post)`, and with `view = true`, `pub fn view(user: &User, record: &Post)`
   = note: a resource with `soft_deletes` also has `pub fn restore(user: &User, record: &Post)` and `pub fn force_delete(user: &User, record: &Post)`
   = note: each returns `bool`, `Access`, or a `laravel::Result` of either, and may be `async`
```

Here `CustomerPolicy` had no `view_any`. The compiler reports the one error, however many places the resource authorizes with the missing method.

**An action of another resource.** Actions are types, and `MarkAsShipped` implements `Action<OrderResource>`. Running it on products in a test, `call_action::<ProductResource, MarkAsShipped>(..)`, is "`MarkAsShipped` isn't an action of `ProductResource`".

The messages name Halogen's concepts, not the macro's internals. When a resource's impl is rejected, the macro still emits the resource's struct and items, so the rest of your code keeps type checking and you see the one error that matters.

## What the boot check catches

Some mistakes are well-typed Rust and still a broken panel: two resources with one slug, a form that a create can't save, a relationship select over a model the panel can't scope. The panel checks these when the application boots, and refuses to serve until they are fixed. It lists every problem it finds at once:

```text
the panel at `/admin` can't boot:
- ProductResource: a create could leave out `sku`, whose column the model requires: show the field on create, with no condition that hides or disables it, and make it `required()` or `required_on(Operation::Create)`, give it a `default(..)`, set it with `Hidden::fill_on_create`, or make the column an `Option` or `#[default]`
```

Here the products form had `TextInput::new(Product::sku)` without `required()`. `sku` is a `String` with no default, so a create that left it empty would fail in the database. The boot check reports it before any user can.

Among what it checks:

- slugs that collide with each other or with the panel's own paths, and empty labels;
- a relationship whose related model has no resource in the panel to scope and authorize its records;
- a field that its resource can't save, a required column a create could leave empty, an invalid `regex`, conditions that read each other in a cycle;
- a renderer missing, or built for another schema version, and asset modules written for another renderer;
- in a panel with tenants, a resource that doesn't say whose its records are;
- features whose dependencies are missing, such as an import on a panel without database notifications.

[Boot checks and errors](../reference/boot-errors.md) lists each check with its message and fix. You don't have to start the server to run it: `halogen:install` writes a `panel_boots` test that runs the same checks under `cargo test`.

```rust,no_run,test_harness {title="tests/panel_boots.rs"}
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

The boot check reads code. What depends on the database and the environment, such as a unique field whose column has no unique index, is the job of [`halogen:doctor`](../production/doctor.md), which you run against a release before it ships.

## What only a request can tell

The last layer is the request, where Halogen fails closed:

- **Input is decoded by column type.** A value that doesn't decode as the column's type is a validation error on its field, never a write.
- **Policies and scopes run on every request.** A record outside the scope is a `404`; a refused write returns to the form with the policy's message.
- **Conditions run again.** A field hidden by `visible_when` in the browser is hidden on the server too, and a value sent for it is ignored.
- **Caps bound the work.** A page holds at most 100 records, a selection runs on at most 1,000, and a search is at most 1,000 characters, so no crafted request ties up the server.

## Why typed columns

Filament names columns by string: `TextInput::make('title')`. A typo there, or a column renamed in a migration, shows up as a blank field or an exception when someone opens the page. Halogen's builders take `Product::name`, which the compiler resolves. Renaming a column in the model makes every place that names it fail to compile, and the compiler lists them.

Types also carry meaning. A `Decimal` column keeps its exact digits from the input to the database, a `bool` column takes a toggle, and an `Option` column is what lets a field be left empty. Options that don't apply aren't there to be misused.

The trade-offs are real. A model needs its `halogen::columns!` line. A form or a table takes at most 32 components in one tuple, and a longer list calls `.components(..)` or `.columns(..)` again. Rust's compile times apply to your panel, and a macro-heavy crate takes longer to build than a PHP file takes to save. In exchange, the mistakes on this page never reach a user.

## See also

- Reference: [Boot checks and errors](../reference/boot-errors.md)
- How-to: [Smoke-test every resource](../testing/smoke-tests.md)
- How-to: [Validate input](../forms/validation.md)
- How-to: [Check a release with `halogen:doctor`](../production/doctor.md)
