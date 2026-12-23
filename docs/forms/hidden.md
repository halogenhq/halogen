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

A hidden field holds a value without showing an input. For example, the shop takes orders at the counter for collection. You may use :rust[`Hidden::new`]:go[`form.NewHidden`]:php[`Hidden::make`] with :rust[`default`]:go[`Default`]:php[`default`] to start each order with that shipping method:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/hidden.php#forms/field-basics/hidden-3]{meta='title="app/Admin/OrderResource.php"'}

If the request omits the field when creating an order, Halogen uses the default. When editing an order, the form starts with the shipping method on the record.

:::warning
The browser submits a hidden field like any other field. The user may change its value. If only certain users may change it, use [field authorization](../users/authorization.md).
:::

## Keeping a value for another field

Sometimes another field supplies the value. For example, a [file upload](file-upload.md) may keep the original filename of a product manual in a separate column. You may give that column a hidden field:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/hidden.php#forms/field-basics/hidden-2]{meta='title="app/Admin/ProductResource.php"'}

## Setting a value on the server

Suppose you want to record who took an order by phone. :rust[Use `Hidden::fill_on_create` to have the server supply the signed-in user's ID:]:go[Use `FillOnCreateFunc` to have the server supply the signed-in user's ID:]:php[You don't need a field for this. Set the value in your resource's `mutateBeforeCreate` method:]

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/field-basics/hidden-1]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/field-basics/hidden-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/app/Admin/OrderResource.php#forms/field-basics/hidden-1]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Halogen leaves this field out of the page. When it creates the order, it uses the value your function returns regardless of what the user submits. Editing the order leaves that value alone.
:::

:::go
Halogen leaves this field out of the page. When it creates the order, it uses the value your function returns regardless of what the user submits. Editing the order leaves that value alone.
:::

:::php
The browser never sees this value, so nobody can change it. Editing the order leaves it alone. You may read more about [preparing a new record](../resources/lifecycle-hooks.md).
:::

## Calculating a default

If you only need a starting value, you may calculate a [default](fields.md#setting-a-default) using :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. For example, the phone order form can start the notes with the name of the person taking the call:

::include[../../rust/examples/shop/docs/forms/src/field_basics/hidden.rs#forms/hidden/notes]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/field-basics/hidden/admin/orders.go#forms/hidden/notes]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/hidden.php#forms/hidden/notes]{meta='title="app/Admin/OrderResource.php"'}

:::rust
Choose either a default or a value supplied on the server for the same field.
:::

:::go
Choose either a default or a value supplied on the server for the same field.
:::

## Available methods

A hidden field also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `Hidden::new` | `NewHidden` | `Hidden::make` | Carry a column's value without showing an input. |
| Suggested value | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Start with a fixed or calculated value on creation. |
| Server value | `Hidden::fill_on_create` | `FillOnCreateFunc` |  | Set the value on the server once, when creating the record. |
