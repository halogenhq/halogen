---
title: KeyValueEntry
description: Display text by key, a JSON map or a list of pairs in its order, as a read-only table with configurable column headings.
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

`KeyValueEntry` turns text by key into a read-only table with one row per pair.

## Usage

In `Infolist<Product>`, bind the entry to `Product::specifications`. Give the first column the heading **Specification** and span the full grid. An empty map displays **No specifications**.

::include[../../../rust/examples/shop/docs/infolists/src/key_value_entry.rs#infolists/key-value-entry/1]{meta='title="src/admin/resources/products.rs" preview="A product’s specifications as a table of keys and values for its weight, battery and Bluetooth version."'}

**Binds to:** `Json<BTreeMap<String, String>>`, `Json<Vec<(String, String)>>`, or the `Option` of either. A map's rows follow the order of its keys, and a list's rows the order of its pairs, as a [KeyValue](../forms/key-value.md#pairs-in-order) field over the column keeps them.

**Compiles only on:** columns whose values implement `TextMap`. A product description holds optional text, so it can't supply the rows.

<details>
<summary>Why a description fails the bound</summary>

::include[../../../rust/examples/shop/tests/compile_fail/infolists/key_value_entry/usage_2.rs#infolists/key-value-entry/2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Key heading](#key_label) | `key_label` | `impl Into<Label>` | Name the left column. |
| [Value heading](#value_label) | `value_label` | `impl Into<Label>` | Name the right column. |

Set the table's label, span and empty state through [entry options](entry-basics.md).

## Headers

Headings describe the pairs, in words or by a [catalog key](../../panels/languages.md#label-your-own-fields-from-a-catalog). They leave the keys and values intact. Without a placeholder an empty column displays a dash.

### Key heading [#key_label]

`KeyValueEntry::key_label` replaces the translated **Key** heading. In the product example, a key such as **Weight** appears under **Specification**.

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.key_label)

### Value heading [#value_label]

`KeyValueEntry::value_label` replaces **Value**. Put this entry in the product infolist's component tuple to pair **Specification** with **Detail**. An empty value cell displays a dash.

::include[../../../rust/examples/shop/docs/infolists/src/key_value_entry.rs#infolists/key-value-entry/4]{meta='title="src/admin/resources/products.rs" preview="A Specifications table with Specification and Detail headings, listing the headphones’ battery of 40 hours, Bluetooth 5.3 and weight of 250 g."'}

[API reference](https://docs.rs/halogen/latest/halogen/entries/struct.KeyValueEntry.html#method.value_label)

## Testing

The [View test](../testing/resources.md) saves a `BTreeMap` with one pair and requests the product by slug. `assert_infolist_entry_state` checks that `Weight` maps to `250 g` before the browser adds the headings. Over a list of pairs, the state is a list of `[key, value]` pairs in their order.

::include[../../../rust/examples/shop/docs/infolists/tests/samples/key_value_entry.rs#infolists/key-value-entry/5]{meta='title="tests/product_view.rs"'}

## See also

- How-to: [Add a View page](../../resources/pages.md#view-page)
- Reference: [Entry basics](entry-basics.md)
- Explanation: [Infolists](index.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
