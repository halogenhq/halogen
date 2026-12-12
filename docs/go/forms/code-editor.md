---
title: CodeEditor
description: CodeEditor edits source text or a JSON value with line numbers and syntax highlighting.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: CodeEditor
---

`CodeEditor` edits source text or a JSON value with line numbers and syntax highlighting.

## Usage

`form.NewCodeEditor` takes a pointer to a field of the model that the resource's form function receives:

::include[../../../go/examples/shop/docs/forms/code-editor/admin/products.go#forms/code-editor/1]{meta='title="admin/products.go"'}

**Binds to:** a `string` field, or a `db.JSON[T]` field for a JSON value, and a pointer to either for a nullable column.

**Checked at boot:** the field's type. Text stays code as the user writes it. A `db.JSON` column shows its value as indented JSON, refuses text that isn't JSON and saves the parsed value. Clearing the editor over a pointer field writes `NULL`.

<details>
<summary>Boot error</summary>

`laravel.New` returns, for Shop with a code editor over a product's stock:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's products resource: its form: the form's component 1: the stock code editor edits text, which its column, of type int, isn't: use a string, or a db.JSON column for JSON
```

</details>

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Syntax highlighting](#language) | `Language` | `schema.Language` | Choose a language for highlighting. |
| [Initial value](#default) | `Default` | `string` | Use a fixed Create value, including when a writable field is omitted from the create request. |

The setters that every field shares, such as `Label`, `HelperText`, `ColumnSpanFull` and `VisibleFor`, are in the [form package's documentation](https://pkg.go.dev/halogenhq.dev/halogen/form). `Rules` adds any of Laravel for Go's [validation rules](https://laravel.com/go/docs/0.x/validation).

## Code

Choose highlighting for what the user writes. A `db.JSON` column validates JSON whatever language the editor highlights.

### Syntax highlighting [#language]

`Language` chooses the language that the editor highlights. `schema.LanguageJSON` also requires JSON text on the server, over a text column as over a JSON one. Highlighting runs no code and checks nothing else.

[`CodeEditor.Language` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CodeEditor.Language)

### Initial value [#default]

`Default` sets the text that the Create page starts with, which a create also writes when the request leaves the field out. The Edit page shows the stored value. Over a `db.JSON` column, the create parses the text as it parses what the user writes.

::include[../../../go/examples/shop/docs/forms/code-editor/admin/products.go#forms/code-editor/3]{meta='title="admin/products.go"'}

[`CodeEditor.Default` on pkg.go.dev](https://pkg.go.dev/halogenhq.dev/halogen/form#CodeEditor.Default)

## Testing

Submit an accepted value and a rejected value, then read the record again to check what was saved. An update validates the whole form, so send every field that the edit page sends. `PatchJSON` answers invalid input with `422` and the errors by field, which [Laravel for Go's testing guide](https://laravel.com/go/docs/0.x/testing) asserts with `AssertInvalid`:

::include[../../../go/examples/shop/docs/forms/code-editor/tests/products_test.go#forms/code-editor/4]{meta='title="tests/products_test.go"'}

## See also

- Reference: [KeyValue](key-value.md)
- Explanation: [Types, boot checks and request checks](../concepts/type-safety.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
- Reference: [Flash data, validation and errors](../../shared/flash-and-errors.md)
