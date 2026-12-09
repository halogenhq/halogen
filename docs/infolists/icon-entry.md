---
title: IconEntry
description: An entry that shows a value as an icon with its label, a bool as a check or a cross, and a list as a row of icons.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - panels/icons
  - testing/resources
prerequisites:
  - infolists
filament: IconEntry
---

`IconEntry` shows a value of the record as an icon, with the value's label beside it or on hover.

![A product's View page: an Active status as a green circled check labelled Active, and Featured as a green check labelled "On the home page"](/previews/infolists/icon-entry.png)

## Usage

A product's View page shows its status by the icon the status has everywhere in Shop, and whether the store's home page features it as a check or a cross:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{IconEntry, Infolist};
use halogen::{HasColor, HasIcon, HasOptions};

use crate::models::{Product, ProductStatus};

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        IconEntry::new(Product::status)
            .icons(ProductStatus::icons())
            .colors(ProductStatus::colors())
            .labels(ProductStatus::options()),
        IconEntry::new(Product::featured)
            .boolean()
            .labels([(true, "On the home page"), (false, "Not featured")]),
    ))
}
# fn main() {}
```

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)).

**Binds to:** a column of any type, and a list column, which shows an icon for each item. `boolean` and the options of `true` and `false` take a `bool` column.

**Compiles only on the right type.** `boolean()` on a column that isn't a `bool` is a compile error:

<details>
<summary><code>boolean()</code> on an enum column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{IconEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((IconEntry::new(Product::status).boolean(),))
}
# fn main() {}
```

```text
error[E0277]: a boolean component can't show a column of type `ProductStatus`
 --> src/admin/resources/products.rs:6:58
  |
6 |     infolist.components((IconEntry::new(Product::status).boolean(),))
  |                                                          ^^^^^^^ this column isn't `bool`
  |
  = help: the trait `halogen::Boolean` is not implemented for `ProductStatus`
  = note: `Toggle`, `Checkbox`, `Radio::boolean`, `ToggleButtons::boolean` and `IconColumn::boolean` take a `bool` column
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`boolean`](#boolean) | | Shows `true` as a check and `false` as a cross |
| [`true_icon`](#true_icon), [`false_icon`](#false_icon) | `Icon` | The icons of a `bool` |
| [`true_color`](#true_color), [`false_color`](#false_color) | `Color` | The colors of a `bool` |
| [`icons`](#icons) | pairs of a value and an `Icon` | The icon of each value |
| [`colors`](#colors) | pairs of a value and a `Color` | The color of each value's icon |
| [`labels`](#labels) | pairs of a value and a label | The name of each value's icon |
| [`icon_only`](#icon_only) | | Shows the label on hover alone |
| [`size`](#size) | `IconSize` | The icon's size |
| [`wrap`](#wrap) | | Lets a list's icons run onto more lines |

`IconEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder`, `tooltip` and `visible_to`.

## Booleans

### `boolean`

Shows `true` as a check in the success color and `false` as a cross in the danger color, named **Yes** and **No** beside the icon unless `labels` names them otherwise. Only on a `bool` column.

```rust,standalone_crate
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
IconEntry::new(Product::featured).boolean()
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.boolean)

### `true_icon`

Sets the icon of `true`, and makes the entry `boolean`.

```rust,standalone_crate
# use app::*;
# use halogen::entries::*;
# use halogen::Icon;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
IconEntry::new(Product::featured).true_icon(Icon::Star).false_icon(Icon::Minus)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_icon)

### `false_icon`

Sets the icon of `false`, and makes the entry `boolean`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_icon)

### `true_color`

Sets the color of `true`'s icon, `Color::Success` unless set, and makes the entry `boolean`.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_color)

### `false_color`

Sets the color of `false`'s icon, `Color::Danger` unless set, and makes the entry `boolean`. `Color::Gray` suits a `false` that is no problem, as a product the home page doesn't feature.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_color)

## Icons for values

### `icons`

Shows each value as an icon, by pairs of a value and an `Icon`, or `ProductStatus::icons()` for an enum that derives `halogen::HasIcon`. A value without an icon shows nothing. A later pair for the same value replaces the earlier one. [Icons](../panels/icons.md) lists the set.

```rust,standalone_crate
# use app::*;
# use halogen::entries::*;
# use halogen::{HasColor, HasIcon, HasOptions};
# use crate::models::*;
# fn infolist(infolist: Infolist<Order>) -> Infolist<Order> { infolist.components((
IconEntry::new(Order::status)
    .icons(OrderStatus::icons())
    .colors(OrderStatus::colors())
    .labels(OrderStatus::options())
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icons)

### `colors`

Colors each value's icon, by pairs of a value and a `Color`, or `OrderStatus::colors()` for an enum that derives `halogen::HasColor`. An icon without a color is in the text's color.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.colors)

### `labels`

Names each value's icon, by pairs of a value and a label, or `OrderStatus::options()` for an enum that derives `halogen::HasOptions`. The name shows beside the icon, or with `icon_only` on hover and focus of it, and assistive technology reads it in both cases, so an icon never stands alone for someone who can't tell what it means.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### `icon_only`

Shows the icon alone, with its value's label on hover and focus of it, for a compact entry beside others.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### `size`

Sets the icon's size: `IconSize::ExtraSmall`, `Small`, `Medium`, `Large`, the default, or `ExtraLarge`. `IconSize` comes from `halogen::table`.

```rust,standalone_crate
# use app::*;
# use halogen::entries::*;
# use halogen::table::IconSize;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
IconEntry::new(Product::featured).boolean().size(IconSize::Medium)
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.size)

### `wrap`

Lets the icons of a list run onto more lines when they don't fit on one. A list keeps its icons on one line by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.wrap)

## Testing

The page receives the value, not the icon: `assert_infolist_entry_state("featured", true)` checks a `bool`, and `assert_infolist_entry_state("status", "active")` an enum, as it serializes. [Entry basics](entry-basics.md#testing) shows a whole test, and [Test resource pages and writes](../testing/resources.md) covers the rest.

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`IconColumn`](../tables/icon-column.md), the same icons on a list
- Reference: [Icons](../panels/icons.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
