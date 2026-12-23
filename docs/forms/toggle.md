---
title: Toggle
description: Let your team turn a setting on or off with a switch.
type: reference
related:
  - forms/checkbox
  - forms/toggle-buttons
  - forms/fields
  - forms/validation
filament: Toggle
api:
  rust: halogen::form::Toggle
  go: halogenhq.dev/halogen/form.Toggle
---

## Introduction

A toggle is a switch that your team turns on or off. You may add one by passing a boolean column to :rust[`Toggle::new`]:go[`form.NewToggle`]:php[`Toggle::make`]:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/1]{meta='title="src/admin/resources/products.rs" preview="A Featured switch that is on, with a line about the store’s home page under its label."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/1]{meta='title="app/Admin/ProductResource.php"'}

The field saves `true` while the switch is on and `false` while it is off.

People expect a switch to take effect as soon as they move it. Use one where that is true: in a form that [saves by itself](drafts-and-autosave.md), in a [toggle column](../tables/editable-columns.md#toggle-column), or where it shows or hides other fields. In a form with a **Save** button, use a [checkbox](checkbox.md). If you would like to show both answers in words, use [toggle buttons](toggle-buttons.md#boolean-options).

Like every field, a toggle also has methods such as :rust[`label`]:go[`Label`]:php[`label`] and :rust[`helper_text`]:go[`HelperText`]:php[`helperText`]. You may read about them on the [fields page](fields.md).

## Turning the switch on in advance

By default, the switch starts off on the create page. You may start with it on using the :rust[`default`]:go[`Default`]:php[`default`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/3]{meta='title="src/admin/resources/products.rs" preview="A Featured switch that is on."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/3]{meta='title="app/Admin/ProductResource.php"'}

If the answer depends on who is creating the record, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. In this example, the products that an admin creates start as featured:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/4]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/4]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/4]{meta='title="app/Admin/ProductResource.php"'}

A default is only used when creating a record. It never changes a record that already exists.

## Adding icons

You may show an icon inside the switch using the :rust[`on_icon`]:go[`OnIcon`]:php[`onIcon`] and :rust[`off_icon`]:go[`OffIcon`]:php[`offIcon`] methods. Halogen changes the icon when the switch moves:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/5]{meta='title="src/admin/resources/products.rs" preview="A Featured switch that is on, with a star inside it."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/5]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/5]{meta='title="app/Admin/ProductResource.php"'}

## Changing the colors

By default, the switch uses your panel's primary color while it is on and gray while it is off. You may choose other colors using the :rust[`on_color`]:go[`OnColor`]:php[`onColor`] and :rust[`off_color`]:go[`OffColor`]:php[`offColor`] methods:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/6]{meta='title="src/admin/resources/products.rs" preview="A Featured switch that is on, in green."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/6]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/6]{meta='title="app/Admin/ProductResource.php"'}

## Placing the label above the switch

By default, the label sits beside the switch. If the other fields in the row have their labels above, you may line them up using the :rust[`without_inline`]:go[`WithoutInline`]:php[`withoutInline`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/7]{meta='title="src/admin/resources/products.rs" preview="A Featured label above a switch that is on."'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/7]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/7]{meta='title="app/Admin/ProductResource.php"'}

## Requiring the switch to be on

If the form should only go through with the switch on, use the :rust[`accepted`]:go[`Accepted`]:php[`accepted`] method. In this example, the gift desk requires every order to be gift-wrapped:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/accepted]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/accepted]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/accepted]{meta='title="app/Admin/OrderResource.php"'}

Halogen checks this on the server when the form is submitted. If the switch is off, an error appears below it.

:::warning
The :rust[`required`]:go[`Required`]:php[`required`] method doesn't do this. A switch that is off still sends `false`, which counts as a value.
:::

### Requiring the switch to be off

You may ask for the opposite using the :rust[`declined`]:go[`Declined`]:php[`declined`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/toggle/mod.rs#forms/toggle/declined]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/toggle/admin/products.go#forms/toggle/declined]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/toggle.php#forms/toggle/declined]{meta='title="app/Admin/ProductResource.php"'}

A toggle can't be both accepted and declined. If you call both methods, the panel doesn't start.

## Available methods

This table lists every method on this page. A toggle also has the [methods that all fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Starting state | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Turn the switch on in advance on the create page. |
| Icons | `on_icon`, `off_icon` | `OnIcon`, `OffIcon` | `onIcon`, `offIcon` | Show an icon for each state. |
| Colors | `on_color`, `off_color` | `OnColor`, `OffColor` | `onColor`, `offColor` | Color each state. |
| Label position | `without_inline` | `WithoutInline` | `withoutInline` | Put the label above the switch. |
| Agreement | `accepted` | `Accepted` | `accepted` | Require the switch to be on. |
| Refusal | `declined` | `Declined` | `declined` | Require the switch to be off. |
