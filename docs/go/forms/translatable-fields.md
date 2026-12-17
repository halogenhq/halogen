---
title: Translate a field's values
description: Keep a text field's value in each content locale, and show, find, import and export it by locale in lists and on the View page.
type: how-to
related:
  - forms/text-input
  - forms/validation
  - tables/text-column
  - infolists/text-entry
  - panels/languages
prerequisites:
  - forms/form-state
filament: Translatable
---

Keep a product's summary in English and Vietnamese in one JSON column. A translatable field holds a value for each of the panel's content locales, and a **Content language** switcher shows one locale at a time: above the form, above the list and above the View page's entries. The content locale is apart from the panel's language: an editor may write Vietnamese in an English panel.

## Store the values in a JSON column

A translatable field writes a JSON object from locale to value, such as `{"en": "Soft linen, washed", "vi": "Vải lanh mềm, đã giặt"}`. Declare the model's field as `db.JSON[any]`, or `*db.JSON[any]` for a column that takes `NULL`, as Spatie's Go port keeps one. The migration adds it with `table.JSON("summary").Nullable()`.

::include[../../../go/examples/shop/models/catalog.go#forms/translatable-fields/model]{meta='title="models/catalog.go"'}

## Name the panel's content locales

The panel's `ContentLocale` adds a locale, a BCP 47 tag such as `vi`, with the label that the switcher shows: words, or a catalog's label, which reads in the reader's language. Name each locale once, in the order that the switcher lists them.

::include[../../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

The first locale matters twice. An expression reads its value, and `Required` asks for it. A page starts in the locale that its address names with `?locale=vi`, then in the reader's own locale when the panel lists it, then in its language's, as `vi` for `vi-VN`, and else in the first.

## Mark a field translatable

`Translatable` goes on a `TextInput`, a `Textarea` or a `MarkdownEditor` over a `db.JSON[any]` field. The field keeps its other setters: `Required` requires the first locale, and `MaxLength` checks each locale's text.

::include[../../../go/examples/shop/admin/products.go#forms/translatable-fields/field]{meta='title="admin/products.go"'}

The form's schema carries `locales`, the content locales with their labels and the one that it shows first, and each field `translatable`. The create, edit and View pages show the switcher above the fields. A switch sends no request: the browser keeps every locale's unsaved input and submits the whole map. It writes the locale into the page's address as `?locale=vi`, so a reload opens on it. The switcher marks a locale in which a field has an error, and one in which a field that the form shows has no value.

A relation manager's create, edit and view modals, and a simple resource's, show the switcher above their own fields. Each opens on the locale that its page's address names, so an editor who switched the product's page to Vietnamese edits a related record in Vietnamese too. A switch inside the modal leaves the page as it is.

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

As the user leaves the field, a Precognition request checks the locale that they typed in alone. It names the locale's value in `Precognition-Validate-Only`, as `summary.vi`, so a locale that they haven't reached yet shows no error until the save.

The version that a save checks covers the whole map, as it covers any column. A draft, the HTTP API and the MCP server see the whole map too. A client of the HTTP API or the MCP server sends the map.

The activity log keeps the whole map, and shows a change for each locale that a write changed: `summary.vi`, labelled "Summary (Vietnamese)", with that locale's values before and after. A reader who may not see the field sees none of its locales.

## Read a translatable field in an expression

An expression over a translatable field, such as `form.Field(&p.Summary).Filled()`, reads the panel's first locale's value, in the browser and on the server alike. A condition that read the shown locale would hide or require a field as the user switches, and the server never knows the shown locale.

## Show a translatable column in a list

`TextColumn`'s `Translatable` shows the column's value in the list's content locale. Its field is a `db.JSON[any]` or a `*db.JSON[any]`.

::include[../../../go/examples/shop/admin/products.go#forms/translatable-fields/column]{meta='title="admin/products.go"'}

The table's schema carries `locales`, and the list shows the **Content language** switcher above its toolbar. A switch reloads the rows from the server, which keeps the locale in the list's query as `?locale=vi`. The browser remembers it for each user with the rest of the list's query, and a [saved view](../tables/saved-views.md) keeps it.

Each row carries the locale's text, which the panel's translation driver reads with its fallback. When the shown locale has no value and the driver fell back to another, the row says so under `$locales`, as `{"summary": "en"}`, and the cell shows that locale beside the value. A product without any value shows the column's placeholder.

| Option | What it reads in the shown locale |
|---|---|
| `Sortable` | The locale's text, in the database's alphabetical order. The products without one come last in both directions, unless `SortNulls` says otherwise. |
| `Searchable` | The shown locale's text and the driver's fallback locale's, ignoring case and accents unless `WithoutSearchFolding`. A `%` or an `_` of the search matches only itself. |

The database reads the locale's text through its own JSON function, as each engine's manual words it: `summary ->> 'vi'` on PostgreSQL, `json_extract(summary, '$."vi"')` on SQLite, and `json_unquote(json_extract(..))` on MySQL and MariaDB. MySQL and MariaDB return that text in `utf8mb4_bin`, so the sort names `utf8mb4_0900_ai_ci` and `utf8mb4_uca1400_ai_ci` for alphabetical order. No index on the column covers a locale's text, so `halogen:doctor` asks for none, and a full-text search matches a translatable column as `Contains` does, beside its index.

A table that another page embeds, as a relation manager's, has no switcher of its own and shows its page's content locale. A switch on the edit page reloads it in the new one.

## Find the records without a translation

`table.NewUntranslatedFilter` offers the panel's content locales, and keeps the records whose column has no value in the one picked: the locale is missing from the map, holds `null`, or holds blank text. It is named after its column, as `filter[summary]=vi`, and labelled after it unless `Label` says otherwise.

::include[../../../go/examples/shop/admin/products.go#forms/translatable-fields/filter]{meta='title="admin/products.go"'}

A value that isn't one of the panel's content locales keeps every record.

## Show a translatable entry on the View page

`TextEntry`'s `Translatable` shows the record's value in the page's content locale, with the same fallback and mark as a column.

::include[../../../go/examples/shop/admin/products.go#forms/translatable-fields/entry]{meta='title="admin/products.go"'}

The infolist's schema carries `locales`, and the View page shows the switcher above the entries. The server reads the entries in the page's `?locale=`, so a switch visits the page in the other locale. The entries of a lazy section and of a modal follow the request's locale too.

## Import and export a translatable column

An export writes a translatable column once for each of the panel's content locales. Each column is named after the table's column and the locale, as `summary_en` and `summary_vi`, and headed with the locale, as "Summary (English)". A cell holds that locale's stored value, with no fallback, so a translator sees what is missing. The export's dialog lists each locale's column, and a choice of columns names them. An `export.NewColumn` of a translatable column changes each locale's column, and the locale follows its `Label`.

An `imports.NewColumn` of a translatable field reads a column of the file for each content locale, named and labelled as the export's, so a file that an export wrote imports as it is. A row gathers the cells into the field's map, which the form validates and writes as an edit's:

| Cell | Result |
|---|---|
| The file has no column for a locale | The record keeps that locale's value |
| A blank cell | The save removes the locale, unless the column is `IgnoreBlankState` |
| Any other text | The locale's value, as it is |

`RequiredMapping` requires the first locale's column alone, the one that `Required` asks for. A queued export or import names its columns in the panel's content locales, as the request that queued it did.

## Write a driver

Halogen names no translations package. A `halogen.TranslationDriver` reads and writes the column: whether a model's column is translatable, a value in a locale with or without the fallback, a value set or removed in a locale, and with `FallbackLocale` the locale that a read falls back to, which a list's search looks in. Each method takes its locale, since Laravel for Go keeps none of its own. The panel's `TranslationDriver` takes it. A translations plugin, such as P66's Translatable over `laravel-translatable-go`, gives one over its package.

The shop writes its own, which reads and writes the JSON map as it is and falls back to English:

::include[../../../go/examples/shop/admin/translations.go#forms/translatable-fields/driver]{meta='title="admin/translations.go"'}

## Checked at boot

`laravel.New` returns the panel's problems, which name the resource and the field, column, entry or filter, when:

- a field is `Translatable` and its field isn't a `db.JSON[any]`;
- a text field writes a `db.JSON[any]` without `Translatable`;
- a column is `Translatable`, or an `UntranslatedFilter` reads a field, that isn't a `db.JSON[any]`;
- a column searches a `db.JSON[any]` without `Translatable`;
- a translatable field is `Unique`, which can't compare a value across its locales;
- a translatable field, column, entry or filter is declared and the panel names no content locale, or has no translation driver;
- the driver doesn't translate the column;
- `RequiredLocales` names a locale that the panel doesn't list;
- a content locale isn't a BCP 47 tag, is named twice or has no label.

For example: `halogen: the admin panel's products resource's summary column is Translatable, and the panel names no content locale: name each with ContentLocale("en", "English")`.

## Testing

A test sends the whole map as the field's value, and reads the column back. `halogentest.NewFakeTranslations()` is a driver over the JSON maps, for a panel that installs no driver of its own: `Translates[M](columns...)` names each translatable column of the model `M`, and `Fallback` the locale that a read falls back to.

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form state](form-state.md)
- Reference: [TextColumn](../tables/text-column.md)
- How-to: [Translate a panel](../panels/languages.md)
- Testing: [Test forms](../testing/forms.md)
