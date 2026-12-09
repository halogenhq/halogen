---
title: KeyValueEntry
description: An entry that shows a JSON map of text as a two-column table, one row per key, as the KeyValue field edits it.
type: reference
related:
  - infolists/entry-basics
  - forms/key-value
  - infolists/code-entry
  - testing/resources
prerequisites:
  - infolists
filament: KeyValueEntry
preview: A product's specifications as a table of keys and values for its weight, battery and Bluetooth version.
---

`KeyValueEntry` shows a JSON map of text as a table of two columns, one row per key.

## Usage

A product’s View page shows its specifications as a table, such as **Weight** and **250 g**:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

The function is the resource's `infolist` (see [Infolists](index.md#an-infolist-in-a-resource)). It is the read-only counterpart of the [`KeyValue`](../forms/key-value.md) field.

**Binds to:** a `Json<BTreeMap<String, String>>` column, or an `Option` of one. The rows follow the map's order, so a `BTreeMap`'s keys read alphabetically. A map without keys shows the entry's placeholder, and a key without a value shows a dash.

**Compiles only on a map of text.** Any other column is a compile error:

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

| Method | Takes | Does |
|---|---|---|
| [`key_label`](#key_label) | `impl Into<String>` | Heads the keys' column |
| [`value_label`](#value_label) | `impl Into<String>` | Heads the values' column |

`KeyValueEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder` and `column_span_full`. It can sit among a form's fields too (see [Entries in forms](entry-basics.md#entries-in-forms)).

## Headers

### `key_label`

Heads the keys' column, **Key** in the user's language unless set.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.key_label)

### `value_label`

Heads the values' column, **Value** in the user's language unless set.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

The page receives the map as the record holds it, so `assert_infolist_entry_state("specifications", json!({ "Weight": "250 g" }))` compares the whole map. [Entry basics](entry-basics.md#testing) shows a whole test, and [Test resource pages and writes](../testing/resources.md) covers the rest.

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
