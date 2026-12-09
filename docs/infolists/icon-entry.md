---
title: IconEntry
description: An entry that shows a value as an icon with its label, a bool as a check or a cross, and a list as icons.
type: reference
related:
  - infolists/entry-basics
  - tables/icon-column
  - panels/icons
  - testing/resources
prerequisites:
  - infolists
filament: IconEntry
preview: A product's status as a green check icon and its Featured state as a check icon.
---

`IconEntry` shows a value of the record as an icon, with the value's label beside it or on hover.

## Usage

A product’s View page shows its status icon. A check or cross shows whether the store’s home page features it:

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

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Maps values to icons with pairs of a value and an `Icon`. An enum that derives `halogen::HasIcon` supplies `ProductStatus::icons()`. A value without an icon shows the placeholder, or a dash. A later pair for the same value replaces the earlier one. [Icons](../panels/icons.md) lists the set.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Names each icon with pairs of a value and a label. An enum that derives `halogen::HasOptions` supplies `OrderStatus::options()`. The label appears beside the icon. With `icon_only`, it appears on hover and focus. Assistive technology reads the label in both cases.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### `icon_only`

Shows the icon alone, with its value's label on hover and focus of it, for a compact entry beside others.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### `size`

Sets the icon's size: `IconSize::ExtraSmall`, `Small`, `Medium`, `Large`, the default, `ExtraLarge` or `TwoExtraLarge`. `IconSize` comes from `halogen::table`.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_shows_its_featured(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() {
        featured: true,
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_infolist_entry_state("featured", true);
    Ok(())
}
```

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`IconColumn`](../tables/icon-column.md), the same icons on a list
- Reference: [Icons](../panels/icons.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
