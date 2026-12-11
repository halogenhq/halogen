---
title: KeyValueEntry
description: Display a JSON map of text as a read-only table with configurable column headings.
type: reference
related:
  - infolists/entry-basics
  - forms/key-value
  - infolists/code-entry
  - testing/resources
prerequisites:
  - infolists
filament: KeyValueEntry
---

`KeyValueEntry` presents a JSON map of strings as a two-column read-only table.

## Usage

Show product specifications with headings that describe the keys and values.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's specifications as a table of keys and values for its weight, battery and Bluetooth version."}
# use app::*;
use halogen::entries::{Infolist, KeyValueEntry};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((KeyValueEntry::new(Product::specifications)
        .key_label("Specification")
        .placeholder("No specifications")
        .column_span_full(),))
}
# fn main() {}
```

**Binds to:** `Json<BTreeMap<String, String>>` and its nullable equivalent. A scalar text column does not satisfy the map bound.

**Compiles only on:** the key-value map bound; scalar text does not satisfy it.

<details>
<summary><code>KeyValueEntry</code> on a text column</summary>

```rust,compile_fail,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::entries::{Infolist, KeyValueEntry};

use crate::models::Product;

fn infolist(infolist: Infolist<Product>) -> Infolist<Product> {
    infolist.components((KeyValueEntry::new(Product::description),))
}
# fn main() {}
```

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Key heading](#key_label) | `key_label` | `impl Into<String>` | Labels the key column. |
| [Value heading](#value_label) | `value_label` | `impl Into<String>` | Labels the value column. |

Also use the shared [entry options](entry-basics.md).

## Headers

An empty map displays its placeholder or a dash. Each nonempty map entry becomes one row. Name the headings for the kind of information the map contains.

### Key heading [#key_label]

Set the heading for the map’s keys with `key_label`. Its translated default is **Key**.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.key_label)

### Value heading [#value_label]

Set the heading for the map’s values with `value_label`. Its translated default is **Value**. Empty value cells display a dash.

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A Specifications table with Specification and Detail headings, listing the headphones’ battery of 40 hours, Bluetooth 5.3 and weight of 250 g."}
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
KeyValueEntry::new(Product::specifications)
    .key_label("Specification")
    .value_label("Detail")
# ,)) }
# fn main() {}
```

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.value_label)

## Testing

Compare the JSON map with `assert_infolist_entry_state`. This checks stored facts before the browser draws key and value rows. [Test resource pages and writes](../testing/resources.md) covers View helpers.

```rust,no_run,test_harness {title="tests/product_view.rs"}
use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use std::collections::BTreeMap;
use laravel::db::Json;
use laravel::model::create;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_product_shows_its_specifications(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = create!(Product::factory() {
        specifications: Some(Json(BTreeMap::from([("Weight".into(), "250 g".into())]))),
    })
    .await?;

    app.halogen()
        .show::<ProductResource>(&product.slug)
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_infolist_entry_state(
            "specifications",
            BTreeMap::from([("Weight", "250 g")]),
        );
    Ok(())
}
```

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
