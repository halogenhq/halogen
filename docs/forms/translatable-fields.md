---
title: Translatable fields
description: Edit a translation per content locale, require specific languages and find missing translations.
type: how-to
related:
  - forms/validation
  - forms/expressions
  - resources/imports
  - resources/exports
---

Store a product summary in several languages while keeping a single product record.

## Store the translations

Give the model a JSON column that maps locale codes to values. Shop uses :rust[`Option<Json<Value>>`]:go[`*db.JSON[any]`] for the summary.

::include[../../rust/examples/shop/src/models/product.rs#forms/translatable-fields/model]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/models/catalog.go#forms/translatable-fields/model]{meta='title="models/catalog.go"'}

## Name the panel's content locales [#name-the-panels-content-locales]

Register each BCP 47 tag once with a display label using :rust[`content_locale`]:go[`ContentLocale`]. Register the translation driver with :rust[`translation_driver`]:go[`TranslationDriver`] on the same panel. The switcher starts with the reader's locale when available. The first configured locale determines what expressions and ordinary required checks read.

::include[../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

## Edit a translation

Mark the field :rust[`translatable`]:go[`Translatable`]. Use the switcher to edit each language before submitting the form.

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/field]{meta='title="admin/products.go"'}

To require both languages, use :rust[`required_locales(["en", "vi"])`]:go[`RequiredLocales("en", "vi")`]. Each must be a content locale of the panel.

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/required-locales]{meta='title="src/admin/resources/products.rs"'}

## How a save sets each locale

Halogen validates each configured locale against the field rules. A summary longer than 160 characters in Vietnamese produces an error at `summary.vi`, even if the user submits from the English tab.

A supplied value sets that translation. On Edit, omitting a locale keeps its value. Clearing it removes that locale's value. The record keeps translations outside the panel's configured locales.

An [expression](expressions.md) testing whether the summary is filled checks English in Shop, even when the user edits Vietnamese.

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/expression]{meta='title="src/admin/resources/products.rs"'}

## Show a translatable column in a list

Mark the table column as translatable. Add :rust[`UntranslatedFilter::new`]:go[`table.NewUntranslatedFilter`] to find products missing a summary in a chosen language.

| Option | Rust | Go | Does |
|---|---|---|---|
| Ordering | `sortable`, `sort_nulls` | `Sortable`, `SortNulls` | Sort translated text and control where missing values appear. |
| Search | `searchable`, `without_search_folding` | `Searchable`, `WithoutSearchFolding` | Search translated text and optionally preserve differences in case and accents. |

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/column]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/column]{meta='title="admin/products.go"'}

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/filter]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/filter]{meta='title="admin/products.go"'}

On the View page, mark the corresponding text entry the same way.

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/entry]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/entry]{meta='title="admin/products.go"'}

## Exchange translations in a file

An [export](../rust/resources/exports.md) separates the column by locale, for example `summary_en` and `summary_vi`. Missing translations leave empty cells. An [import](../rust/resources/imports.md) gathers the locale columns back into the field's map. Use :rust[`required_mapping`]:go[`RequiredMapping`] to require a file column. A blank cell removes that translation unless you set :rust[`ignore_blank_state`]:go[`IgnoreBlankState`].

## Write a driver

Implement :rust[`TranslationDriver`]:go[`halogen.TranslationDriver`] for the way your application stores translations. Keep writes on the in-memory record so the resource saves them with the other fields.

| Option | Rust | Go | Does |
|---|---|---|---|
| Support | `is_translatable` | `IsTranslatable` | Identify supported model columns. |
| Read | `get_translation` | `GetTranslation` | Return the value and the locale it came from. |
| Fallback | `fallback_locale` | `FallbackLocale` | Supply an alternative locale for reads that allow fallback. |
| Write | `set_translation`, `forget_translation` | `SetTranslation`, `ForgetTranslation` | Set or remove one locale's value. |

The panel checks that the driver recognizes the column at boot. Check the model type and column name together when a declaration fails.

::include[../../rust/examples/shop/src/translations.rs#forms/translatable-fields/driver]{meta='title="src/translations.rs"'}

::include[../../go/examples/shop/admin/translations.go#forms/translatable-fields/driver]{meta='title="admin/translations.go"'}
