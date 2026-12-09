---
title: IconEntry
description: Display values as labeled icons, including boolean checks and crosses or lists of icons.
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

`IconEntry` displays a record value as an icon with an accessible label.

## Usage

Show a product's status icon and whether the home page features it:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's status as a green check icon and its Featured state as a check icon."}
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

**Binds to:** any model column, including lists. A list displays an icon for each item.

**Compiles only on:** a boolean column for `boolean`, `true_icon`, `false_icon`, `true_color` and `false_color`.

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

Place this function in the resource, as shown in [Infolists](index.md#an-infolist-in-a-resource).

## Options

| Method | Takes | Does |
|---|---|---|
| [`boolean`](#boolean) | — | Uses check and cross icons |
| [`true_icon`](#true_icon), [`false_icon`](#false_icon) | `Icon` | Sets boolean icons |
| [`true_color`](#true_color), [`false_color`](#false_color) | `Color` | Sets boolean colors |
| [`icons`](#icons) | value and `Icon` pairs | Maps values to icons |
| [`colors`](#colors) | value and `Color` pairs | Maps values to colors |
| [`labels`](#labels) | value and label pairs | Names the icons |
| [`icon_only`](#icon_only) | — | Moves labels into tooltips |
| [`size`](#size) | `IconSize` | Sets icon size |
| [`wrap`](#wrap) | — | Wraps a list of icons |

`IconEntry` accepts the shared [entry options](entry-basics.md).

## Booleans

### `boolean`

Display `true` as a success-colored check and `false` as a danger-colored cross. Their labels default to **Yes** and **No** in the user's language; `labels` supplies other wording.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Featured entry with a green check and the label Yes for the headphones."}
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

Choose the icon for `true`. Calling this method also enables boolean display.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Featured entry with a green star and the label Yes for the headphones."}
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

Choose the icon for `false`. This also enables boolean display.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_icon)

### `true_color`

Choose the color for `true`; the default is `Color::Success`. This also enables boolean display.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_color)

### `false_color`

Choose the color for `false`; the default is `Color::Danger`. This also enables boolean display. Use `Color::Gray` for a false value that needs no attention.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_color)

## Icons for values

### `icons`

Map stored values to icons. An enum deriving `halogen::HasIcon` supplies the pairs through `OrderStatus::icons()`. A value with no mapped icon displays the placeholder, or a dash. Later pairs replace earlier mappings for the same value. [Icons](../panels/icons.md) lists the available icons.

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="A Status entry with a truck icon in the primary colour and the label Shipped for the first order."}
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

Map stored values to icon colors. An enum deriving `halogen::HasColor` supplies `OrderStatus::colors()`. Unmapped icons inherit the text color; later pairs replace earlier mappings.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.colors)

### `labels`

Map stored values to readable labels, or use `OrderStatus::options()` from `halogen::HasOptions`. Labels appear beside icons unless `icon_only` is set. Assistive technology receives the label in either presentation. Later pairs replace earlier labels.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### `icon_only`

Display the icon without adjacent text. Its label appears on hover and focus.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### `size`

Choose `IconSize::ExtraSmall`, `Small`, `Medium`, `Large`, `ExtraLarge` or `TwoExtraLarge` from `halogen::table`. Entries default to `Large`.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Featured entry with a medium-sized green check and the label Yes for the headphones."}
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

Allow a list of icons to continue onto another line. Without this option, the list stays on one line.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.wrap)

## Testing

Assert the stored value with `assert_infolist_entry_state`: a boolean remains `true` or `false`, and an enum uses its serialized value. [Entry basics](entry-basics.md#testing) explains assertions; [Test resource pages and writes](../testing/resources.md) covers the request helpers.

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
