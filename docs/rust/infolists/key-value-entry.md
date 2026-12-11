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

`KeyValueEntry` displays a JSON map of text as a table with one row per key.

## Usage

Show a product's specifications in its resource's `infolist`:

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

**Binds to:** `Json<BTreeMap<String, String>>` or `Option<Json<BTreeMap<String, String>>>`.

**Compiles only on:** a map of text values.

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

[Infolists](index.md#an-infolist-in-a-resource) shows the resource around this function. Use the [`KeyValue`](../forms/key-value.md) field to edit the same data.

## Options

| Method | Takes | Does |
|---|---|---|
| [`key_label`](#key_label) | `impl Into<String>` | Labels the key column |
| [`value_label`](#value_label) | `impl Into<String>` | Labels the value column |

`KeyValueEntry` accepts the shared [entry options](entry-basics.md), including support for [entries in forms](entry-basics.md#entries-in-forms).

## Headers

An empty map displays the entry placeholder, or a dash. A row with an empty value displays a dash in its value cell.

### `key_label`

Set the heading above the keys. The default is **Key**, translated into the user's language.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.key_label)

### `value_label`

Set the heading above the values. The default is **Value**, translated into the user's language. Set both headings in the resource's `infolist` to describe the map:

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

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.value_label)

## Testing

Compare the map with `assert_infolist_entry_state`; the assertion reads the JSON object sent to the page. [Entry basics](entry-basics.md#testing) explains entry assertions, and [Test resource pages and writes](../testing/resources.md) covers the request helpers.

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

- Reference: [Entry basics](entry-basics.md)
- Reference: [`KeyValue`](../forms/key-value.md), which edits the map
- Reference: [`CodeEntry`](code-entry.md), for JSON of any shape
- Testing: [Test resource pages and writes](../testing/resources.md)
