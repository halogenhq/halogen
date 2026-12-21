---
title: KeyValue
description: KeyValue edits text by key in rows of keys and values, as a map or as pairs that keep the order the user gives them.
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

`KeyValue` lets the user edit text by key, one row for each key and its value.

## Usage

`ProductResource` gives specifications a full row below the category select. Each pair describes a product detail such as a weight of 250 g.

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/key_value.rs#forms/key-value/1]{meta='title="src/admin/resources/products.rs" preview="A product’s form ending in its specifications as rows of keys and values, such as Weight and 250 g."'}

**Binds to:** `Json<BTreeMap<String, String>>`, `Json<Vec<(String, String)>>`, or the `Option` of either. A map lists its rows in the order of its keys. A list of pairs keeps the order of its rows, which the user changes, as [Pairs in order](#pairs-in-order) shows.

**Compiles only on:** columns implementing `TextMap`. Create starts empty. The browser leaves out a row with a blank key, and writes a repeated key once, at its first row's place with its last row's value.

::include[../../../rust/examples/shop/tests/compile_fail/forms/key_value/description.rs#forms/key-value/description]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
```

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
| [Move buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | None | Move a row of a list of pairs up and down with buttons. |

[Field basics](field-basics.md) covers the label and access for the whole field.

## Labels

Column labels say what each half of a row holds. Placeholders give examples until the user types. Each takes words or a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog).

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

These settings control editing in the browser. Use [field authorization](../../users-and-access/authorization.md#field-authorization) to keep a user from writing the field at all.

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

## Pairs in order

A `Json<Vec<(String, String)>>` column keeps the pairs in the order of their rows, and the form sends them as a list of `[key, value]` pairs, such as `[["Monday to Friday", "9:00 to 18:00"], ["Saturday", "10:00 to 14:00"]]`. A pair that isn't two strings fails the whole field, with one error under the field's own path, `support_hours`, where the page shows it. Each row then starts with a handle, named **Reorder** and the row's key:

- A pointer drags the row by its handle.
- On a focused handle, Space or Enter picks the row up, the arrow keys, Home and End move it, and Space or Enter drops it. Escape or Tab puts it back where it was.
- A screen reader hears each step, in the panel's language, and the focus stays on the handle.

A map has no handles. PostgreSQL's `jsonb` and MySQL's `JSON` store an object's keys in an order of their own, so an order that the user chose wouldn't survive a save. A disabled or read-only field shows its pairs in order without the handles.

### Move buttons [#reorderable_with_buttons]

`reorderable_with_buttons` adds buttons that move a row up and down, beside its handle, for a user who moves a row by a step or two. The store's support hours list the days in the order of the week:

::include[../../../rust/examples/shop/docs/forms-rich-fields/src/key_value.rs#forms/key-value/support-hours]{meta='title="src/admin/pages/settings.rs" preview="Support hours as rows of Days and Hours, Monday to Friday, Saturday and Sunday, each with a handle, up and down buttons and a delete button."'}

The method compiles only on a list of pairs. On a map, the compiler reports that the pairs of the column keep no order.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.KeyValue.html#method.reorderable_with_buttons)

## Testing

With the map on the registered product form, the [test](../testing/forms.md) builds a `BTreeMap` for battery life and weight. It submits `Some(Json(...))`, checks the Edit redirect and compares the stored map after reloading. A list of pairs takes a `Vec<(String, String)>` in the same place, and comparing it checks the order too.

::include[../../../rust/examples/shop/docs/forms-rich-fields/tests/samples/key_value.rs#forms/key-value/4]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
