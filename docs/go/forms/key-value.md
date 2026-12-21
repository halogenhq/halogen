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

`KeyValue` edits text by key, one row for each key and its value.

## Usage

`form.NewKeyValue` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/key-value/admin/products.go#forms/key-value/1]{meta='title="admin/products.go"'}

**Binds to:** a `db.JSON[map[string]string]` field or a `db.JSON[[][2]string]` field, and a pointer to either for a nullable column. A map lists its rows in the order of its keys. A list of pairs keeps the order of its rows, which the user changes, as [Pairs in order](#pairs-in-order) shows.

**Checked at boot:** the field's type. Create starts with no pairs. The browser leaves out a row with a blank key, and writes a repeated key once, at its first row's place with its last row's value.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a key-value field over a customer's newsletters, a `db.JSON[[]Newsletter]`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the newsletters field edits pairs of text, which its column, of type *db.JSON[[]shop/models.Newsletter], can't hold: use a db.JSON[map[string]string], or a db.JSON[[][2]string] that keeps their order
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Key column label](#key_label) | `KeyLabel` | `string` or an `i18n.Label` | Replace the key column's label. |
| [Value column label](#value_label) | `ValueLabel` | `string` or an `i18n.Label` | Replace the value column's label. |
| [Empty key hint](#key_placeholder) | `KeyPlaceholder` | `string` or an `i18n.Label` | Show example text in an empty key input. |
| [Empty value hint](#value_placeholder) | `ValuePlaceholder` | `string` or an `i18n.Label` | Show example text in an empty value input. |
| [Insertion controls](#without_adding) | `WithoutAdding` | None | Remove the controls that add rows. |
| [Removal controls](#without_deleting) | `WithoutDeleting` | None | Remove the controls that delete rows. |
| [Fixed keys](#without_editing_keys) | `WithoutEditingKeys` | None | Make existing keys read-only and leave their values editable. |
| [Fixed values](#without_editing_values) | `WithoutEditingValues` | None | Make values read-only and leave keys editable. |
| [Move buttons](#reorderable_with_buttons) | `ReorderableWithButtons` | None | Move a row of a list of pairs up and down with buttons. |

[Field basics](field-basics.md) covers the label and access of the whole field. `Rules` adds any of Laravel Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Labels

Column labels say what each half of a row holds, and hints give examples until the user types. Each takes words or a label of one of your [catalogs](../../panels/languages.md#label-your-own-fields-from-a-catalog).

### Key column label [#key_label]

`KeyLabel` replaces the key column's label, which is **Key** by default.

[`KeyValue.KeyLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.KeyLabel)

### Value column label [#value_label]

`ValueLabel` replaces the value column's label, which is **Value** by default.

[`KeyValue.ValueLabel` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.ValueLabel)

### Empty key hint [#key_placeholder]

`KeyPlaceholder` shows example text in an empty key input. The text is never saved.

[`KeyValue.KeyPlaceholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.KeyPlaceholder)

### Empty value hint [#value_placeholder]

`ValuePlaceholder` shows example text in an empty value input. The text is never saved.

[`KeyValue.ValuePlaceholder` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.ValuePlaceholder)

## What the user may change

These setters limit editing in the browser. To keep the whole field as it is, make it read-only with `Disabled`, or for some users with `EditableFor`, which the server enforces, as [Control who sees and changes a field](../../users-and-access/authorization.md#field-authorization) shows.

### Insertion controls [#without_adding]

`WithoutAdding` removes the controls that add rows. Add a validation rule when the server must bound how many pairs a save holds.

[`KeyValue.WithoutAdding` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.WithoutAdding)

### Removal controls [#without_deleting]

`WithoutDeleting` removes the controls that delete rows. It shapes the control alone, and replaces neither a validation rule nor field authorization on the server.

[`KeyValue.WithoutDeleting` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.WithoutDeleting)

### Fixed keys [#without_editing_keys]

`WithoutEditingKeys` makes the keys of existing rows read-only and leaves their values editable.

[`KeyValue.WithoutEditingKeys` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.WithoutEditingKeys)

### Fixed values [#without_editing_values]

`WithoutEditingValues` makes the values read-only and leaves the keys editable. To let the user change only the values of the specifications that a product lists, combine the three setters before it instead:

::include[../../../go/examples/shop/docs/forms/key-value/admin/products.go#forms/key-value/3]{meta='title="admin/products.go"'}

[`KeyValue.WithoutEditingValues` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.WithoutEditingValues)

## Pairs in order

A `db.JSON[[][2]string]` field keeps the pairs in the order of their rows, and the form sends them as a list of `[key, value]` pairs, such as `[["Monday to Friday", "9:00 to 18:00"], ["Saturday", "10:00 to 14:00"]]`. A pair that isn't two strings fails the whole field, with one error under the field's own path, `support_hours`, where the page shows it. Each row starts with a handle, named **Reorder** and the row's key:

- A pointer drags the row by its handle.
- On a focused handle, Space or Enter picks the row up, the arrow keys, Home and End move it, and Space or Enter drops it. Escape or Tab puts it back where it was.
- A screen reader hears each step, in the panel's language, and the focus stays on the handle.

A map has no handles. PostgreSQL's `jsonb` and MySQL's `JSON` store an object's keys in an order of their own, so an order that the user chose wouldn't survive a save. A disabled or read-only field shows its pairs in order without the handles.

### Move buttons [#reorderable_with_buttons]

`ReorderableWithButtons` adds buttons that move a row up and down, beside its handle, for a user who moves a row by a step or two. The store's support hours list the days in the order of the week:

::include[../../../go/examples/shop/docs/forms/key-value/admin/products.go#forms/key-value/support-hours]{meta='title="admin/settings.go"'}

On a map, `Register` refuses the field:

```text
the support_hours field moves its rows with buttons, but its column, a map, keeps its pairs in no order: use a db.JSON[[][2]string]
```

[`KeyValue.ReorderableWithButtons` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.ReorderableWithButtons)

## Testing

Submit an accepted value, then read the record again to check what was saved. An update validates the whole form, so send every field that the Edit page sends. A save goes to the record's Edit page, which [Laravel Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirectContains`. A list of pairs takes a `[][2]string` in the same place, and comparing it with `slices.Equal` checks the order too. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/key-value/tests/products_test.go#forms/key-value/4]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
