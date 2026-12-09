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

`KeyValue` edits text pairs in rows and stores them as one JSON object.

![A product's specifications: rows of keys and values, "Weight" and "250 g", "Battery" and "30 hours", with a button that adds a row](/previews/forms/key-value.png)

## Usage

A product's specifications can have different keys for each product:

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

Create forms start with an empty map. Each row has a key input and a value input. Rows with blank keys are omitted from the submitted object; if keys repeat, the last value wins. The map does not preserve row order. Use a [`Repeater`](repeater.md) when order matters.

**Binds to:** `Json<BTreeMap<String, String>>` and its `Option` equivalent.

**Compiles only on:** text-map columns.

<details>
<summary>A key-value editor bound to a list column</summary>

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

`KeyValue` also takes every [field option](field-basics.md) and [validation rule](validation.md).

## Labels

### `key_label`

Replaces the **Key** column heading.

[`key_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_label)

### `value_label`

Replaces the **Value** column heading.

[`value_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_label)

### `key_placeholder`

Supplies placeholder text for an empty key input.

[`key_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_placeholder)

### `value_placeholder`

Supplies placeholder text for an empty value input.

[`value_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_placeholder)

## What the user may change

These options control the browser's editing interface. The server accepts submitted pairs independently of them. Enforce a required set of keys through the resource's [rules](validation.md).

### `without_adding`

Hides the button for adding rows.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_adding)

### `without_deleting`

Hides each row's delete button.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_deleting)

### `without_editing_keys`

Makes stored key inputs read-only. A row added in the browser still accepts its initial key.

[`without_editing_keys` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_keys)

### `without_editing_values`

Makes value inputs read-only.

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

[`without_editing_values` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_values)

## Testing

Submit a map with [`FormData`](../testing/forms.md), then reload the product and compare its specifications:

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
