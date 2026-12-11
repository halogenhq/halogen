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

`IconEntry` displays a typed value as an icon with an accessible label.

## Usage

Represent status or boolean facts while retaining their meaning for readers who cannot see the icon.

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

**Binds to:** Scalar values with icon mappings. Boolean options require `bool`; lists use the entry’s supported list types.

**Compiles only on:** serializable value mappings; boolean options require the `Boolean` bound.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Boolean display](#boolean) | `boolean` | — | Uses check and cross icons. |
| [True icon](#true_icon) | `true_icon` | `Icon` | Sets boolean icons. |
| [False icon](#false_icon) | `false_icon` | `Icon` | Sets boolean icons. |
| [True color](#true_color) | `true_color` | `Color` | Sets boolean colors. |
| [False color](#false_color) | `false_color` | `Color` | Sets boolean colors. |
| [Value icons](#icons) | `icons` | value and `Icon` pairs | Maps values to icons. |
| [Value colors](#colors) | `colors` | value and `Color` pairs | Maps values to colors. |
| [Value labels](#labels) | `labels` | value and label pairs | Names the icons. |
| [Icon without visible text](#icon_only) | `icon_only` | — | Moves labels into tooltips. |
| [Size](#size) | `size` | `IconSize` | Sets icon size. |
| [Wrapping](#wrap) | `wrap` | — | Wraps a list of icons. |

Also use the shared [entry options](entry-basics.md).

## Booleans

### Boolean display [#boolean]

Call `boolean()` on a boolean value to show a success-colored check for true and a danger-colored cross for false. Accessible names retain the meaning without relying on color.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Featured entry with a green check and the label Yes for the headphones."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
IconEntry::new(Product::featured).boolean()
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.boolean)

### True icon [#true_icon]

Set `true_icon` to replace the check used for true. This also selects boolean rendering.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_icon)

### False icon [#false_icon]

Set `false_icon` to replace the cross used for false. This also selects boolean rendering.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_icon)

### True color [#true_color]

Set `true_color` to replace the success color for true. This also selects boolean rendering.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.true_color)

### False color [#false_color]

Set `false_color` to replace the danger color for false. This also selects boolean rendering.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.false_color)

## Icons for values

### Value icons [#icons]

Map typed values to icons. Set `labels` alongside the mapping so readers can interpret the symbols. Values without a matching icon have no icon; a repeated key replaces the earlier mapping.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icons)

### Value colors [#colors]

Provide `(value, Color)` pairs keyed by the column’s value type. A repeated key replaces its earlier mapping. Enums implementing `HasColor` can supply their shared mapping with `colors()`.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.colors)

### Value labels [#labels]

Provide `(value, label)` pairs to show readable names for stored values. Unmapped values retain their own representation. A later pair replaces an earlier pair with the same key.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.labels)

## Look

### Icon without visible text [#icon_only]

Call `icon_only()` to hide the visible value label beside an icon. The accessible label remains available.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.icon_only)

### Size

Set an `IconSize` to choose the icon’s dimensions. The renderer defaults to 20 pixels. The accessible value label remains available.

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

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.size)

### Wrapping [#wrap]

Call `wrap()` to allow icons to occupy additional lines within the entry’s available width.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::entries::{IconEntry, Infolist};

use crate::models::Customer;

fn infolist(infolist: Infolist<Customer>) -> Infolist<Customer> {
    infolist.components((IconEntry::new(Customer::contact_channels).wrap(),))
}
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.IconEntry.html#method.wrap)

## Testing

Check the stored value with `assert_infolist_entry_state`; icon and label mappings belong to the schema. [Test resource pages and writes](../testing/resources.md) covers View helpers.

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

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
