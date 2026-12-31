# Key-Value

Let your team edit a list of names and their values.

## Introduction

A key-value field lets your team edit pairs of text in two columns. It suits data whose names differ from one record to the next, such as a product's specifications:

```rs title="src/admin/resources/products.rs" preview="A Specifications field with rows for Battery, Bluetooth and Weight."
use halogen::form::{Form, KeyValue};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([KeyValue::new(Product::specifications)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

The pairs are saved as a JSON object, such as `{"Weight": "250 g"}`. The column's type is `Json<BTreeMap<String, String>>`, or an `Option` of it.

A row without a key isn't saved. If two rows have the same key, the last one is saved. The form says so on the row.

If the column has another type, the compiler tells you which types the field takes:

```rust,compile_fail title="src/admin/resources/products.rs"
use halogen::form::{Form, KeyValue};

use crate::models::Product;

fn form(form: Form<Product>) -> Form<Product> {
    form.components([KeyValue::new(Product::description)])
}
```

The compiler reports:

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
  = note: `KeyValue` takes a `Json<BTreeMap<String, String>>` column, a `Json<Vec<(String, String)>>` that keeps the pairs' order, or an `Option` of one
```

If each row needs more than two inputs, or a number or a date, use a [repeater](repeater.md). Like every field, a key-value field has methods for its [label, help and required mark](fields.md).

## Naming the columns

By default, the two columns are named "Key" and "Value". You may choose clearer words using `key_label` and `value_label`.

To show an example in empty inputs, use `key_placeholder` and `value_placeholder`:

```rs title="src/admin/resources/products.rs" preview="Columns headed Specification and Detail, with an empty row suggesting Weight and 250 g."
KeyValue::new(Product::specifications)
    .key_label("Specification")
    .value_label("Detail")
    .key_placeholder("Weight")
    .value_placeholder("250 g"),
```

## Limiting what your team may change

### Keeping the same keys

Sometimes your application decides the keys and your team only fills in the values. Three methods help with this:

- `without_adding` removes the button that adds a row.
- `without_deleting` removes the buttons that delete one.
- `without_editing_keys` locks the keys.

You may use them together, as here, or each one on its own:

```rs title="src/admin/resources/products.rs" preview="Rows whose keys are locked, without buttons to add or delete a row."
KeyValue::new(Product::specifications)
    .without_adding()
    .without_deleting()
    .without_editing_keys(),
```

If your team can still add rows, they may type a key in the rows they add.

### Keeping the same values

To lock the values instead, use `without_editing_values`:

```rs title="src/admin/resources/products.rs" preview="Rows whose values are locked, with keys that can be edited."
KeyValue::new(Product::specifications).without_editing_values(),
```

:::warning
These four methods only change the form. The server still accepts other keys and values. To check the pairs, add a [validation rule](validation.md). To decide who may change the field at all, use `editable_for` as on [any field](fields.md#deciding-who-may-see-or-change-a-field).
:::

## Keeping the rows in order

A JSON object doesn't keep the order of its keys. If the order matters, save the pairs as a list. Give the column the type `Json<Vec<(String, String)>>`.

Your team may then drag the rows by their handles, press the buttons that move a row up or down, or move it from the keyboard with Space and the arrow keys. On a narrow screen, the buttons of a row are in its menu:

```rs title="src/admin/pages/settings.rs" preview="Support hours in order, with a handle and two arrow buttons on each row."
KeyValue::new(Setting::support_hours)
    .key_label("Days")
    .value_label("Hours"),
```

You may leave out the buttons using `without_reordering_buttons`. Some people can't drag, so only do this if the order hardly matters. The method only compiles on a list of pairs.

## Available methods

A key-value field also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Pairs | `KeyValue::new` | Edit pairs of text. |
| Headings | `key_label`, `value_label` | Name the two columns. |
| Examples | `key_placeholder`, `value_placeholder` | Fill empty inputs with an example. |
| Rows | `without_adding`, `without_deleting` | Remove the buttons that add or delete rows. |
| Inputs | `without_editing_keys`, `without_editing_values` | Lock the keys or the values in the form. |
| Order | `without_reordering_buttons` | Keep the rows in order, or move them by their handles alone. |
