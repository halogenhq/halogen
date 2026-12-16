---
title: Textarea
description: Collect plain text across several lines and control its size, cleanup and starting value.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Textarea
---

Use `form.NewTextarea` when line breaks carry meaning, as they do in a packer's instructions.

## Usage

Shop shows three lines at first. The field grows as the user types, and the counter shows how much of the 1,000-character allowance remains.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/1]{meta='title="admin/orders.go"'}

**Binds to** `string`, a type whose underlying type is `string`, and `*string`. The `form.Textual` constraint rejects `&p.Stock` at compile time. For a masked value, use a [password input](text-input.md#password).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Visible lines](#rows) | [`Rows`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.Rows) | `int` | Set the starting height. |
| [Growing height](#autosize) | [`Autosize`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.Autosize) | None | Grow with the text. |
| [Width in characters](#cols) | [`Cols`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.Cols) | `int` | Request a width in characters. |
| [Extension markup](#without_grammarly) | [`WithoutGrammarly`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.WithoutGrammarly) | None | Ask Grammarly to leave the field alone. |
| [Whitespace removal](#trim) | [`Trim`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.Trim) | None | Remove outer whitespace. |
| [Preserved whitespace](#without_trim) | [`WithoutTrim`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.WithoutTrim) | None | Keep outer whitespace. |
| [Character removal](#strip_characters) | [`StripCharacters`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.StripCharacters) | `...string` | Remove characters before trimming. |
| [Derived text](#derive_from) | [`DeriveFrom`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.DeriveFrom) | A pointer to another field, a `schema.DeriveTransform` | Follow one source field. |
| [Text from a template](#derive_from_template) | [`DeriveFromTemplate`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.DeriveFromTemplate) | `string, ...any` | Combine source values. |
| [Initial value](#default) | [`Default`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.Default) | `string` | Start a create with a fixed value. |
| [Initial value from the user](#default_with) | [`DefaultFunc`](https://pkg.go.dev/halogenhq.dev/halogen/form#Textarea.DefaultFunc) | `func(context.Context) (string, error)` | Choose a value for the request. |

[Field basics](field-basics.md) covers placement and help, and [Validation rules](validation-rules.md) lists the length and text checks.

## Size

Choose the starting dimensions apart from the text limit. `MinLength` and `MaxLength` set character limits for both the control and validation.

### Visible lines [#rows]

A textarea starts with four rows. This order form gives delivery instructions five lines before the user scrolls.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/3]{meta='title="admin/orders.go"'}

### Growing height [#autosize]

Pair `Autosize` with a small row count when most notes are short. Longer notes push the following fields down.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/4]{meta='title="admin/orders.go"'}

### Width in characters [#cols]

The control fills its column unless `Cols` sets a width. This field asks for 60 characters and still fits a narrower parent.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/5]{meta='title="admin/orders.go"'}

## Typing

Browser extensions can add controls of their own to a textarea.

### Extension markup [#without_grammarly]

`WithoutGrammarly` turns off Grammarly's markup for text that holds product codes or packing abbreviations. Validation still runs on save.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/6]{meta='title="admin/orders.go"'}

## Cleaning the value

The server cleans the value before [validation](validation.md). [Form values and their lifecycle](form-state.md) explains when the server reads each value.

### Whitespace removal [#trim]

`Trim` forces trimming when the panel keeps spaces. Line breaks inside the text remain. A nullable field that holds only spaces clears to `nil`.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/7]{meta='title="admin/orders.go"'}

### Preserved whitespace [#without_trim]

`WithoutTrim` keeps the indentation that a gift message's layout holds.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/8]{meta='title="admin/orders.go"'}

### Character removal [#strip_characters]

`StripCharacters` removes the zero-width spaces copied into a delivery note. Each call adds to the characters to remove.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/9]{meta='title="admin/orders.go"'}

## Filling from other fields

Derive the starting text from the rest of the form. Once the user edits the destination, the browser keeps their version. [Transform values](transforming-values.md) explains when to use a server callback instead.

### Derived text [#derive_from]

`DeriveFrom` takes a pointer to another field of the same probe and a transform. The compiler checks that the source is a pointer, and the boot that it points at a field of the form's model. The transforms are `schema.DeriveTransformTrim`, `DeriveTransformCopy`, `DeriveTransformSlug`, `DeriveTransformLowercase` and `DeriveTransformUppercase`.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/10]{meta='title="admin/orders.go"'}

### Text from a template [#derive_from_template]

Each `{}` in the template takes one field pointer, and a doubled brace writes it literally. With too few sources, the boot reports `notes derives its value: its template has more {} than fields`.

## Defaults

A writable field takes its default on Create, including when a request leaves it out. Edit starts with the record's notes.

### Initial value [#default]

Suggest the usual drop-off point and let the user replace it.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/11]{meta='title="admin/orders.go"'}

### Initial value from the user [#default_with]

`DefaultFunc` reads `auth.User[models.User](ctx)` to put the staff member's name in a phone order's notes. A field with both `Default` and `DefaultFunc` stops the boot.

::include[../../../go/examples/shop/docs/forms/textarea/admin/orders.go#forms/textarea/12]{meta='title="admin/orders.go"'}

## Testing

Send surrounding spaces and a line break in the same note. Reload the order to check that the packer sees two lines. [Test forms](../testing/forms.md) covers the rest of a form's tests.

::include[../../../go/examples/shop/docs/forms/textarea/tests/orders_test.go#forms/textarea/13]{meta='title="tests/orders_test.go"'}

## See also

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
