---
title: Hidden
description: Carry a value through a form without showing a control, or let the server set it when creating the record.
type: reference
related:
  - forms/fields
  - forms/conditional-fields
  - users/authorization
filament: Hidden
api:
  rust: halogen::form::Hidden
  go: halogenhq.dev/halogen/form.Hidden
---

## Introduction

A hidden field holds a value without showing an input. In this example, customers collect the orders that the shop takes at the counter. Each order starts with that shipping method, which you set using :rust[`default`]:go[`Default`]:php[`default`]:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/resource.go#forms/field-basics/hidden-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Hidden/OrderResource.php#forms/field-basics/hidden-3]{meta='title="app/Admin/OrderResource.php"'}

If a request leaves out the field when it creates an order, Halogen uses the default. On the edit page, the field holds the shipping method of the order.

:::warning
The browser sends a hidden field like any other, so the user may change its value. If only some users may change it, use [field authorization](../users/authorization.md). If nobody may, [set the value on the server](#setting-a-value-on-the-server).
:::

## Keeping a value for another field

Sometimes another field fills in the value. For example, a [file upload](file-upload.md#keeping-file-names) may keep the original name of a file in a second column. That column needs a field in the form, and your team doesn't need to see it:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/hidden.php#forms/field-basics/hidden-2]{meta='title="app/Admin/ProductResource.php"'}

## Setting a value on the server

Suppose you want to record who took an order by phone. :rust[Pass a function that returns the signed-in user's ID to `Hidden::fill_on_create`:]:go[Pass a function that returns the signed-in user's ID to `FillOnCreateFunc`:]:php[You don't need a field for this. Set the value in your resource's `mutateBeforeCreate` method:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/app/Admin/OrderResource.php#forms/field-basics/hidden-1]{meta='title="app/Admin/OrderResource.php"'}

:::rust
This field isn't part of the page. When someone creates an order, Halogen saves the value that your function returns, whatever the request sends. An edit doesn't change it.
:::

:::go
This field isn't part of the page. When someone creates an order, Halogen saves the value that your function returns, whatever the request sends. An edit doesn't change it.
:::

:::php
The value isn't part of the page, so nobody can change it. An edit doesn't change it either. You may read more about [preparing a new record](../resources/lifecycle-hooks.md).
:::

## Calculating a default

If you only need a starting value, you may calculate a [default](fields.md#setting-a-default) using :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. In this example, the notes of a phone order start with the name of the person who takes the call:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/hidden/notes]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/hidden/notes]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/hidden.php#forms/hidden/notes]{meta='title="app/Admin/OrderResource.php"'}

:::rust
A field may have a default or a value that the server sets, but not both.
:::

:::go
A field may have a default or a value that the server sets, but not both.
:::

## Available methods

A hidden field also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `Hidden::new` | `NewHidden` | `Hidden::make` | Carry a column's value without showing an input. |
| Suggested value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Start with a fixed or calculated value on creation. |
| Server value | `Hidden::fill_on_create` | `FillOnCreateFunc` |  | Set the value on the server once, when creating the record. |
