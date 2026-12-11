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

`ColorEntry` displays stored CSS colors as swatches with text values.

## Usage

Present the product’s color options as read-only facts. Invalid CSS values keep their text even when the swatch cannot be drawn.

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

**Binds to:** Text or text lists, including `Json<Vec<String>>` and nullable equivalents. Wrapping requires a list.

**Compiles only on:** the `Colors` value bound. List wrapping requires a list value.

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

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Clipboard copying](#copyable) | `copyable` | — | Adds a copy button. |
| [Wrapping](#wrap) | `wrap` | — | Wraps a list of swatches. |

Also use the shared [entry options](entry-basics.md).

## Swatches

### Clipboard copying [#copyable]

Call `copyable()` to add a clipboard button. A color list copies as comma-separated text; its swatches retain readable values beside them.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.copyable)

### Wrapping [#wrap]

Call `wrap()` to let the list continue on additional lines when the available width is narrow. The original values remain complete.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.ColorEntry.html#method.wrap)

## Testing

Compare the stored color list with `assert_infolist_entry_state`. This checks text independently of swatch drawing. [Test resource pages and writes](../testing/resources.md) covers View helpers.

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

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
