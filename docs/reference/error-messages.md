---
title: Error Messages
description: Read the report of a panel that doesn't start, and the errors you see while you write its code.
---

## Introduction

Halogen checks your panel before anyone opens it. If something can't work, a message names the part and what is wrong with it. This page shows how to read these messages.

Suppose the form of an order lets your team choose a customer. Halogen checks this field at three moments:

:::rust
- **When you compile.** The compiler knows the type of the column, so it refuses a switch for a text column.
- **When the application starts.** Halogen knows every resource of the panel, so it tells you if none manages the customers.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.
:::

:::go
- **When you compile.** The compiler knows the type of the column, so it refuses a switch for a text column.
- **When the application starts.** Halogen knows every resource of the panel, so it tells you if none manages the customers.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.
:::

:::php
- **While you write the code.** PHPStan knows the columns of your model, so it refuses `$order->custmer`.
- **When the panel is checked.** Halogen knows every resource of the panel, so it tells you if none manages the customers. This runs in the panel's test, in `halogen:cache` and, while `APP_DEBUG` is on, with each request. The test also compares every resource with its tables, and a request looks there for misspelled columns of the resource it opens.
- **When a request arrives.** Only then is the user known, so Halogen checks which customers they may choose.
:::

The last check has no message. If a resource isn't in the sidebar, its policy refuses :rust[`view_any`]:go[`ViewAny`]:php[`viewAny`] to this user. If a field is missing for one user, look at [who may see it](../users/authorization.md#field-authorization), and [test the form](../testing/resources.md#testing-permissions) as that user.

## Reading the report

If the panel can't start, you get every problem at once. Each line describes one problem, and most end with what to do about it:

:::rust
```text
the panel at `/admin` can't boot:
- src/admin/resources/orders.rs:31: OrderResource can't sort by `note`: a cursor-paginated table can't sort by a column that holds NULL. Remove `sortable()` or `cursor_paginate()`
- OrderResource and PurchaseResource share the slug `orders`, so only the first would be reachable: give each its own
```

A line starts with the file and the line number to change, which is that of a field, a column, an entry or a menu item. Any other problem of a resource has the line of its `#[halogen::resource]`. A problem of the panel itself, or of several parts together, has no line number.

A few mistakes stop the start before the others are checked, such as a select that takes its options from two places. You then see that message alone, with the line of the call.
:::

:::go
```text
laravel: the package *halogen.Panel[shop/models.User]: admin/panel.go:18: halogen: the Storefront navigation item leads nowhere: set its URL or URLFunc
admin/tags.go:16: halogen: the admin panel's Labels resource: its slug "Labels" isn't in kebab case: set one with Slug, such as "labels"
```

`laravel.New` returns this report. A line starts with the file and the line number to change, which is that of a constructor, such as `navigation.NewItem` or `NewResource`. If a function of yours makes the same field for several forms, the line is in that function, and the rest of the message says which resource uses it. A mistake in a setting of the panel gives the line of that setting.
:::

:::php
```text
The panel can't boot:
- App\Admin\ProductResource::form(): [sku] may be left blank, and its column takes no null: make the field `required()`, or give it a `default()`.
- App\Admin\ProductResource::table() asks for the ability [reorder], which App\Policies\ProductPolicy lacks. Add the method.
```

A line starts with the class and the method to change. A few mistakes stop the panel before the others are checked, such as two resources with one address. You then see that message alone.
:::

Fix them all, then :rust[start the application]:go[start the application]:php[run the test] again.

The installer writes a test that :rust[starts]:go[starts]:php[checks] the panel. It shows you the same report before you deploy:

::include[../../rust/examples/shop/tests/admin/panel_boots.rs#reference/boot-errors/2]{meta='title="tests/admin/panel_boots.rs"'}

::include[../../go/examples/shop/docs/reference/boot-errors/tests/panel_test.go#reference/boot-errors/2]{meta='title="tests/panel_test.go"'}

::include[../../php/examples/shop/tests/Samples/AdminPanelTest.php#reference/boot-errors/2]{meta='title="tests/Feature/AdminPanelTest.php"'}

:::go
This test checks everything you declare, with the plugins you added. It doesn't look at your disks, your public files or your environment, and it doesn't run a plugin's `Install`. Those are checked when the whole application starts, so keep a test that opens a page too.
:::

## :rust[Compile errors]:go[Compile errors]:php[Messages of PHPStan] [#compile-errors]

:::rust
The compiler catches a field that doesn't fit its column. Here, a switch needs a yes or no, but a product's name is text:
:::

:::go
The compiler catches a field that doesn't fit its column. Here, the switch fits, because `Featured` is a `bool`:
:::

:::php
PHPStan reads your resources without running them. This needs Larastan, which `halogen:install` offers to install and sets up for you.

| Message | What to do |
|---|---|
| `Access to an undefined property` … `Columns` | Check the spelling of the column. Larastan reads the columns of a table from your migrations, so a column needs one. |
| `extends generic class Halogen\Resource but does not specify its types` | Name the model above the class of your resource, as in `@extends \Halogen\Resource<Product>`. |

PHPStan also refuses a field that doesn't suit the type of its column, such as a toggle on a name. The message starts with `Parameter #1 $column` and ends with the types that the field expects and the one it was given.
:::

::include[../../rust/examples/shop/tests/compile_fail/reference/boot_errors/component_doesnt_fit_column.rs#reference/boot-errors/compile-errors-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#reference/boot-errors/compile-errors-2]{meta='title="admin/products.go"'}

:::rust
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
:::

:::go
If you pass `&p.Name` instead, which is text, you see this:

```text
cannot use &p.Name (value of type *string) as *bool value in argument to form.NewToggle
```

Use `form.NewTextInput(&p.Name)` for the name. Go can't check everything when it compiles. For example, a column of another model and a misspelled `schema.Operation` both compile. You see those in the report when the application starts.
:::
