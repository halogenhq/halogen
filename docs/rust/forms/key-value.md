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
---

`KeyValue` edits a JSON object through rows of text keys and values.

## Usage

Use a map for product specifications whose names vary between products:

```rust,standalone_crate {title="src/admin/resources/products.rs" preview="A product's form ending in its specifications as rows of keys and values, such as Weight and 250 g."}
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

Create forms begin with no pairs. Each added row contains a key and a value. Blank keys are excluded from the submitted object, and the last row wins when keys repeat. Map storage does not retain row order; choose a [`Repeater`](repeater.md) for ordered items.

**Binds to:** `Json<BTreeMap<String, String>>` or `Option<Json<BTreeMap<String, String>>>`.

**Compiles only on:** maps of text values.

<details>
<summary>Compiler rejection</summary>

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
| [`without_editing_keys`](#without_editing_keys) | | Makes stored key inputs read-only |
| [`without_editing_values`](#without_editing_values) | | Makes value inputs read-only |

Labels, placement and access use the shared [field options](field-basics.md). Add [validation rules](validation.md) to constrain the submitted map.

## Labels

### `key_label`

`KeyValue::key_label` supplies the heading over the key inputs, replacing **Key**.

[`key_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_label)

### `value_label`

`KeyValue::value_label` supplies the heading over the value inputs, replacing **Value**.

[`value_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_label)

### `key_placeholder`

`KeyValue::key_placeholder` displays a prompt inside an empty key input.

[`key_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_placeholder)

### `value_placeholder`

`KeyValue::value_placeholder` displays a prompt inside an empty value input.

[`value_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_placeholder)

## What the user may change

Editing controls affect the browser interface. They do not constrain submitted pairs on the server. Use the resource's [rules](validation.md) to require a particular set of keys.

### `without_adding`

`KeyValue::without_adding` removes the add-row button so users work with the existing rows.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_adding)

### `without_deleting`

`KeyValue::without_deleting` removes the delete control from every row.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_deleting)

### `without_editing_keys`

`KeyValue::without_editing_keys` locks keys loaded from storage. A row added in the browser still accepts a key.

[`without_editing_keys` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_keys)

### `without_editing_values`

`KeyValue::without_editing_values` makes the value inputs read-only. To keep a set of editable values under fixed keys, combine the other editing controls in the resource's `form`:

```rust,standalone_crate {preview="A Specifications list whose keys Weight, Battery and Bluetooth are locked beside their editable values, with no add or delete buttons."}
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

[`without_editing_values` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_values)

## Testing

Send the map with [`FormData`](../testing/forms.md), reload the product and compare the stored specifications:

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
