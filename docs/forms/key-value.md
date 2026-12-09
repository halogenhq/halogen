---
title: KeyValue
description: A field that edits pairs of text, a row per key, written to a JSON object column.
type: reference
related:
  - forms/tags-input
  - forms/repeater
  - infolists/key-value-entry
  - forms/field-basics
prerequisites:
  - forms
filament: KeyValue
preview: A product's form ending in its specifications as rows of keys and values, such as Weight and 250 g.
---

`KeyValue` is a field that edits pairs of text in two columns, a key and a value per row, and writes them to one JSON object.

![A product's specifications: rows of keys and values, "Weight" and "250 g", "Battery" and "30 hours", with a button that adds a row](/previews/forms/key-value.png)

## Usage

A product page lists its specifications, which differ from one kind of product to the next:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, KeyValue, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Category, Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            TextInput::new(Product::slug).required().unique(),
            TextInput::new(Product::sku).required().max_length(32).unique(),
            TextInput::new(Product::price).prefix("$").required().min_value(0.0),
            Select::relationship(Product::category_id, Category::name).required(),
            KeyValue::new(Product::specifications)
                .key_label("Specification")
                .key_placeholder("Weight")
                .value_placeholder("250 g")
                .column_span_full(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name).searchable(),))
    }
}
# fn main() {}
```

The browser sends the pairs as a JSON object, leaving out a row without a key, and the field starts without any pair. The pairs form a map, which keeps no order of its own: PostgreSQL's `jsonb` and MySQL's `JSON` store an object's keys in an order of their own, so the user can't reorder the rows. Pairs whose order matters belong in a [`Repeater`](repeater.md) of a struct with a key and a value.

**Binds to:** `Json<BTreeMap<String, String>>` or an `Option` of one.

**Compiles only on those columns.**

<details>
<summary><code>KeyValue</code> on a list column</summary>

```text
error[E0277]: a key-value field can't edit a column of type `Option<laravel::db::json::Json<Vec<String>>>`
   |
   |     form.components((KeyValue::new(Customer::tags),))
   |                      ------------- ^^^^^^^^^^^^^^ this column isn't a JSON object of text
   |                      |
   |                      required by a bound introduced by this call
   |
   = help: the trait `TextMap` is not implemented for `Option<laravel::db::json::Json<Vec<String>>>`
   = note: `KeyValue` takes a `Json<BTreeMap<String, String>>` column, or an `Option` of one
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`key_label`](#key_label), [`value_label`](#value_label) | `impl Into<String>` | Heads the two columns |
| [`key_placeholder`](#key_placeholder), [`value_placeholder`](#value_placeholder) | `impl Into<String>` | Text in an empty key or value |
| [`without_adding`](#without_adding) | | Offers no button that adds a row |
| [`without_deleting`](#without_deleting) | | Offers no button that deletes a row |
| [`without_editing_keys`](#without_editing_keys) | | Shows the keys as text |
| [`without_editing_values`](#without_editing_values) | | Shows the values as text |

`KeyValue` also takes every [field option](field-basics.md) and the field's [validation rules](validation.md).

## Labels

### `key_label`

Heads the keys' column, rather than "Key".

### `value_label`

Heads the values' column, rather than "Value".

### `key_placeholder`

Shows text in an empty key.

### `value_placeholder`

Shows text in an empty value.

## What the user may change

These four shape the page alone. The server still writes whatever pairs a request sends, so a set of keys that must hold belongs in the resource's [rules](validation.md).

### `without_adding`

Offers no button that adds a row, so the user edits the rows that are there.

### `without_deleting`

Offers no button that deletes a row.

### `without_editing_keys`

Shows the stored keys as text the user can't change, as for a fixed set of properties whose values they fill in.

### `without_editing_values`

Shows the values as text the user can't change.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Product;
# fn form(form: Form<Product>) -> Form<Product> { form.components((
KeyValue::new(Product::specifications)
    .without_adding()
    .without_deleting()
    .without_editing_keys()
# ,)) }
# fn main() {}
```

## Testing

Send the pairs as a map with [`FormData`](../testing/forms.md), then read the record back:

```rust,no_run,test_harness {title="tests/products.rs"}
use std::collections::BTreeMap;

use app::admin::resources::ProductResource;
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn specifications_are_saved(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;
    let specifications = BTreeMap::from([
        ("Battery".to_owned(), "30 hours".to_owned()),
        ("Weight".to_owned(), "250 g".to_owned()),
    ]);

    app.halogen()
        .update::<ProductResource>(
            &product.slug,
            FormData::new()
                .set(Product::specifications, Some(Json(specifications.clone()))),
        )
        .acting_as(&admin)
        .await
        .assert_redirect_contains("/edit");
    let saved = Product::find(product.id).await?.expect("the product");
    assert_eq!(saved.specifications, Some(Json(specifications)));
    Ok(())
}
```

## See also

- Reference: [`TagsInput`](tags-input.md), for a list of single texts
- Reference: [`Repeater`](repeater.md), for pairs in an order, or items of more fields
- Reference: [`KeyValueEntry`](../infolists/key-value-entry.md), which shows the pairs on a View page
- Testing: [Test forms](../testing/forms.md)
- [`KeyValue` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html)
