---
title: Textarea
description: Let your team write several lines of text and choose how much room the field takes.
type: reference
related:
  - forms/text-input
  - forms/rich-editor
  - forms/validation
filament: Textarea
api:
  rust: halogen::form::Textarea
  go: halogenhq.dev/halogen/form.Textarea
---

## Introduction

A textarea lets your team write several lines of plain text. For example, you may use :rust[`Textarea::new`]:go[`form.NewTextarea`] for an order's delivery instructions:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-1]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea with separate lines for leaving the parcel at the front desk and asking for the concierge."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-1]{meta='title="admin/orders.go"'}

Halogen keeps the line breaks when it saves the text. If your team needs headings, links or lists, you may use a [rich editor](rich-editor.md).

## Changing the height

By default, the textarea shows four lines. You may give your team more room using the :rust[`rows`]:go[`Rows`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-3]{meta='title="src/admin/resources/orders.rs" preview="A five-line Notes textarea with instructions for the concierge."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-3]{meta='title="admin/orders.go"'}

### Growing with the text

If some instructions take a few words and others take a paragraph, use :rust[`autosize`]:go[`Autosize`]. The textarea starts at the height you give :rust[`rows`]:go[`Rows`] and grows as your team types:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-4]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea that starts at two lines and grows to show four delivery instructions."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-4]{meta='title="admin/orders.go"'}

## Changing the width

By default, the textarea fills its column. You may set its width in characters using :rust[`cols`]:go[`Cols`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-5]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea with a width of 60 characters where space allows."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-5]{meta='title="admin/orders.go"'}

The width doesn't limit how much text your team may enter. For that, use [validation](validation.md). You may also [show a character count](fields.md#counting-characters) below the textarea.

## Turning off Grammarly

If you want Grammarly's browser extension to leave the text alone, use :rust[`without_grammarly`]:go[`WithoutGrammarly`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-6]{meta='title="src/admin/resources/templates.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-6]{meta='title="admin/orders.go"'}

## Cleaning the text

By default, Halogen trims whitespace from the beginning and end of the whole value. You may use :rust[`without_trim`]:go[`WithoutTrim`] to keep it:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-8]{meta='title="src/admin/resources/gifts.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-8]{meta='title="admin/orders.go"'}

If the panel keeps whitespace by default, you may trim just this field using :rust[`trim`]:go[`Trim`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-7]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-7]{meta='title="admin/orders.go"'}

To remove a character wherever it appears, use :rust[`strip_characters`]:go[`StripCharacters`]. This example removes zero-width spaces from pasted notes before validation:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-9]{meta='title="admin/orders.go"'}

## Filling the textarea from another field

You may fill a search snippet from a product summary using :rust[`derive_from`]:go[`DeriveFrom`]. This example removes spaces from both ends of the summary as your team types:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-10]{meta='title="src/admin/resources/listings.rs" preview="A Summary and Search snippet both reading Wireless headphones with a folding case."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-10]{meta='title="admin/listings.go"'}

Once someone edits the snippet, changing the summary leaves the snippet alone.

To combine several values, use :rust[`derive_from_template`]:go[`DeriveFromTemplate`] as you would on a [text input](text-input.md#filling-one-field-from-another).

## Setting a default

You may start each order with the same instructions using :rust[`default`]:go[`Default`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-11]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea filled with Leave at the front desk."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-11]{meta='title="admin/orders.go"'}

To include the name of the person taking the order, use :rust[`default_with`]:go[`DefaultFunc`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-12]{meta='title="admin/orders.go"'}

Neither default replaces the notes on an existing order.

## Choosing a column type

A textarea needs a text column. Use a [text input](text-input.md) for a number.

:::rust
For example, here's what happens if you pass the shop's stock count to `Textarea::new`:

::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/textarea_usage_2.rs#forms/text-input/textarea-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a text field can't edit a column of type `i32`
```
:::

## Available methods

A textarea also has the [methods fields share](fields.md) and the [validation rules for text](validation.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Field | `Textarea::new` | `NewTextarea` | Edit several lines of text. |
| Height | `rows`, `autosize` | `Rows`, `Autosize` | Set the initial height or grow with the text. |
| Width | `cols` | `Cols` | Choose a width in characters. |
| Writing assistance | `without_grammarly` | `WithoutGrammarly` | Ask Grammarly to skip the field. |
| Cleaning | `trim`, `without_trim`, `strip_characters` | `Trim`, `WithoutTrim`, `StripCharacters` | Keep whitespace or remove unwanted characters. |
| Derived text | `derive_from`, `derive_from_template` | `DeriveFrom`, `DeriveFromTemplate` | Fill from one or more fields. |
| Initial text | `default`, `default_with` | `Default`, `DefaultFunc` | Prefill the create page. |
