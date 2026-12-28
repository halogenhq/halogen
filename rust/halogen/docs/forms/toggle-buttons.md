# Toggle Buttons

Show each option as a button that your team can press, with its own color and icon.

## Introduction

Toggle buttons show each option as a button, so your team chooses one with a single press. If your column is an enum, the `enum_options` method offers its variants:

```rs title="src/admin/resources/orders.rs" preview="Five Status buttons, Pending, Processing, Shipped, Delivered and Cancelled, with Shipped chosen."
use halogen::form::{Form, ToggleButtons};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([ToggleButtons::new(Order::status).enum_options()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

The [enums page](../resources/enums.md) shows how to write the labels. If your column isn't an enum, pass value and label pairs to the `options` method instead, such as `[("draft", "Draft"), ("active", "Active")]`.

Only the option's value is saved. When the form is submitted, the server checks that the value is one of the options.

If the column is nullable, your team may press the chosen button again to clear the field. Otherwise, they can only change to another option.

Toggle buttons suit a few short labels. For longer ones, use a [radio](radio.md) or a [select](select.md).

Like every field, toggle buttons also have methods such as `label` and `required`. You may read about them on the [fields page](fields.md).

## Boolean options

For a boolean column, the `boolean` method offers "Yes" and "No":

```rs title="src/admin/resources/orders.rs" preview="A Gift wrap field of joined Yes and No buttons, with Yes chosen."
ToggleButtons::new(Order::gift_wrap).boolean().grouped(),
```

For other words, such as "Open" and "Closed", pass `true` and `false` to the `options` method with your own labels.

## Selecting multiple options

If your column stores a list, your team may press more than one button. The `multiple` method makes this clear in your code:

```rs title="src/admin/resources/customers.rs" preview="Three Newsletters buttons with icons, New arrivals and Offers chosen and Back in stock not."
ToggleButtons::new(Customer::newsletters)
    .enum_options()
    .enum_icons()
    .multiple(),
```

The column must be able to hold a list, such as `Json<Vec<String>>`. To remove an option from the list, your team presses its button again.

## Setting a default option

You may choose an option in advance on the create page using the `default` method:

```rs title="src/admin/resources/products.rs" preview="Draft, Active and Archived buttons, with Draft chosen."
ToggleButtons::new(Product::status)
    .enum_options()
    .default(ProductStatus::Draft),
```

If the default depends on who is creating the record, pass a function to `default_with`. In this example, an admin's product starts as active:

```rs title="src/admin/resources/products.rs"
// The owner publishes a product at once, and the staff leave it for review.
ToggleButtons::new(Product::status)
    .enum_options()
    .default_with(async |user: &User| {
        Ok(if user.is_admin() {
            ProductStatus::Active
        } else {
            ProductStatus::Draft
        })
    }),
```

A default never changes a record that already exists.

## Disabling options

Sometimes you want to show an option without letting anyone choose it. You may do this using the `disabled_options_with` method. In this example, only the carrier marks an order as delivered:

```rs title="src/admin/resources/orders.rs" preview="Five Status buttons with Shipped chosen and Delivered faded, since it is disabled."
// The carrier's tracking marks an order delivered, never the team.
ToggleButtons::new(Order::status)
    .enum_options()
    .disabled_options_with(|status: &str| status == "delivered"),
```

The server refuses a disabled option too.

Your function receives each value as text. It doesn't receive the user or the request, so it should always give the same answer for the same value.

## Customizing the buttons

### Changing the colors

By default, the chosen button has your panel's primary color. You may give each option a color of its own using the `enum_colors` method:

```rs title="src/admin/resources/products.rs" preview="Draft, Active and Archived buttons, with Active chosen in green."
ToggleButtons::new(Product::status)
    .enum_options()
    .enum_colors(),
