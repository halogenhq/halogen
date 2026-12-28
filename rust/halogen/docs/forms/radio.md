# Radio

Let your team choose one option from a short list that is always in view.

## Introduction

A radio shows every option at once and lets your team choose one. You may pass the options to the `options` method:

```rs title="src/admin/resources/orders.rs" preview="A Shipping method radio offering Standard, free over $50, and Express, $12, which is chosen."
use halogen::form::{Form, Radio};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy, ShippingMethod};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([Radio::new(Order::shipping_method).options([
            (ShippingMethod::Standard, "Standard, free over $50"),
            (ShippingMethod::Express, "Express, $12"),
        ])])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

Each option has a value and a label. Your team sees the label, and only the value is saved. When the form is submitted, the server checks that the value is one of the options.

A radio suits a few options. If you have many, a [select](select.md) takes less space. If your column holds a list, use a [checkbox list](checkbox-list.md).

Once someone has chosen an option, they can change it to another one but can't clear it. If your team should be able to clear the field, use a select or [toggle buttons](toggle-buttons.md).

Like every field, a radio also has methods such as `label` and `required`. You may read about them on the [fields page](fields.md).

## Defining options

### Using an enum

If your column is an enum, you don't need to write the labels again. The `enum_options` method offers every variant with its label:

```rs title="src/admin/resources/orders.rs" preview="A Shipping method radio offering Standard, Express, which is chosen, and Pickup."
Radio::new(Order::shipping_method).enum_options(),
```

The options appear in the order of the variants in your enum. The [enums page](../resources/enums.md) shows how to write the labels.

### Boolean options

For a boolean column, the `boolean` method offers "Yes" and "No":

```rs title="src/admin/resources/orders.rs" preview="A Gift wrap radio with Yes, which is chosen, and No in one row."
Radio::new(Order::gift_wrap)
    .boolean()
    .label("Gift wrap")
    .inline(),
```

For other words, such as "Open" and "Closed", pass `true` and `false` to the `options` method with your own labels.

## Setting a default option

You may choose an option in advance on the create page using the `default` method:

```rs title="src/admin/resources/orders.rs" preview="A Shipping method radio with Standard chosen, above Express and Pickup."
Radio::new(Order::shipping_method)
    .enum_options()
    .default(ShippingMethod::Standard),
```

If the default depends on who is creating the record, pass a function to `default_with`. In this example, staff start with Pickup and admins start with Standard:

```rs title="src/admin/resources/orders.rs"
// The staff take phone orders at the counter, where most customers collect
// them.
Radio::new(Order::shipping_method)
    .enum_options()
    .default_with(async |user: &User| {
        Ok(if user.is_admin() {
            ShippingMethod::Standard
        } else {
            ShippingMethod::Pickup
        })
    }),
```

A default never changes a record that already exists.

## Adding descriptions

If a label isn't enough, you may show a line of text under each option using the `descriptions` method:

```rs title="src/admin/resources/orders.rs" preview="A Shipping method radio with a description under each option, and Express chosen."
Radio::new(Order::shipping_method)
    .enum_options()
    .descriptions(ShippingMethod::descriptions()),
```

You may leave out the options that need no explanation.

## Drawing the options as cards

If a choice matters, you may give each option a card of its own using the `cards` method. The `enum_icons` method adds an icon to each card:

```rs title="src/admin/resources/orders.rs" preview="Standard, Express and Pickup as cards, each with an icon and a description, and Express chosen."
Radio::new(Order::shipping_method)
    .enum_options()
    .descriptions(ShippingMethod::descriptions())
    .cards()
    .enum_icons(),
```

A click anywhere on a card chooses its option. The cards are stacked, and you may put them in [columns](#showing-the-options-in-columns) too.

The [enums page](../resources/enums.md#choosing-the-icons) shows how to give each variant an icon. If your options aren't an enum, pass pairs to the `icons` method instead, such as `[("standard", Icon::Truck)]`. An icon needs `cards`, so the panel refuses to start if you leave it out.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `disabled_options_with` method. In this example, nobody can collect an order while the counter is closed:

```rs title="src/admin/resources/orders.rs" preview="A Shipping method radio with Express chosen and Pickup faded, since it is disabled."
// The counter is closed while the shop moves, so no order is collected.
Radio::new(Order::shipping_method)
    .enum_options()
    .disabled_options_with(|method: &str| method == "pickup"),
```

The server refuses a disabled option too.

Your function receives each value as text. It doesn't receive the user or the request, so it should always give the same answer for the same value.

## Arranging the options

### Showing the options in a row

By default, the options are stacked. You may put them beside each other using the `inline` method:

```rs title="src/admin/resources/orders.rs" preview="Standard, Express and Pickup beside each other, with Express chosen."
Radio::new(Order::shipping_method).enum_options().inline(),
```

### Showing the options in columns

For a longer list, you may split the options into columns using the `columns` method:

```rs title="src/admin/resources/orders.rs" preview="Five statuses in two columns that fill row by row, with Shipped chosen."
Radio::new(Order::status).enum_options().columns(2),
```

If the form is too narrow, the radio shows fewer columns. To choose the number for each width yourself, pass a `Responsive` value, as you may for a [checkbox list](checkbox-list.md#responsive-columns). An inline radio ignores its columns.

### Filling the columns from top to bottom

By default, the options fill each row before the next. You may fill the first column before the second using the `grid_direction` method:

```rs title="src/admin/resources/orders.rs" preview="Five statuses in two columns that fill from top to bottom, with Shipped chosen."
Radio::new(Order::status)
    .enum_options()
    .columns(2)
    .grid_direction(GridDirection::Column),
```

## Available methods

A radio also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options`, `enum_options` | Supply value and label pairs or enum choices. |
| Yes and no | `boolean` | Offer both states of a boolean. |
| Starting option | `default`, `default_with` | Choose an option in advance on the create page. |
| Details | `descriptions` | Explain each option under its label. |
| Cards | `cards` | Draw each option as a card. |
| Icons | `icons`, `enum_icons` | Show an icon on each card. |
| Unavailable choices | `disabled_options_with` | Show options that nobody can choose or save. |
| Row | `inline` | Put the options beside each other. |
| Columns | `columns` | Split the options into columns. |
| Fill direction | `grid_direction` | Fill the columns across or down. |
