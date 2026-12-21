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

Keep a product's summary in English and Vietnamese in one JSON column. A translatable field holds a value for each of the panel's content locales. A **Content language** switcher shows one locale at a time, above the form, above the list and above the View page's entries. The content locale is apart from the panel's language, so an editor may write Vietnamese in an English panel.

## Store the values in a JSON column

A translatable field writes a JSON object from locale to value, such as `{"en": "Soft linen, washed", "vi": "Vải lanh mềm, đã giặt"}`. Declare the column as `Json<Value>`, or `Option<Json<Value>>` for one that takes `null`, as translation packages such as Spatie's keep it. The migration adds it with `table.json("summary").nullable()`.

::include[../../../rust/examples/shop/src/models/product.rs#forms/translatable-fields/model]{meta='title="src/models/product.rs"'}

## Name the panel's content locales

`Panel::content_locale` adds a locale, a BCP 47 tag such as `vi`, with the label that the switcher shows. The label is words or a key of the application's [catalog](../../panels/languages.md), read in the reader's language. Name each locale once, in the order that the switcher lists them. `Panel::translation_driver` names the [driver](#write-a-driver) that reads and writes the values.

::include[../../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

The first locale matters twice: an expression reads its value, and `required` asks for it. A page opens in the locale that its address names with `?locale=vi`. Without one, it opens in the reader's own locale when the panel lists it, then in that locale's language, as `vi` for `vi-VN`, and else in the first.

## Mark a field translatable

`translatable()` goes on a `TextInput`, a `Textarea` or a `MarkdownEditor` over a JSON column. The field keeps its other setters: `required()` requires the first locale, and `max_length` checks each locale's text.

::include[../../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/field]{meta='title="src/admin/resources/products.rs"'}

The form's schema carries `locales`, the content locales with their labels and the one that the form shows first, and each translatable field carries `translatable`. The Create, Edit and View pages show the switcher above the fields. A switch sends no request: the browser keeps every locale's unsaved input and submits the whole map. The page writes the locale into its address as `?locale=vi`, so a reload opens on it. The switcher marks each locale in which a field has an error, and each one in which a field that the form shows has no value.

A [relation manager's](../../resources/relation-managers.md) create, edit and view modals, and a simple resource's, show the switcher above their own fields. Each modal opens on the locale that its page's address names, so an editor who switched the product's page to Vietnamese edits a related record in Vietnamese too. A switch inside the modal leaves the page as it is.

## Require more than one locale

`required_locales` requires a value in each locale that it names, on both pages, in place of `required`'s first locale.

::include[../../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/required-locales]{meta='title="src/admin/resources/products.rs"'}

## What a save checks and writes

Every save validates each content locale, not only the shown one:

| Value | Result |
|---|---|
| A required locale is blank | `422`, with the error under `summary.en`: "The summary (English) field is required." |
| A locale breaks a rule, such as `max_length(160)` | `422`, under that locale, as `summary.vi` |
| The value isn't a JSON object | `422`, under `summary`: "The summary field is invalid." |
| An optional locale is blank | The save removes the locale from the map, rather than storing `""` |
| The map holds a locale that the panel doesn't list, such as `fr` | The save keeps the stored `fr` and ignores the one sent |
| An edit's map leaves a locale out | The record keeps that locale's stored value |

As the user leaves the field, a [Precognition](validation.md#validate-a-field-as-the-user-leaves-it) request checks the locale that they typed in, and no other. It names that locale's value in `Precognition-Validate-Only`, as `summary.vi`, so a locale that they haven't reached shows no error until the save.

The version that a save checks covers the whole map, as it covers any column. A draft sees the whole map too. A client of the HTTP API or the MCP server sends the map, and the field's JSON Schema lists each content locale, requiring those that the page requires.

The [activity log](../../resources/activity-log.md) keeps the whole map. Its timeline shows a change for each locale that a write changed: `summary.vi`, labelled "Summary (Vietnamese)", with that locale's values before and after. A reader who may not see the field sees none of its locales.

## How a save sets each locale

A save hands each changed locale to the panel's [translation driver](#write-a-driver), which sets it on a copy of the record as the translations package's own setter does. The model's mutator runs, and the package dispatches its event, such as Spatie's `TranslationHasBeenSetEvent`. The save then writes the column that the driver leaves. A locale whose value is unchanged isn't set again, so a mutator never runs on a value that it gave, and a blank locale is removed only when the record holds it.

An edit sets the locales after `mutate_before_save` and `before_save`, on a copy of the stored record. A replaced save, such as the resource's `save_record` or `EditAction::save_with`, receives the map that the driver left.

A create sets them on the record that it created, since Laravel Rust offers no unsaved model for a driver to change. Inside the create's transaction, the insert writes `{}` to each translatable column, the driver sets each locale on a copy of the created record, and an update writes the maps, as Spatie's README creates a translated record. Both writes fire their model events as any create and update do: the `creating` hook and a `Created` listener see the empty maps, and the `Updated` that follows carries the translations. A replaced create, such as the resource's `create_record` or `CreateAction::create_with`, receives the empty maps too. In Laravel Go, whose models are plain structs, a create sets the locales on its record before it inserts it, so a replaced create and the model's create events see them there.

The edit form shows the values that the column stores. A list, the View page and an export read through the driver, so the model's accessor applies to what they show.

## Read a translatable field in an expression

An [expression](expressions.md) over a translatable field reads the panel's first locale's value, in the browser and on the server alike. A condition over the shown locale would hide or require a field as the user switches, and the server never knows which locale the browser shows. This toggle shows once the summary has an English value.

::include[../../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/expression]{meta='title="src/admin/resources/products.rs"'}

## Show a translatable column in a list

`TextColumn::translatable` shows the column's value in the list's content locale. It takes a `Json<Value>` or `Option<Json<Value>>` column, and the compiler refuses any other.

::include[../../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/column]{meta='title="src/admin/resources/products.rs"'}

The table's schema carries `locales`, and the list shows the **Content language** switcher above its toolbar. A switch reloads the rows from the server, and the list keeps the locale in its query as `?locale=vi`. The browser remembers it for each user with the rest of the list's query, and a [saved view](../../tables/saved-views.md) keeps it.

Each row carries the locale's text, which the panel's translation driver reads from the record, through the model's accessor and with its fallback. When the shown locale has no value and the driver fell back to another, the row says so under `$locales`, as `{"summary": "en"}`, and the cell shows that locale beside the value. A product without any value shows the column's placeholder.

| Option | What it reads in the shown locale |
|---|---|
| `sortable()` | The locale's text, in the database's alphabetical order. The products without one come last in both directions, unless `sort_nulls` says otherwise. |
| `searchable()` | The shown locale's text and the driver's fallback locale's, ignoring case and accents unless `without_search_folding()`. A `%` or an `_` in the search matches only itself. |

The database reads the locale's text through its own JSON function, as each engine's manual words it: `summary ->> 'vi'` on PostgreSQL, `json_extract(summary, '$."vi"')` on SQLite, and `json_unquote(json_extract(..))` on MySQL and MariaDB. MySQL and MariaDB return that text in `utf8mb4_bin`, so an alphabetical sort names `utf8mb4_0900_ai_ci` on MySQL and `utf8mb4_uca1400_ai_ci` on MariaDB. No index on the column covers a locale's text, so `halogen:doctor` asks for none. A full-text search matches a translatable column as `Contains` does, beside its index.

A table that another page embeds, such as a relation manager's, has no switcher of its own and shows its page's content locale. A switch on the Edit page reloads it in the locale picked.

## Find the records without a translation

`UntranslatedFilter` offers the panel's content locales, and keeps the records whose column has no value in the one picked: the locale is missing from the map, holds `null`, or holds blank text. It takes a `Json<Value>` or `Option<Json<Value>>` column. It is named after its column, as `filter[summary]=vi`, and labelled after it unless `label` says otherwise.

::include[../../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/filter]{meta='title="src/admin/resources/products.rs"'}

A value that isn't one of the panel's content locales keeps every record.

## Show a translatable entry on the View page

`TextEntry::translatable` shows the record's value in the page's content locale, with the same fallback and mark as a column. It takes the same JSON columns.

::include[../../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/entry]{meta='title="src/admin/resources/products.rs"'}

The infolist's schema carries `locales`, and the View page shows the switcher above the entries. The server reads the entries in the page's `?locale=`, so a switch visits the page in the other locale. The entries of a lazy section and of a row's expansion follow the request's locale too.

## Import and export a translatable column

An [export](../../resources/exports.md#exports) writes a translatable column once for each of the panel's content locales. Each column is named after the table's column and the locale, as `summary_en` and `summary_vi`, and headed with the locale, as "Summary (English)". A cell holds that locale's value as the driver reads it, through the model's accessor and with no fallback, so a translator sees what is missing. The export's dialog lists each locale's column, and a choice of columns names them. An `ExportColumn` of a translatable column changes each locale's column, and the locale follows its `label`.

An [`ImportColumn`](../../resources/exports.md#imports) of a translatable field reads a column of the file for each content locale, named and labelled as the export's, so a file that an export wrote imports as it is. A row gathers the cells into the field's map, which the form validates and writes as an edit's:

| Cell | Result |
|---|---|
| The file has no column for a locale | The record keeps that locale's value |
| A blank cell | The save removes the locale, unless the column is `ignore_blank_state()` |
| Any other text | The locale's value, trimmed and cast as the column says |

`required_mapping()` requires the first locale's column alone, the one that `required()` asks for. A queued export or import names its columns in the panel's content locales, as the request that queued it did.

## Write a driver

Halogen names no translations package. A `TranslationDriver` reads and writes the column on a record of the resource's model, so that its package runs the model's own mutator, accessor and fallback:

| Method | Does |
|---|---|
| `is_translatable` | Whether a model's column holds translations, which the boot asks of each translatable field, column and entry |
| `get_translation` | The record's value in a locale, through the model's accessor, with or without the fallback, and the locale that holds it |
| `set_translation`, `forget_translation` | Set or remove a locale's value on the record in memory, and return a `BoxFuture`, since a package's setter dispatches its event |
| `fallback_locale` | The locale that a read falls back to, which a list's search looks in beside the shown one, or `None` when reads don't fall back |

`get_translation`, `set_translation` and `forget_translation` take the record, the column and the locale, since Laravel Rust keeps no locale of its own. `Panel::translation_driver` takes the driver. A translations plugin gives one over its package, as Translatable does over Spatie's `spatie-laravel-translatable`.

Shop writes its own, which reads and writes the product's summary map as it is and falls back to English:

::include[../../../rust/examples/shop/src/translations.rs#forms/translatable-fields/driver]{meta='title="src/translations.rs"'}

## Checked at boot

The panel fails to boot, and names the resource and the field, column or entry, when:

- a field is `translatable()` and its column isn't a JSON column;
- a text field writes a JSON column without `translatable()`;
- a column searches a JSON column without `translatable()`;
- a translatable field is `unique()`, which can't compare a value across its locales;
- a translatable field, column or entry is declared and the panel names no content locale, or has no translation driver;
- the driver doesn't translate the column;
- `required_locales` names a locale that the panel doesn't list;
- a content locale isn't a BCP 47 tag, is named twice or has no label.

The compiler refuses `TextColumn::translatable`, `TextEntry::translatable` and `UntranslatedFilter::new` over any column but a JSON one.

## Testing

A test sends the whole map, and reads the column back. This one blanks the Vietnamese summary and checks that the save removes it.

::include[../../../rust/examples/shop/docs/forms/tests/samples/translatable_fields.rs#forms/translatable-fields/test]{meta='title="tests/products.rs"'}

`FakeTranslations` in `halogen::testing` is a driver over the records' JSON maps, for a panel that installs no driver of its own. `translates` names each translatable column, and `fallback` the locale that a read falls back to. It runs no mutator, accessor or event. It reads and writes a record through its JSON, so each model that it translates derives `Serialize` and `Deserialize`.

## See also

- How-to: [Validate input](validation.md)
- Explanation: [Form state](form-state.md)
- Reference: [TextColumn](../../tables/text-column.md)
- How-to: [Translate a panel](../../panels/languages.md)
- Testing: [Test forms](../testing/forms.md)
