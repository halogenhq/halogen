# Error Messages

Read the report of a panel that doesn't start, and the errors you see while you write its code.

## Introduction

Halogen checks your panel before anyone opens it. If something can't work, a message names the part and what is wrong with it. This page shows how to read these messages.

Suppose the form of an order lets your team choose a customer. Halogen checks this field at three moments:

- **When you compile.** The compiler knows the type of the column, so it refuses a switch for a text column.
- **When the application starts.** Halogen knows every resource of the panel, so it tells you if none manages the customers.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.

The last check has no message. If a field is missing for one user, look at [who may see it](../users/authorization.md#field-authorization), and [test the form](../testing/resources.md#testing-permissions) as that user.

## Reading the report

If the panel can't start, you get every problem at once. Each line describes one problem, and most end with what to do about it:

```text
the panel at `/admin` can't boot:
- src/admin/resources/orders.rs:31: OrderResource can't sort by `note`: a cursor-paginated table can't sort by a column that holds NULL. Remove `sortable()` or `cursor_paginate()`
- OrderResource and PurchaseResource share the slug `orders`, so only the first would be reachable: give each its own
```

A line starts with the file and the line number to change, which is that of a field, a column, an entry or a menu item. Any other problem of a resource has the line of its `#[halogen::resource]`. A problem of the panel itself, or of several parts together, has no line number.

Fix them all, then start the application again.

The installer writes a test that starts the panel. It shows you the same report before you deploy:

```rs title="tests/admin/panel_boots.rs"
use laravel::testing::prelude::*;

#[laravel::test]
fn panel_boots(_app: Application) {
    halogen::testing::assert_panel_boots(&app::admin::panel());
}
```

## Compile errors

The compiler catches a field that doesn't fit its column. Here, a switch needs a yes or no, but a product's name is text:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::form::{Form, Toggle};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components([Toggle::new(Product::name)])
}
```

```text
error[E0277]: a boolean component can't show a column of type `String`
```

Use `TextInput::new(Product::name)` for the name, or give the switch a column that holds a `bool`. The same is true for `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean`.

Some errors are in the compiler's own words, so they don't say what to do. The names of your code stand where the table has `…`:

| Message | What to do |
|---|---|
| `Draft: laravel::model::Model` … `is not satisfied` | Add `#[model]` to the type, or choose one that has it. |
| `lacks a method` … `authorizes with` | Add the missing method to the policy. It needs `view_any`, `create`, `update` and `delete`, and also `restore` and `force_delete` with soft deletes, and `reorder` for a table that your team can reorder. Without `view`, Halogen asks `update`. The note under the error shows [their arguments](../users/policies.md). |
| `isn't an action` | Implement `halogen::Action` for the type. |
| `type mismatch resolving` … `Model ==` | The action's `type Model` is another model than the resource's. Add it to a resource of its own model. |
| `type mismatch resolving` … `User ==` | The action's `type User` is another type than the panel's user. |
| `isn't a column of` | Use a column of the resource's own model. For a related record, use `TextColumn::relationship(Product::category, Category::name)`. |
| `a resource's slug is one path segment` | Remove the slash, as in `slug = "blog-posts"`. |
