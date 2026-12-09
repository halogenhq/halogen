---
title: ColorEntry
description: Display CSS colors as labeled swatches, with copying and wrapping for lists.
type: reference
related:
  - infolists/entry-basics
  - tables/color-column
  - forms/color-picker
  - testing/resources
prerequisites:
  - infolists
filament: ColorEntry
---

`ColorEntry` displays each CSS color as a swatch beside its text value.

## Usage

Show the colors a product comes in through its resource's `infolist`:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's colors as three swatches."}
# use app::*;
use halogen::entries::{ColorEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ColorEntry::new(Product::colors)
        .placeholder("One color only")
        .copyable()
        .wrap(),))
}
# fn main() {}
```

**Binds to:** `String`, `Vec<String>`, `Json<Vec<String>>`, or an `Option` of these types. Values can use CSS color syntax such as `#1f2937` or `rgb(31 41 55)`.

**Compiles only on:** color text or a list of color text.

<details>
<summary><code>ColorEntry</code> on a number column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{ColorEntry, Infolist};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((ColorEntry::new(Product::stock),))
}
# fn main() {}
```

```text
error[E0277]: a color column or entry can't show a column of type `i32`
```

</details>

[Infolists](index.md#an-infolist-in-a-resource) shows the resource declaration around this function.

## Options

| Method | Takes | Does |
|---|---|---|
| [`copyable`](#copyable) | — | Adds a copy button |
| [`wrap`](#wrap) | — | Wraps a list of swatches |

`ColorEntry` accepts the shared [entry options](entry-basics.md), including support for [entries in forms](entry-basics.md#entries-in-forms).

## Swatches

The text identifies the color for readers who cannot distinguish the swatches. Assistive technology skips the swatch itself. An invalid CSS color leaves an empty swatch beside its text.

### `copyable`

Add a button that copies the color text and confirms with a toast. Lists copy as comma-separated values.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.copyable)

### `wrap`

Allow swatches to continue onto another line when the entry is too narrow. This option requires a list column; lists stay on one line by default.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.wrap)

## Testing

Assert the stored color values with `assert_infolist_entry_state`. The response contains the CSS strings that the renderer uses for swatches. [Entry basics](entry-basics.md#testing) explains the helpers; [Test resource pages and writes](../testing/resources.md) covers the resource request.

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_shows_its_colors(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() {
        colors: Some(Json(vec!["#1f2937".into()])),
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_infolist_entry_state("colors", ["#1f2937"]);
    Ok(())
}
```

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`ColorColumn`](../tables/color-column.md), the same swatches on a list
- Reference: [`ColorPicker`](../forms/color-picker.md), which edits a color
- Testing: [Test resource pages and writes](../testing/resources.md)
