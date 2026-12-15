---
title: KeyValueEntry
description: Display a JSON map of text as a read-only table with configurable column headings.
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

`KeyValueEntry` presents a JSON map of text as a two-column read-only table.

## Usage

Show a product's specifications with a heading that names what the keys hold:

::include[../../../go/examples/shop/docs/infolists/key-value-entry/admin/products.go#infolists/key-value-entry/1]{meta='title="admin/products.go"'}

`Resource.Infolist` takes the function, as [Add a View page](../resources/view-page.md) shows.

**Binds to:** a `db.JSON[map[string]string]` field, and a pointer to one for a nullable column. A text field isn't a map.

**Checked at boot:** the field's type.

<details>
<summary>A <code>KeyValueEntry</code> on a text column</summary>

`laravel.New` returns, for Shop's products with a `KeyValueEntry` over their description, a `*string`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the description entry shows pairs of text, which its column, of type *string, doesn't hold: use a db.JSON[map[string]string]
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Key heading](#key_label) | `KeyLabel` | `string` or an `i18n.Label` | Labels the key column. |
| [Value heading](#value_label) | `ValueLabel` | `string` or an `i18n.Label` | Labels the value column. |

`Label`, `Placeholder`, `ColumnSpanFull` and the other setters that every entry shares are in the [entries package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/entries).

## Headers

An empty map shows its placeholder or a dash. Each pair of a map is one row. Name the headings for what the map holds, in words or with a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog).

### Key heading [#key_label]

`KeyLabel` sets the heading of the map's keys. Without it, the heading is the catalog's **Key**.

[`KeyValueEntry.KeyLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#KeyValueEntry.KeyLabel)

### Value heading [#value_label]

`ValueLabel` sets the heading of the map's values. Without it, the heading is the catalog's **Value**. An empty value shows a dash.

::include[../../../go/examples/shop/docs/infolists/key-value-entry/admin/products.go#infolists/key-value-entry/4]{meta='title="admin/products.go"'}

[`KeyValueEntry.ValueLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#KeyValueEntry.ValueLabel)

## Testing

Compare the map with `AssertInfolistEntryState`, which reads the stored pairs before the browser draws their rows:

::include[../../../go/examples/shop/docs/infolists/key-value-entry/tests/products_test.go#infolists/key-value-entry/5]{meta='title="tests/products_test.go"'}

`halogentest.ReadInfolist` checks the View page against the contract before its assertions run.

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [KeyValue](../forms/key-value.md)
- Reference: [CodeEntry](code-entry.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
