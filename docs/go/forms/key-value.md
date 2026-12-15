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

**Checked at boot:** the field's type. Create starts with no pairs. The browser leaves out rows with a blank key and keeps the last row when a key repeats. A map keeps no order of its rows; use a repeater for ordered items.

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
| [Empty key hint](#key_placeholder) | `KeyPlaceholder` | `string` or an `i18n.Label` | Show example text in an empty key input without storing that text. |
| [Empty value hint](#value_placeholder) | `ValuePlaceholder` | `string` or an `i18n.Label` | Show example text in an empty value input without storing that text. |
| [Insertion controls](#without_adding) | `WithoutAdding` | nothing | Remove the controls that add rows. |
| [Removal controls](#without_deleting) | `WithoutDeleting` | nothing | Remove the controls that delete rows. |
| [Fixed keys](#without_editing_keys) | `WithoutEditingKeys` | nothing | Make existing keys read-only while leaving their values editable. |
| [Fixed values](#without_editing_values) | `WithoutEditingValues` | nothing | Make values read-only while leaving keys editable. |

The setters that every field shares, such as `Label`, `HelperText`, `ColumnSpanFull` and `VisibleFor`, are in the [form package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/form). `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Labels

Labels name the two columns of rows, and hints show the kind of text each takes. Each is words or a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog).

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

These setters limit editing in the browser. When the whole map must stay as it is, make the field read-only with `Disabled`, or for some users with `EditableFor`, which the server enforces.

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

`WithoutEditingValues` makes the values read-only and leaves the keys editable. To let the user change the values of the specifications that a product lists, and nothing else, combine the three setters before it instead:

::include[../../../go/examples/shop/docs/forms/key-value/admin/products.go#forms/key-value/3]{meta='title="admin/products.go"'}

[`KeyValue.WithoutEditingValues` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#KeyValue.WithoutEditingValues)

## Testing

Submit an accepted value, then read the record again to check what was saved. An update validates the whole form, so send every field that the edit page sends. A save goes to the record's edit page, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertRedirectContains`:

::include[../../../go/examples/shop/docs/forms/key-value/tests/products_test.go#forms/key-value/4]{meta='title="tests/products_test.go"'}

## See also

- Reference: [CodeEditor](code-editor.md)
- Reference: [CheckboxList](checkbox-list.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Reference: [Flash data, validation and errors](../../shared/flash-and-errors.md)
