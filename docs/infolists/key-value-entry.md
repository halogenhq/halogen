---
title: KeyValueEntry
description: An entry that shows a JSON map of text as a table of two columns, one row per key, as the KeyValue field edits it.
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

`KeyValueEntry` shows a JSON map of text as a table of two columns, one row per key.

![A product's View page: a table headed Specification and Value, with rows for Battery, Driver size and Weight](/previews/infolists/key-value-entry.png)

## Usage

A product's store page in Shop ends with its specifications, such as "Weight" and "250 g", which the View page shows as a table:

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
 --> src/admin/resources/products.rs:6:45
  |
6 |     infolist.components((KeyValueEntry::new(Product::description),))
  |                          ------------------ ^^^^^^^^^^^^^^^^^^^^ this column isn't a JSON object of text
  |                          |
  |                          required by a bound introduced by this call
  |
  = help: the trait `TextMap` is not implemented for `Option<String>`
  = note: `KeyValue` takes a `Json<BTreeMap<String, String>>` column, or an `Option` of one
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`key_label`](#key_label) | `impl Into<String>` | Heads the keys' column |
| [`value_label`](#value_label) | `impl Into<String>` | Heads the values' column |

`KeyValueEntry` also takes every [entry option](entry-basics.md), such as `label`, `placeholder` and `column_span_full`. It can sit among a form's fields too (see [Entries in forms](entry-basics.md#entries-in-forms)).

### `key_label`

Heads the keys' column, **Key** in the user's language unless set.

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.key_label)

### `value_label`

Heads the values' column, **Value** in the user's language unless set.

```rust,standalone_crate
# use app::*;
# use halogen::entries::*;
# use crate::models::*;
# fn infolist(infolist: Infolist<Product>) -> Infolist<Product> { infolist.components((
KeyValueEntry::new(Product::specifications).key_label("Specification").value_label("Detail")
# ,)) }
# fn main() {}
```

[docs.rs](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.value_label)

## Testing

The page receives the map as the record holds it, so `assert_infolist_entry_state("specifications", json!({ "Weight": "250 g" }))` compares the whole map. [Entry basics](entry-basics.md#testing) shows a whole test, and [Test resource pages and writes](../testing/resources.md) covers the rest.

## See also

- Reference: [Entry basics](entry-basics.md)
- Reference: [`KeyValue`](../forms/key-value.md), which edits the map
- Reference: [`CodeEntry`](code-entry.md), for JSON of any shape
- Testing: [Test resource pages and writes](../testing/resources.md)