```

The [enums page](../resources/enums.md#choosing-the-colors) shows how to give each variant a color. To choose the colors in the form instead, pass pairs to `colors`, such as `(ProductStatus::Active, Color::Success)`.

A button only shows its color while it is chosen.

### Adding icons

You may show an icon before each label using the `enum_icons` method:

```rs title="src/admin/resources/products.rs" preview="Draft, Active and Archived buttons, each with an icon before its label."
ToggleButtons::new(Product::status)
    .enum_options()
    .enum_icons(),
```

The enum gives each variant [its icon](../resources/enums.md#choosing-the-icons). The `icons` method takes pairs, as `colors` does.

### Showing only the icons

If space is tight, you may hide the labels using the `hidden_button_labels` method. Every option then needs an icon and a tooltip. You set the tooltips using the `tooltips` method:

```rs title="src/admin/resources/customers.rs" preview="Three Newsletters buttons that show icons alone, with the first two chosen."
ToggleButtons::new(Customer::newsletters)
    .enum_options()
    .enum_icons()
    .tooltips(Newsletter::descriptions())
    .hidden_button_labels()
    .multiple(),
```

The tooltip appears when someone points at a button. Screen readers still announce the label.

Call `tooltips` before `hidden_button_labels`, or the code doesn't compile. If an option has no icon or tooltip, the panel doesn't start.

You may also use tooltips on buttons that keep their labels.

### Changing the size

By default, the buttons are medium, like the other fields of a form. You may change this using the `size` method:

```rs title="src/admin/resources/products.rs" preview="Three large Status buttons with Active chosen."
ToggleButtons::new(Product::status)
    .enum_options()
    .size(ActionSize::Large),
```

## Arranging the buttons

### Joining the buttons

By default, there is a gap between the buttons. You may join them into one control using the `grouped` method:

```rs title="src/admin/resources/products.rs" preview="Draft, Active and Archived joined into one control, with Active chosen."
ToggleButtons::new(Product::status).enum_options().grouped(),
```

On a phone, the joined buttons fill the width of the field. If they don't fit in one row, they separate and continue on the next one. Buttons in [columns](#showing-the-buttons-in-columns) are never joined.

### Filling the width of the form

You may stretch the buttons across the field using the `full_width` method:

```rs title="src/admin/resources/products.rs" preview="Draft, Active and Archived sharing the full width of the field, with Active chosen."
ToggleButtons::new(Product::status)
    .enum_options()
    .full_width(),
```

### Showing the buttons in columns

For a longer list, you may line the buttons up in columns using the `columns` method:

```rs title="src/admin/resources/orders.rs" preview="Five Status buttons in two columns that fill row by row, with Shipped chosen."
ToggleButtons::new(Order::status).enum_options().columns(2),
```

To change the number of columns with the width of the form, pass a `Responsive` value, as you may for a [checkbox list](checkbox-list.md#responsive-columns).

By default, the buttons fill each row before the next. You may fill the first column before the second using the `grid_direction` method:

```rs title="src/admin/resources/orders.rs" preview="Five Status buttons in two columns that fill from top to bottom, with Shipped chosen."
ToggleButtons::new(Order::status)
    .enum_options()
    .columns(2)
    .grid_direction(GridDirection::Column),
```

## Available methods

Toggle buttons also have the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Choices | `options` | Supply value and label pairs or enum choices. |
| Yes and no | `boolean` | Offer both states of a boolean. |
| List column | `multiple` | Declare that several buttons can be chosen. |
| Starting option | `default`, `default_with` | Choose an option in advance on the create page. |
| Unavailable choices | `disabled_options_with` | Show options that nobody can choose or save. |
| Appearance | `colors`, `enum_colors`, `icons`, `enum_icons` | Give each option a color or an icon. |
| Icons alone | `tooltips`, `hidden_button_labels` | Explain each button and hide its label. |
| Size | `size`, `full_width` | Resize the buttons or stretch them across the field. |
| Joined buttons | `grouped` | Join the buttons into one control. |
| Columns | `columns` | Line the buttons up in columns. |
| Fill direction | `grid_direction` | Fill the columns across or down. |
