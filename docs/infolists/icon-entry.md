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

`IconEntry` presents a stored value as an icon with an accessible label.

## Usage

Show the product’s status and featured flag in its resource infolist:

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

**Binds to:** any model column, including a list. The renderer draws one icon per list item when it has a matching icon mapping.

**Compiles only on:** boolean columns for `boolean`, `true_icon`, `false_icon`, `true_color` and `false_color`.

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

[Infolists](index.md#an-infolist-in-a-resource) shows the resource declaration around this function.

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

Use a success-colored check for `true` and a danger-colored cross for `false`. The translated labels are **Yes** and **No** unless `labels` supplies other text:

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

Replace the true icon. This method enables boolean display as well. The featured product uses a star:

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

Replace the false icon and enable boolean display. The [true-icon sample](#true_icon) chooses `Icon::Minus` for false.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_icon)

### `true_color`

Choose the true icon’s color and enable boolean display. Its default is `Color::Success`; this featured product uses `Color::Info`:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Featured shows a blue check beside Yes."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::Color;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        IconEntry::new(Product::featured).true_color(Color::Info),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_color)

### `false_color`

Choose the false icon’s color and enable boolean display. Its default is `Color::Danger`. A secondary address can use gray:

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="Home shows a green check with Yes, and Office shows a gray cross with No."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# use halogen::Color;
fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((
        RepeatableEntry::new(Customer::addresses)
            .label("Addresses")
            .schema((
                TextEntry::new(Address::label),
                IconEntry::new(Address::primary).false_color(Color::Gray),
            ))
            .column_span_full(),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_color)

## Icons for values

### `icons`

Associate stored values with icons. An enum deriving `halogen::HasIcon` supplies pairs such as `OrderStatus::icons()`. Without a matching icon, an entry displays its placeholder or a dash. For duplicate values, the last pair wins. [Icons](../panels/icons.md) lists the available choices:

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

Associate stored values with icon colors. Deriving `halogen::HasColor` supplies pairs through methods such as `OrderStatus::colors()`. Icons without a color mapping inherit the text color. A later pair replaces the same value’s earlier color.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.colors)

### `labels`

Associate stored values with readable text, or use the pairs supplied by `halogen::HasOptions`, such as `OrderStatus::options()`. Text appears beside the icon unless `icon_only` moves it to a tooltip. Assistive technology receives the label in either case. Later labels replace earlier ones for the same value.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### `icon_only`

Keep the icon and remove its adjacent value text. Hover and focus reveal that text as a tooltip. Leave the entry’s own label visible to identify the value:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="Featured shows a green check without adjacent Yes text."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((
        IconEntry::new(Product::featured).boolean().icon_only(),
    ))
}
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### `size`

Set the icon size with `halogen::table::IconSize`: `ExtraSmall`, `Small`, `Medium`, `Large`, `ExtraLarge` or `TwoExtraLarge`. The default is `Large`; this example chooses `Medium`:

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

Allow list icons to continue onto another line instead of keeping them on one line:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::entries::{IconEntry, Infolist};

use crate::models::Customer;

fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((IconEntry::new(Customer::contact_channels).wrap(),))
}
# fn main() {}
```

The list still needs icons for its item values. The typed `icons` and `labels` methods accept the column’s complete list type, so they cannot map individual `ContactChannel` values for this column.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.wrap)

## Testing

Check the underlying state with `assert_infolist_entry_state`. Boolean state remains `true` or `false`; enum state uses its serialized value. [Entry basics](entry-basics.md#testing) describes entry assertions, and [Test resource pages and writes](../testing/resources.md) covers the request helpers:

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
