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

`KeyValue` lets the user edit a map one key and value at a time.

## Usage

`ProductResource` gives specifications a full row below the category select. Each pair describes a product detail such as a weight of 250 g.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/key_value.rs#forms/key-value/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its specifications as rows of keys and values, such as Weight and 250 g."'}

**Binds to:** `Json<BTreeMap<String, String>>` or its nullable form.

**Compiles only on:** columns implementing `TextMap`. Create starts empty. The browser skips blank keys and keeps the last row for a repeated key. Use a [repeater](repeater.md) when order matters.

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
| [Key column label](#key_label) | `key_label` | `impl Into<Label>` | Name the first column. |
| [Value column label](#value_label) | `value_label` | `impl Into<Label>` | Name the second column. |
| [Empty key hint](#key_placeholder) | `key_placeholder` | `impl Into<Label>` | Suggest a key. |
| [Empty value hint](#value_placeholder) | `value_placeholder` | `impl Into<Label>` | Suggest a value. |
| [Insertion controls](#without_adding) | `without_adding` | None | Hide the add control. |
| [Removal controls](#without_deleting) | `without_deleting` | None | Hide row removal. |
| [Fixed keys](#without_editing_keys) | `without_editing_keys` | None | Lock key inputs. |
| [Fixed values](#without_editing_values) | `without_editing_values` | None | Lock value inputs. |

[Field basics](field-basics.md) covers the label and access for the entire map.

## Labels

Use column labels to explain what each half of a row holds. Placeholders give examples until the user types. Each takes words or a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Key column label [#key_label]

`KeyValue::key_label` changes **Key** to **Specification** in the product form.

[`key_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_label)

### Value column label [#value_label]

`value_label` changes **Value** when the second column needs a more specific name.

[`value_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_label)

### Empty key hint [#key_placeholder]

`key_placeholder` shows **Weight** in a blank first cell. The hint doesn't create a key.

[`key_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.key_placeholder)

### Empty value hint [#value_placeholder]

`value_placeholder` shows **250 g** to suggest the expected units without filling the value.

[`value_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.value_placeholder)

## What the user may change

These settings control editing in the browser. Use [field authorization](field-authorization.md) to prevent writes to the entire map.

### Insertion controls [#without_adding]

`without_adding` hides the button for inserting another pair.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_adding)

### Removal controls [#without_deleting]

`without_deleting` keeps users from removing a row with the form controls.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_deleting)

### Fixed keys [#without_editing_keys]

To let the team update only existing specification values, combine `without_editing_keys` with the options that hide insertion and removal.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/key_value.rs#forms/key-value/3]{meta='preview="A Specifications list whose keys Weight, Battery and Bluetooth are locked beside their editable values, with no add or delete buttons."'}

[`without_editing_keys` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_keys)

### Fixed values [#without_editing_values]

`without_editing_values` locks the second column. Leave key editing enabled if users should be able to rename specifications.

[`without_editing_values` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.without_editing_values)

## Testing

With the map on the registered product form, the [test](../testing/forms.md) builds a `BTreeMap` for battery life and weight. It submits `Some(Json(...))`, checks the Edit redirect and compares the stored map after reloading.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/key_value.rs#forms/key-value/4]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
