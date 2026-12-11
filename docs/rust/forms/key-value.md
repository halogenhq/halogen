---
title: KeyValue
description: KeyValue edits a map through rows of keys and values.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: KeyValue
---

`KeyValue` edits a map through rows of keys and values.

## Usage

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

**Binds to:** `Json<BTreeMap<String, String>>` and its nullable variant.

**Compiles only on:** `TextMap` columns. Create starts with no pairs. The browser omits blank keys and keeps the last row when a key repeats. Map storage does not preserve row order; use a repeater for ordered items.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Key column label](#key_label) | `key_label` | `impl Into<String>` | Replace the key column’s label. |
| [Value column label](#value_label) | `value_label` | `impl Into<String>` | Replace the value column’s label. |
| [Empty key hint](#key_placeholder) | `key_placeholder` | `impl Into<String>` | Show example text in an empty key input without storing that text. |
| [Empty value hint](#value_placeholder) | `value_placeholder` | `impl Into<String>` | Show example text in an empty value input without storing that text. |
| [Insertion controls](#without_adding) | `without_adding` | — | Remove controls that add items. |
| [Removal controls](#without_deleting) | `without_deleting` | — | Remove deletion controls. |
| [Fixed keys](#without_editing_keys) | `without_editing_keys` | — | Make existing keys read-only while leaving their values editable. |
| [Fixed values](#without_editing_values) | `without_editing_values` | — | Make values read-only while leaving keys editable. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Labels

Labels name the control and helper text explains the expected value.

### Key column label [#key_label]

Replace the key column’s label. The default is Key.

[`key_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_label)

### Value column label [#value_label]

Replace the value column’s label. The default is Value.

[`value_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_label)

### Empty key hint [#key_placeholder]

Show example text in an empty key input without storing that text.

[`key_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_placeholder)

### Empty value hint [#value_placeholder]

Show example text in an empty value input without storing that text.

[`value_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_placeholder)

## What the user may change

The following controls limit editing in the browser. Read-only field access is the server boundary when the entire map must stay unchanged.

### Insertion controls [#without_adding]

Remove controls that add items. Use a maximum-count rule to constrain submitted values independently.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_adding)

### Removal controls [#without_deleting]

Remove deletion controls. This presentation option does not replace server count rules or field authorization.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_deleting)

### Fixed keys [#without_editing_keys]

Make existing keys read-only while leaving their values editable.

[`without_editing_keys` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_keys)

### Fixed values [#without_editing_values]

Make values read-only while leaving keys editable.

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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
