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

A translatable field writes a JSON object from locale to value, such as `{"en": "Soft linen, washed", "vi": "Vải lanh mềm, đã giặt"}`. Declare the model's field as `db.JSON[any]`, or `*db.JSON[any]` for a column that takes `NULL`, as Spatie's Go port keeps one. The migration adds it with `table.JSON("summary").Nullable()`.

::include[../../../go/examples/shop/models/catalog.go#forms/translatable-fields/model]{meta='title="models/catalog.go"'}

## Name the panel's content locales

The panel's `ContentLocale` adds a locale, a BCP 47 tag such as `vi`, with the label that the switcher shows: words, or a catalog's label, which reads in the reader's language. Name each locale once, in the order that the switcher lists them.

::include[../../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

The first locale matters twice. An expression reads its value, and `Required` asks for it. A form starts in the locale that its address names with `?locale=vi`, then in the reader's own locale when the panel lists it, then in its language's, as `vi` for `vi-VN`, and else in the first.

## Mark a field translatable

`Translatable` goes on a `TextInput`, a `Textarea` or a `MarkdownEditor` over a `db.JSON[any]` field. The field keeps its other setters: `Required` requires the first locale, and `MaxLength` checks each locale's text.

::include[../../../go/examples/shop/admin/products.go#forms/translatable-fields/field]{meta='title="admin/products.go"'}

The form's schema carries `locales`, the content locales with their labels and the one that it shows first, and each field `translatable`. The create, edit and View pages show the switcher above the fields. A switch sends no request: the browser keeps every locale's unsaved input and submits the whole map. The switcher marks a locale in which a field has an error, and one in which a field that the form shows has no value.

## Require more than one locale

`RequiredLocales("en", "vi")` requires a value in each locale that it names, on every page that shows the field, in place of `Required`.

## What a save checks and writes

Every save validates each content locale, never the shown one alone:

| Value | Result |
|---|---|
| A required locale is blank | `422`, with the error under `summary.en`: "The summary (English) field is required." |
| A locale breaks a rule, such as `MaxLength(160)` | `422`, under that locale, as `summary.vi` |
| The value isn't a JSON object | `422`, under `summary`: "The summary field is invalid." |
| An optional locale is blank | The save removes the locale from the map, rather than storing `""` |
| The map holds a locale that the panel doesn't list, such as `fr` | The save keeps the stored `fr` and ignores the one sent |
| An edit's map leaves a locale out | The record keeps that locale's stored value |

The version that a save checks covers the whole map, as it covers any column. The activity log, a draft, the HTTP API and the MCP server see the whole map too. A client of the HTTP API or the MCP server sends the map.

## Read a translatable field in an expression

An expression over a translatable field, such as `form.Field(&p.Summary).Filled()`, reads the panel's first locale's value, in the browser and on the server alike. A condition that read the shown locale would hide or require a field as the user switches, and the server never knows the shown locale.

## Write a driver

Halogen names no translations package. A `halogen.TranslationDriver` reads and writes the column: whether a model's column is translatable, a value in a locale with or without the fallback, and a value set or removed in a locale. Each method takes its locale, since Laravel for Go keeps none of its own. The panel's `TranslationDriver` takes it. A translations plugin, such as P66's Translatable over `laravel-translatable-go`, gives one over its package.

The shop writes its own, which reads and writes the JSON map as it is and falls back to English:

::include[../../../go/examples/shop/admin/translations.go#forms/translatable-fields/driver]{meta='title="admin/translations.go"'}

## Checked at boot

`laravel.New` returns the panel's problems, which name the resource and the field, when:

- a field is `Translatable` and its field isn't a `db.JSON[any]`;
- a text field writes a `db.JSON[any]` without `Translatable`;
- a translatable field is `Unique`, which can't compare a value across its locales;
- a form has a translatable field and the panel names no content locale, or has no translation driver;
- the driver doesn't translate the field's column;
- `RequiredLocales` names a locale that the panel doesn't list;
- a content locale isn't a BCP 47 tag, is named twice or has no label.

For example: `halogen: the admin panel's products resource's summary field is Translatable, and the panel names no content locale: name each with ContentLocale("en", "English")`.

## Testing

A test sends the whole map as the field's value, and reads the column back. `halogentest.NewFakeTranslations()` is a driver over the JSON maps, for a panel that installs no driver of its own: `Translates[M](columns...)` names each translatable column of the model `M`, and `Fallback` the locale that a read falls back to.

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form state](form-state.md)
- Reference: [TextInput](text-input.md)
- How-to: [Translate a panel](../panels/languages.md)
- Testing: [Test forms](../testing/forms.md)
