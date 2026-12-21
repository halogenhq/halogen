---
title: KeyValueEntry
description: Display text by key, a JSON map or a list of pairs in its order, as a read-only table with configurable column headings.
type: reference
related:
  - infolists/entry-basics
  - forms/tags-input
  - infolists/code-entry
  - testing/resources
prerequisites:
  - infolists
filament: KeyValueEntry
---

`KeyValueEntry` presents text by key as a read-only table of two columns, one row per pair.

## Usage

Show a product's specifications under a heading that names what the keys hold:

::include[../../../go/examples/shop/docs/infolists/key-value-entry/admin/products.go#infolists/key-value-entry/1]{meta='title="admin/products.go"'}

`Resource.Infolist` takes the function, as [Add a View page](../resources/view-page.md) shows.

**Binds to:** a `db.JSON[map[string]string]` field or a `db.JSON[[][2]string]` field, and a pointer to either for a nullable column. A map's rows follow the order of its keys, and a list's rows the order of its pairs, as a [KeyValue](../../forms/tags-input.md#pairs-in-order) field over the column keeps them. A text field holds no pairs.

**Checked at boot:** the field's type.

<details>
<summary>A <code>KeyValueEntry</code> on a text column</summary>

`laravel.New` returns, for Shop's products with a `KeyValueEntry` over their description, a `*string`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its infolist: the infolist's component 1: the description entry shows pairs of text, which its column, of type *string, doesn't hold: use a db.JSON[map[string]string], or a db.JSON[[][2]string] that keeps their order
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Key heading](#key_label) | `KeyLabel` | `string` or an `i18n.Label` | Labels the key column. |
| [Value heading](#value_label) | `ValueLabel` | `string` or an `i18n.Label` | Labels the value column. |

[Entry basics](entry-basics.md) covers the table's label, span and empty state, which every entry shares.

## Headers

Each pair is one row, and no pairs show the entry's placeholder or a dash. Name the headings for what the pairs hold, in words or with a label of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Key heading [#key_label]

`KeyLabel` sets the heading of the keys. Without it, the heading is the catalog's **Key**.

[`KeyValueEntry.KeyLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#KeyValueEntry.KeyLabel)

### Value heading [#value_label]

`ValueLabel` sets the heading of the values. Without it, the heading is the catalog's **Value**. An empty value shows a dash.

::include[../../../go/examples/shop/docs/infolists/key-value-entry/admin/products.go#infolists/key-value-entry/4]{meta='title="admin/products.go"'}

[`KeyValueEntry.ValueLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/entries#KeyValueEntry.ValueLabel)

## Testing

Compare the map with `AssertInfolistEntryState`, which reads the stored pairs before the browser draws their rows. Over a list of pairs, the state is a list of `[key, value]` pairs in their order.

::include[../../../go/examples/shop/docs/infolists/key-value-entry/tests/products_test.go#infolists/key-value-entry/5]{meta='title="tests/products_test.go"'}

`halogentest.ReadInfolist` checks the View page against the contract before its assertions run.

## See also

- How-to: [Add a View page](../resources/view-page.md)
- Reference: [Entry basics](entry-basics.md)
- Reference: [KeyValue](../../forms/tags-input.md#key-value)
- Testing: [Test resource pages and writes](../testing/resources.md)
