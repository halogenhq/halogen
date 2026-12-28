# Toggle

Let your team turn a setting on or off with a switch.

## Introduction

A toggle is a switch that your team turns on or off. You may add one by passing a boolean column to `Toggle::new`:

```rs title="src/admin/resources/products.rs" preview="A Featured switch that is on, with a line about the store’s home page under its label."
use halogen::form::{Form, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([Toggle::new(Product::featured)
            .helper_text("Shown on the store's home page.")])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

The field saves `true` while the switch is on and `false` while it is off.

People expect a switch to take effect as soon as they move it. Use one where that is true:

- in a form that [saves by itself](drafts-and-autosave.md)
- in a [toggle column](../tables/editable-columns.md#toggle-column)
- where it shows or hides other fields

In a form with a **Save** button, use a [checkbox](checkbox.md). To show both answers in words, use [toggle buttons](toggle-buttons.md#boolean-options).

Like every field, a toggle also has methods such as `label` and `helper_text`. You may read about them on the [fields page](fields.md).

## Turning the switch on in advance

By default, the switch starts off on the create page. You may turn it on using the `default` method:

```rs title="src/admin/resources/products.rs" preview="A Featured switch that is on."
Toggle::new(Product::featured).default(true),
```

If the answer depends on who is creating the record, pass a function to `default_with`. In this example, the products that an admin creates start as featured:

```rs title="src/admin/resources/products.rs"
// An admin's new product goes on the home page unless they say otherwise.
Toggle::new(Product::featured)
    .default_with(async |user: &User| Ok(user.is_admin())),
```

A default never changes a record that already exists.

## Adding icons

You may show an icon inside the switch using the `on_icon` and `off_icon` methods. The icon changes when the switch moves:

```rs title="src/admin/resources/products.rs" preview="A Featured switch that is on, with a star inside it."
Toggle::new(Product::featured)
    .on_icon(Icon::Star)
    .off_icon(Icon::StarOff),
```

## Changing the colors

By default, the switch has your panel's primary color while it is on and is gray while it is off. You may choose other colors using the `on_color` and `off_color` methods:

```rs title="src/admin/resources/products.rs" preview="A Featured switch that is on, in green."
Toggle::new(Product::featured)
    .on_color(Color::Success)
    .off_color(Color::Danger),
```

## Placing the label above the switch

By default, the label sits beside the switch. If the other fields in the row have their labels above, you may line them up using the `without_inline` method:

```rs title="src/admin/resources/products.rs" preview="A Featured label above a switch that is on."
Toggle::new(Product::featured).without_inline(),
```

## Requiring the switch to be on

If nobody should save the form with the switch off, use the `accepted` method. In this example, the gift desk requires every order to be gift-wrapped:

```rs title="src/admin/resources/orders.rs"
// The gift desk wraps every order that it takes.
Toggle::new(Order::gift_wrap).accepted(),
```

The server checks the answer when someone submits the form. If the switch is off, an error appears below it.

:::warning
The `required` method doesn't do this. A switch that is off still sends `false`, which counts as a value.
:::

### Requiring the switch to be off

You may ask for the opposite using the `declined` method:

```rs title="src/admin/resources/products.rs"
// A product goes on the home page once its photos are in.
Toggle::new(Product::featured).declined(),
```

If you call both methods on one toggle, the panel doesn't start.

## Available methods

A toggle also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Starting state | `default`, `default_with` | Turn the switch on in advance on the create page. |
| Icons | `on_icon`, `off_icon` | Show an icon for each state. |
| Colors | `on_color`, `off_color` | Color each state. |
| Label position | `without_inline` | Put the label above the switch. |
| Agreement | `accepted` | Require the switch to be on. |
| Refusal | `declined` | Require the switch to be off. |
