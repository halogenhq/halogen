# Icon Entry

Show a status or a yes or no answer as an icon beside its meaning.

## Introduction

An icon entry shows an icon beside the meaning of a value. For example, an order that is on its way shows a truck. Pass the field to `IconEntry::new`, then give each value an icon, a color and a name:

```rs title="src/admin/resources/orders.rs" preview="A truck in the primary color beside Shipped."
use halogen::entries::{IconEntry, Infolist};
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components([TextInput::new(Order::number).required()])
    }

    fn infolist(infolist: Infolist<Order>) -> Infolist<Order> {
        infolist.components([IconEntry::new(Order::status)
            .enum_icons()
            .enum_colors()
            .enum_labels()])
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number)])
    }
}
```

The `icons`, `colors` and `labels` methods each take pairs of a value and what to show for it. If the values are an enum's, as here, `enum_icons`, `enum_colors` and `enum_labels` read all three from [the enum](../resources/enums.md).

You may use the built-in icons or [register your own](../panels/appearance.md#icon-sets). A value that you leave out shows the entry's [placeholder](entries.md#explaining-a-value), or a dash if there's none. If you give the same value two icons, Halogen uses the last one.

## Showing a yes or no answer

For a boolean value, use `boolean`. It shows a green check with Yes or a gray cross with No:

```rs title="src/admin/resources/products.rs" preview="A green check beside Yes for a featured product."
IconEntry::new(Product::featured).boolean(),
```

You may say what each answer means using `labels`:

```rs title="src/admin/resources/products.rs" preview="A green check beside On the home page."
IconEntry::new(Product::featured)
    .boolean()
    .labels([(true, "On the home page"), (false, "Not featured")]),
```

To replace the check or the cross, use `true_icon` and `false_icon`. Here, a star marks a featured product and a minus sign marks any other:

```rs title="src/admin/resources/products.rs" preview="A green star beside Yes for a featured product."
IconEntry::new(Product::featured)
    .true_icon(Icon::Star)
    .false_icon(Icon::Minus),
```

These two methods tell Halogen that the value is a boolean, so you may leave out `boolean`. The same applies when you change a color. Use `true_color` for the check:

```rs title="src/admin/resources/products.rs" preview="A blue check beside Yes for a featured product."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([IconEntry::new(Product::featured).true_color(Color::Info)])
}
```

Use `false_color` for the cross:

```rs title="src/admin/resources/products.rs" preview="A red cross beside No for a product off the home page."
IconEntry::new(Product::featured).false_color(Color::Danger),
```

Only a boolean column has a yes or no answer. For example, the compiler rejects a product's status:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::entries::{IconEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([IconEntry::new(Product::status).boolean()])
}
```

The compiler reports:

```text
error[E0277]: a boolean component can't show a column of type `ProductStatus`
```

## Showing a stored icon

The record may store the name of an icon, for example one that your team chose with an [icon picker](../forms/icon-picker.md). If the field holds text and you don't call `icons`, the entry draws the icon with that name:

```rs title="src/admin/resources/categories.rs" preview="Headphones as the icon of a category."
IconEntry::new(Category::icon),
```

The name may be a [Lucide](https://lucide.dev/icons/) icon, such as `headphones`, or one of [your own](../panels/appearance.md#icon-sets), such as `custom:shop-icons-mark`. A screen reader reads the name in words. If no icon has that name, its place stays empty.

## Showing the icon alone

If the label above already says enough, you may hide the text beside the icon using `icon_only`. The text still appears when someone hovers over the icon or focuses it:

```rs title="src/admin/resources/products.rs" preview="A green check without the word Yes beside it."
pub fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components([IconEntry::new(Product::featured).boolean().icon_only()])
}
```

## Changing the size

Icons are large by default, which is 20 pixels. You may choose another size using `size`, from 12 to 32 pixels:

```rs title="src/admin/resources/products.rs" preview="A slightly smaller green check beside Yes."
IconEntry::new(Product::featured)
    .boolean()
    .size(IconSize::Medium),
```

## Showing a list of values

If the field holds a list, the entry shows an icon for each item. An item without an icon shows a dash. If you don't call `icons`, each item names its own icon.

By default, the items stay on one line. You may let them continue on another using `wrap`:

```rs title="src/admin/resources/customers.rs" preview="A mail icon beside Email and a speech bubble beside SMS."
IconEntry::new(Customer::contact_channels)
    .enum_icons()
    .enum_labels()
    .wrap(),
```

## Available methods

An icon entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Value | `IconEntry::new` | Read a field from the record, or draw the icon it names. |
| Meanings | `icons`, `colors`, `labels`, `enum_icons`, `enum_colors`, `enum_labels` | Give each value an icon, a color and a name. |
| Yes or no | `boolean` | Show a check for true and a cross for false. |
| Answer icons | `true_icon`, `false_icon` | Replace the check or the cross. |
| Answer colors | `true_color`, `false_color` | Color the check or the cross. |
| Compact | `icon_only` | Show the meaning on hover and focus only. |
| Size | `size` | Choose a size other than large. |
| Wrapping | `wrap` | Let the items of a list take more than one line. |
