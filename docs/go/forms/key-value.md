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

`form.NewKeyValue` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/key-value/admin/products.go#forms/key-value/1]{meta='title="admin/products.go"'}

**Binds to:** a `db.JSON[map[string]string]` field, and a pointer to one for a nullable column.

**Checked at boot:** the field's type. Create starts with no pairs. The browser leaves out rows with a blank key and keeps the last row when a key repeats. A map keeps no order of its rows, so use a [repeater](repeater.md) when order matters.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a key-value field over a customer's newsletters, a `db.JSON[[]Newsletter]`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's customers resource: its form: the form's component 1: the newsletters field edits pairs of text, which its column, of type *db.JSON[[]shop/models.Newsletter], can't hold: use a db.JSON[map[string]string]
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

[Field basics](field-basics.md) covers the label and access of the whole map. `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Labels

Column labels say what each half of a row holds, and hints give examples until the user types. Each takes words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog).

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

These setters limit editing in the browser. To keep the whole map as it is, make the field read-only with `Disabled`, or for some users with `EditableFor`, which the server enforces, as [Control who sees and changes a field](field-authorization.md) shows.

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

## Testing

Submit an accepted value, then read the record again to check what was saved. An update validates the whole form, so send every field that the Edit page sends. A save goes to the record's Edit page, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirectContains`. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/key-value/tests/products_test.go#forms/key-value/4]{meta='title="tests/products_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
