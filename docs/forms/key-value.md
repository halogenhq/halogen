---
title: Key-Value
description: Let your team edit a list of names and their values.
---

## Introduction

A key-value field lets your team edit pairs of text in two columns. It suits data whose names differ from one record to the next, such as a product's specifications:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-1]{meta='title="src/admin/resources/products.rs" preview="A Specifications field with rows for Battery, Bluetooth and Weight."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/resource.go#forms/tags-input/key-value-1]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/KeyValue/ProductResource.php#forms/tags-input/key-value-1]{meta='title="app/Admin/ProductResource.php"'}

The pairs are saved as a JSON object, such as `{"Weight": "250 g"}`. :rust[The column's type is `Json<BTreeMap<String, String>>`, or an `Option` of it.]:go[The field's type is `db.JSON[map[string]string]`, or a pointer to it.]:php[In your model, cast the column to `array`.]

A row without a key isn't saved. If two rows have the same key, the last one is saved. The form says so on the row.

:::php
If a record already holds a number, such as `{"weight": 250}`, it stays a number until someone types another value. If it holds a list or an object, your team can read the pairs but not change them.
:::

:::rust
If the column has another type, the compiler tells you which types the field takes:

::include[../../rust/examples/shop/tests/compile_fail/forms/tags_input/key_value_description.rs#forms/tags-input/key-value-description]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
  = note: `KeyValue` takes a `Json<BTreeMap<String, String>>` column, a `Json<Vec<(String, String)>>` that keeps the pairs' order, or an `Option` of one
```
:::

:::go
If the field has another type, the panel doesn't start.
:::

:::php
If the column has another type, the panel doesn't start.
:::

If each row needs more than two inputs, or a number or a date, use a [repeater](repeater.md). Like every field, a key-value field has methods for its [label, help and required mark](fields.md).

## Naming the columns

By default, the two columns are named "Key" and "Value". You may choose clearer words using :rust[`key_label` and `value_label`]:go[`KeyLabel` and `ValueLabel`]:php[`keyLabel` and `valueLabel`].

To show an example in empty inputs, use :rust[`key_placeholder` and `value_placeholder`]:go[`KeyPlaceholder` and `ValuePlaceholder`]:php[`keyPlaceholder` and `valuePlaceholder`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-labels]{meta='title="src/admin/resources/products.rs" preview="Columns headed Specification and Detail, with an empty row suggesting Weight and 250 g."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-labels]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/key-value.php#forms/tags-input/key-value-labels]{meta='title="app/Admin/ProductResource.php"'}

## Limiting what your team may change

### Keeping the same keys

Sometimes your application decides the keys and your team only fills in the values. Three methods help with this:

- :rust[`without_adding`]:go[`WithoutAdding`]:php[`withoutAdding`] removes the button that adds a row.
- :rust[`without_deleting`]:go[`WithoutDeleting`]:php[`withoutDeleting`] removes the buttons that delete one.
- :rust[`without_editing_keys`]:go[`WithoutEditingKeys`]:php[`withoutEditingKeys`] locks the keys.

You may use them together, as here, or each one on its own:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-3]{meta='title="src/admin/resources/products.rs" preview="Rows whose keys are locked, without buttons to add or delete a row."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-3]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/key-value.php#forms/tags-input/key-value-3]{meta='title="app/Admin/ProductResource.php"'}

If your team can still add rows, they may type a key in the rows they add.

### Keeping the same values

To lock the values instead, use :rust[`without_editing_values`]:go[`WithoutEditingValues`]:php[`withoutEditingValues`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-fixed-values]{meta='title="src/admin/resources/products.rs" preview="Rows whose values are locked, with keys that can be edited."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-fixed-values]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/key-value.php#forms/tags-input/key-value-fixed-values]{meta='title="app/Admin/ProductResource.php"'}

:::warning
These four methods only change the form. The server still accepts other keys and values. To check the pairs, add a [validation rule](validation.md). To decide who may change the field at all, use :rust[`editable_for`]:go[`EditableFor`]:php[`editableFor`] as on [any field](fields.md#deciding-who-may-see-or-change-a-field).
:::

## Keeping the rows in order [#pairs-in-order]

A JSON object doesn't keep the order of its keys. If the order matters, save the pairs as a list. :rust[Give the column the type `Json<Vec<(String, String)>>`.]:go[Give the field the type `db.JSON[[][2]string]`.]:php[Call the `reorderable` method, and the column holds a list such as `[["Monday", "9 to 5"]]`.]

Your team may then drag the rows by their handles, press the buttons that move a row up or down, or move it from the keyboard with Space and the arrow keys. On a narrow screen, the buttons of a row are in its menu:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/tags_input/key_value.rs#forms/tags-input/key-value-support-hours]{meta='title="src/admin/pages/settings.rs" preview="Support hours in order, with a handle and two arrow buttons on each row."'}

::include[../../go/examples/shop/docs/forms/tags-input/key-value/admin/products.go#forms/tags-input/key-value-support-hours]{meta='title="admin/settings.go"'}

::include[../../php/examples/shop/docs/forms/key-value.php#forms/tags-input/key-value-support-hours]{meta='title="app/Admin/SettingResource.php"'}

You may leave out the buttons using :rust[`without_reordering_buttons`]:go[`WithoutReorderingButtons`]:php[`withoutReorderingButtons`]. Some people can't drag, so only do this if the order hardly matters.:rust[ The method only compiles on a list of pairs.]:go[ If you call it on a map, the panel doesn't start.]

## Available methods

A key-value field also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Pairs | `KeyValue::new` | `NewKeyValue` | `KeyValue::make` | Edit pairs of text. |
| Headings | `key_label`, `value_label` | `KeyLabel`, `ValueLabel` | `keyLabel`, `valueLabel` | Name the two columns. |
| Examples | `key_placeholder`, `value_placeholder` | `KeyPlaceholder`, `ValuePlaceholder` | `keyPlaceholder`, `valuePlaceholder` | Fill empty inputs with an example. |
| Rows | `without_adding`, `without_deleting` | `WithoutAdding`, `WithoutDeleting` | `withoutAdding`, `withoutDeleting` | Remove the buttons that add or delete rows. |
| Inputs | `without_editing_keys`, `without_editing_values` | `WithoutEditingKeys`, `WithoutEditingValues` | `withoutEditingKeys`, `withoutEditingValues` | Lock the keys or the values in the form. |
| Order | `without_reordering_buttons` | `WithoutReorderingButtons` | `reorderable`, `withoutReorderingButtons` | Keep the rows in order, or move them by their handles alone. |
