---
title: Translate a field's values
description: Keep a text field's value in each content locale of the panel, validate every locale on save and keep the locales the panel doesn't list.
type: how-to
related:
  - forms/text-input
  - forms/validation
  - forms/expressions
  - panels/languages
prerequisites:
  - forms/form-state
filament: Translatable
---

Keep a product's summary in English and Vietnamese in one JSON column. A translatable field holds a value for each of the panel's content locales, and a **Content language** switcher above the form shows one locale at a time. The content locale is apart from the panel's language: an editor may write Vietnamese in an English panel.

## Store the values in a JSON column

A translatable field writes a JSON object from locale to value, such as `{"en": "Soft linen, washed", "vi": "Vải lanh mềm, đã giặt"}`. Declare the column as `Json<Value>`, or `Option<Json<Value>>` for one that takes `null`, as translation packages such as Spatie's do. The migration adds it with `table.json("summary").nullable()`.

::include[../../../rust/examples/shop/src/models/product.rs#forms/translatable-fields/model]{meta='title="src/models/product.rs"'}

## Name the panel's content locales

`Panel::content_locale` adds a locale, a BCP 47 tag such as `vi`, with the label that the switcher shows. The label is words or a key of the application's catalog, which reads in the reader's language. Name each locale once, in the order that the switcher lists them.

::include[../../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

The first locale matters twice. An expression reads its value, and `required` asks for it. A form starts in the locale that its address names with `?locale=vi`, then in the reader's own locale when the panel lists it, then in its language's, as `vi` for `vi-VN`, and else in the first.

## Mark a field translatable

`translatable()` goes on a `TextInput`, a `Textarea` or a `MarkdownEditor` over a JSON column. The field keeps its other setters: `required()` requires the first locale, and `max_length` checks each locale's text.

::include[../../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/field]{meta='title="src/admin/resources/products.rs"'}

The form's schema carries `locales`, the content locales with their labels and the one that it shows first, and each field `translatable`. The create, edit and View pages show the switcher above the fields. A switch sends no request: the browser keeps every locale's unsaved input and submits the whole map. The switcher marks a locale in which a field has an error, and one in which a field that the form shows has no value.

## Require more than one locale

`required_locales` requires a value in each locale that it names, on both pages.

::include[../../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/required-locales]{meta='title="src/admin/resources/products.rs"'}

## What a save checks and writes

Every save validates each content locale, never the shown one alone:

| Value | Result |
|---|---|
| A required locale is blank | `422`, with the error under `summary.en`: "The summary (English) field is required." |
| A locale breaks a rule, such as `max_length(160)` | `422`, under that locale, as `summary.vi` |
| The value isn't a JSON object | `422`, under `summary`: "The summary field is invalid." |
| An optional locale is blank | The save removes the locale from the map, rather than storing `""` |
| The map holds a locale that the panel doesn't list, such as `fr` | The save keeps the stored `fr` and ignores the one sent |
| An edit's map leaves a locale out | The record keeps that locale's stored value |

The version that a save checks covers the whole map, as it covers any column. The activity log, a draft, the HTTP API and the MCP server see the whole map too. A client of the HTTP API or the MCP server sends the map, and the field's JSON Schema lists each content locale.

## Read a translatable field in an expression

An expression over a translatable field reads the panel's first locale's value, in the browser and on the server alike. A condition that read the shown locale would hide or require a field as the user switches, and the server never knows the shown locale. This toggle shows once the summary has an English value.

::include[../../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/expression]{meta='title="src/admin/resources/products.rs"'}

## Write a driver

Halogen names no translations package. A `TranslationDriver` reads and writes the column: whether a model's column is translatable, a value in a locale with or without the fallback, and a value set or removed in a locale. Each method takes its locale, since laravel-rust keeps none of its own. `Panel::translation_driver` takes it. A translations plugin, such as P66's Translatable over `spatie-laravel-translatable`, gives one over its package.

The shop writes its own, which reads and writes the JSON map as it is and falls back to English:

::include[../../../rust/examples/shop/src/translations.rs#forms/translatable-fields/driver]{meta='title="src/translations.rs"'}

## Checked at boot

The panel fails to boot, and names the resource and the field, when:

- a field is `translatable()` and its column isn't a JSON column;
- a text field writes a JSON column without `translatable()`;
- a translatable field is `unique()`, which can't compare a value across its locales;
- a form has a translatable field and the panel names no content locale, or has no translation driver;
- the driver doesn't translate the field's column;
- `required_locales` names a locale that the panel doesn't list;
- a content locale isn't a BCP 47 tag, is named twice or has no label.

## Testing

A test sends the whole map, and reads the column back. `FakeTranslations` in `halogen::testing` is a driver over the JSON maps, for a panel that installs no driver of its own: `translates` names each translatable column, and `fallback` the locale that a read falls back to.

::include[../../../rust/examples/shop/docs/forms/tests/samples/translatable_fields.rs#forms/translatable-fields/test]{meta='title="tests/products.rs"'}

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form state](form-state.md)
- Reference: [TextInput](text-input.md)
- How-to: [Translate a panel](../panels/languages.md)
- Testing: [Test forms](../testing/forms.md)
