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

A textarea lets your team write several lines of plain text, such as the delivery instructions of an order:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-1]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea with separate lines for leaving the parcel at the front desk and asking for the concierge."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/resource.go#forms/text-input/textarea-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Forms/Textarea/OrderResource.php#forms/text-input/textarea-1]{meta='title="app/Admin/OrderResource.php"'}

The line breaks are saved with the text. If your team needs headings, links or lists, use a [rich editor](rich-editor.md).

Like every field, a textarea has methods for its [label, help and required mark](fields.md).

## Changing the height

By default, a textarea is four lines tall. You may choose another height using the :rust[`rows`]:go[`Rows`]:php[`rows`] method:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-3]{meta='title="src/admin/resources/orders.rs" preview="A five-line Notes textarea with instructions for the concierge."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-3]{meta='title="app/Admin/OrderResource.php"'}

### Growing with the text

If the length of the text varies, use :rust[`autosize`]:go[`Autosize`]:php[`autosize`]. The textarea starts at the height you give to :rust[`rows`]:go[`Rows`]:php[`rows`] and grows as someone types:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-4]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea that starts at two lines and grows to show four delivery instructions."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-4]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-4]{meta='title="app/Admin/OrderResource.php"'}

## Changing the width

By default, a textarea fills its column. You may set its width as a number of characters using :rust[`cols`]:go[`Cols`]:php[`cols`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-5]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea about 40 characters wide, with space beside it."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-5]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-5]{meta='title="app/Admin/OrderResource.php"'}

This doesn't limit the length of the text. For that, [set a maximum length](validation.md#limiting-the-length). You may also [show a character count](fields.md#counting-characters) below the textarea.

## Turning off Grammarly

You may ask the Grammarly browser extension to leave the text alone using :rust[`without_grammarly`]:go[`WithoutGrammarly`]:php[`withoutGrammarly`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-6]{meta='title="src/admin/resources/templates.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-6]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-6]{meta='title="app/Admin/OrderResource.php"'}

## Cleaning the text

By default, Halogen trims the spaces and line breaks from both ends of the text. You may keep them using :rust[`without_trim`]:go[`WithoutTrim`]:php[`withoutTrim`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-8]{meta='title="src/admin/resources/gifts.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-8]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-8]{meta='title="app/Admin/OrderResource.php"'}

:::rust
If you turned trimming off [for the whole panel](fields.md#setting-panel-defaults), you may trim this field alone using `trim`:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-7]{meta='title="src/admin/resources/orders.rs"'}
:::

:::go
If you turned trimming off [for the whole panel](fields.md#setting-panel-defaults), you may trim this field alone using `Trim`:

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-7]{meta='title="admin/orders.go"'}
:::

:::php
If you turned trimming off [for the whole panel](fields.md#setting-panel-defaults), you may trim this field alone using `trim`.
:::

To remove a character wherever it appears, use :rust[`strip_characters`]:go[`StripCharacters`]:php[`stripCharacters`]. This example removes the invisible zero-width spaces that pasted text may hold:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-9]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-9]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-9]{meta='title="app/Admin/OrderResource.php"'}

## Filling the textarea from another field

You may fill in a textarea as your team writes in another field, using :rust[`derive_from`]:go[`DeriveFrom`]:php[`deriveFrom`]. Here a search snippet copies the product's summary, without the spaces around it:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-10]{meta='title="src/admin/resources/listings.rs" preview="A Summary indented by four spaces and a Search snippet with the same text and no indent."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-10]{meta='title="admin/listings.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-10]{meta='title="app/Admin/ListingResource.php"'}

The snippet stops following the summary as soon as someone edits it. To combine several fields, use :rust[`derive_from_template`]:go[`DeriveFromTemplate`]:php[`deriveFromTemplate`] as you would on a [text input](text-input.md#filling-one-field-from-another).

## Setting a default

You may start the create page with some text using :rust[`default`]:go[`Default`]:php[`default`]:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-11]{meta='title="src/admin/resources/orders.rs" preview="A Notes textarea filled with Leave at the front desk."'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-11]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-11]{meta='title="app/Admin/OrderResource.php"'}

If the text depends on who opens the form, pass a function to :rust[`default_with`]:go[`DefaultFunc`]:php[`defaultUsing`]. Here the notes name the person who takes the order:

::include[../../rust/examples/shop/docs/forms-fields/src/text_input/textarea.rs#forms/text-input/textarea-12]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/text-input/textarea/admin/orders.go#forms/text-input/textarea-12]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/textarea.php#forms/text-input/textarea-12]{meta='title="app/Admin/OrderResource.php"'}

A [default](fields.md#setting-a-default) never changes a record that already exists.

## Choosing a column type

A textarea needs a column that holds text. For a number, use a [text input](text-input.md).

:::rust
If you pass a column of another type, such as the shop's stock, the code doesn't compile:

::include[../../rust/examples/shop/tests/compile_fail/forms/text_input/textarea_usage_2.rs#forms/text-input/textarea-2]{lang="rust,compile_fail" meta='title="src/admin/resources/products.rs"'}

The compiler reports:

```text
error[E0277]: a text field can't edit a column of type `i32`
```
:::

:::go
If you pass a field of another type, such as the shop's stock, the code doesn't compile.
:::

:::php
If you pass a column of another type, PHPStan reports it when you analyze your application, and the panel doesn't start.
:::

## Available methods

A textarea also has the [methods fields share](fields.md) and the [validation rules for text](validation.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `Textarea::new` | `NewTextarea` | `Textarea::make` | Edit several lines of text. |
| Height | `rows`, `autosize` | `Rows`, `Autosize` | `rows`, `autosize` | Set the initial height or grow with the text. |
| Width | `cols` | `Cols` | `cols` | Choose a width in characters. |
| Writing assistance | `without_grammarly` | `WithoutGrammarly` | `withoutGrammarly` | Ask Grammarly to skip the field. |
| Cleaning | `trim`, `without_trim`, `strip_characters` | `Trim`, `WithoutTrim`, `StripCharacters` | `trim`, `withoutTrim`, `stripCharacters` | Keep whitespace or remove unwanted characters. |
| Derived text | `derive_from`, `derive_from_template` | `DeriveFrom`, `DeriveFromTemplate` | `deriveFrom`, `deriveFromTemplate` | Fill from one or more fields. |
| Initial text | `default`, `default_with` | `Default`, `DefaultFunc` | `default`, `defaultUsing` | Prefill the create page. |
