---
title: Code & Key-Value Entries
description: Show JSON with its syntax highlighted, or a product's specifications as a table of two columns.
type: reference
related:
  - infolists/entries
  - forms/key-value
  - infolists/text-entry
filament: KeyValueEntry
api:
  rust: halogen::entries::KeyValueEntry
  go: halogenhq.dev/halogen/entries.KeyValueEntry
---

## Introduction

A code entry shows text the way a programmer reads it. A key-value entry shows a set of names and values as a table. For example, the shop shows the data a product page sends to search engines and the product's specifications.

## Showing code

Pass the field to :rust[`CodeEntry::new`]:go[`entries.NewCodeEntry`] and name its language using :rust[`language`]:go[`Language`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/code_entry.rs#infolists/icon-entry/code-entry-1]{meta='title="src/admin/resources/products.rs" preview="Highlighted JSON with the product’s type, brand and barcode."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/code_entry.go#infolists/icon-entry/code-entry-1]{meta='title="admin/products.go"'}

JSON is the only language that Halogen highlights. Without a language, the entry shows plain text in a monospace font.

The field may hold text or a JSON value. The entry keeps text exactly as you stored it, including its line breaks and spaces. It indents a JSON value for you.

### Copying the code

You may add a copy button using :rust[`copyable`]:go[`Copyable`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/code_entry.rs#infolists/code-and-key-value-entries/copyable]{meta='title="src/admin/resources/products.rs" preview="Highlighted JSON beside a copy button."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/code_entry.go#infolists/code-and-key-value-entries/copyable]{meta='title="admin/products.go"'}

## Showing keys and values

Pass a field that holds a map of text to :rust[`KeyValueEntry::new`]:go[`entries.NewKeyValueEntry`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/key_value_entry.rs#infolists/icon-entry/key-value-entry-1]{meta='title="src/admin/resources/products.rs" preview="A table with Battery, Bluetooth and Weight beside their values under the headings Key and Value."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/key_value_entry.go#infolists/icon-entry/key-value-entry-1]{meta='title="admin/products.go"'}

:::rust
The column holds the map as JSON, such as `Json<BTreeMap<String, String>>`. If the order of the rows matters, store a list of pairs, such as `Json<Vec<(String, String)>>`.
:::

:::go
The field holds the map as JSON, such as `db.JSON[map[string]string]`. If the order of the rows matters, store a list of pairs, such as `db.JSON[[][2]string]`.
:::

A key without a value shows a dash. To let your team edit the same pairs, use a [key-value field](../forms/key-value.md).

### Naming the columns

By default, the headings are Key and Value. You may change them using :rust[`key_label`]:go[`KeyLabel`] and :rust[`value_label`]:go[`ValueLabel`]:

::include[../../rust/examples/shop/docs/infolists/src/icon_entry/key_value_entry.rs#infolists/icon-entry/key-value-entry-4]{meta='title="src/admin/resources/products.rs" preview="The same table under the headings Specification and Detail."'}

::include[../../go/examples/shop/docs/infolists/icon-entry/admin/key_value_entry.go#infolists/icon-entry/key-value-entry-4]{meta='title="admin/products.go"'}

:::rust
The compiler rejects a column that holds plain text, such as a description:

::include[../../rust/examples/shop/tests/compile_fail/infolists/icon_entry/key_value_entry_usage_2.rs#infolists/icon-entry/key-value-entry-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a key-value field can't edit a column of type `Option<String>`
```
:::

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Code | `CodeEntry::new` | `NewCodeEntry` | Show text or a JSON value as code. |
| Language | `language` | `Language` | Highlight JSON. |
| Copy | `copyable` | `Copyable` | Copy the code. |
| Keys and values | `KeyValueEntry::new` | `NewKeyValueEntry` | Show a map or a list of pairs as a table. |
| Headings | `key_label`, `value_label` | `KeyLabel`, `ValueLabel` | Replace Key and Value. |
