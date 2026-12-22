---
title: Translatable Fields
description: Write a field in several languages, require some of them and find what isn't translated yet.
type: how-to
related:
  - panels/languages
  - forms/validation
  - forms/conditional-fields
  - tables/text-column
---

## Introduction

If your store sells in several languages, a product needs its summary in each of them. The :rust[`translatable`]:go[`Translatable`] method keeps them all on one record:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/field]{meta='title="admin/products.go"'}

A switcher at the top of the form shows one language at a time. Your team may write the English summary, switch to Vietnamese and write that one, then save both together.

This is about what your store publishes. To show the panel itself in another language, see [languages](../panels/languages.md).

## Preparing the application

### Storing the translations

The column holds JSON, with one value for each language. In the model, its type is :rust[`Option<Json<Value>>`]:go[`*db.JSON[any]`]:

::include[../../rust/examples/shop/src/models/product.rs#forms/translatable-fields/model]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/models/catalog.go#forms/translatable-fields/model]{meta='title="models/catalog.go"'}

### Choosing the languages [#name-the-panels-content-locales]

Name the languages your team writes in using :rust[`content_locale`]:go[`ContentLocale`] on the panel. Each one has a tag, such as `en` or `pt-BR`, and the name shown in the switcher:

::include[../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

Each tag must be a valid language tag (BCP 47) that you use once, and each name must have some text. Otherwise the panel doesn't start.

The first language is the main one. It's the one a [condition](#using-the-field-in-a-condition) reads and a required field asks for.

You also need a translation driver, which reads and writes the column. Pass it to :rust[`translation_driver`]:go[`TranslationDriver`] on the panel, as above. A translations package may provide one, or you may [write your own](#write-a-driver).

The panel doesn't start if a form has a translatable field and one of these is missing: the languages, the driver or the JSON column. It also doesn't start if the driver doesn't know the column.

## Editing the translations

The form opens in the language named in the address, as in `?locale=vi`. Without one, it opens in the reader's own language if your panel lists it. If only a related one is listed, such as `pt-BR` for a reader of `pt-PT`, the form uses that. Otherwise it opens in the main language.

Switching languages sends nothing to the server, and the text already typed stays in the form.

The switcher marks the languages that have an error or a missing value. Since the address of the page holds the language, you may share a link to it.

When someone saves, each language is stored by itself:

- A value replaces the translation in that language.
- An empty value removes it.
- A language that a request leaves out keeps its value.
- A language your panel doesn't list keeps its value too.

### Requiring a translation

The :rust[`required`]:go[`Required`] method only asks for the main language. To ask for others, list them using :rust[`required_locales`]:go[`RequiredLocales`]:

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/required-locales]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/translatable-fields/admin/products.go#forms/translatable-fields/required-locales]{meta='title="admin/products.go"'}

You don't need to call :rust[`required`]:go[`Required`] as well. Each language must be one of the panel's, or the panel doesn't start.

### Validating a translation

The other [rules](validation.md) apply to every language. If the Vietnamese summary is longer than 160 characters, saving fails even when the form shows English. The error is under `summary.vi`, and the switcher marks Vietnamese.

A translatable field can't be unique.

### Using the field in a condition

A [condition](conditional-fields.md) on a translatable field reads the main language. In this example, a product may be featured once its English summary is filled in:

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/expression]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/translatable-fields/admin/products.go#forms/translatable-fields/expression]{meta='title="admin/products.go"'}

The toggle doesn't change if someone only fills in the Vietnamese one.

## Showing the translations

Call :rust[`translatable`]:go[`Translatable`] on a [text column](../tables/text-column.md#showing-translated-text) to show the translation in the list. The list then has a switcher of its own:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/column]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/column]{meta='title="admin/products.go"'}

Your team sorts by the language they chose. Products without a value in it come last, unless you change that with :rust[`sort_nulls`]:go[`SortNulls`]. A search also looks in the driver's fallback language, if your panel lists it. It ignores capitals and accents unless you use :rust[`without_search_folding`]:go[`WithoutSearchFolding`].

If a product has no translation, the column shows the fallback and names its language.

You may call the same method on the View page's [text entry](../infolists/text-entry.md):

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/entry]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/entry]{meta='title="admin/products.go"'}

### Finding missing translations

To see which products still need a translation, add :rust[an `UntranslatedFilter`]:go[a `NewUntranslatedFilter`] to the list:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/filter]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/filter]{meta='title="admin/products.go"'}

The filter lists your languages. When someone picks Vietnamese, the list shows the products without a Vietnamese summary.

## Exporting and importing translations

An [export](../resources/exporting.md) has one column for each language, such as `summary_en` and `summary_vi`. A missing translation is an empty cell.

An [import](../resources/importing.md) reads the same columns. If you use :rust[`required_mapping`]:go[`RequiredMapping`], the file must have them. An empty cell removes that translation, unless you use :rust[`ignore_blank_state`]:go[`IgnoreBlankState`].

## Writing a driver [#write-a-driver]

A driver tells Halogen how your application stores its translations. Implement :rust[the `TranslationDriver` trait]:go[the `halogen.TranslationDriver` interface] for a type of your own. Shop stores each product summary in a JSON object keyed by language tag, so its driver reads and writes that object:

::include[../../rust/examples/shop/src/translations.rs#forms/translatable-fields/driver]{meta='title="src/translations.rs"'}

::include[../../go/examples/shop/admin/translations.go#forms/translatable-fields/driver]{meta='title="admin/translations.go"'}

It answers these questions for Halogen:

- :rust[`is_translatable`]:go[`IsTranslatable`] says which columns have translations. The panel asks when it starts.
- :rust[`get_translation`]:go[`GetTranslation`] returns the value and the language it's in. If Halogen allows a fallback, it may return another language.
- :rust[`set_translation`]:go[`SetTranslation`] and :rust[`forget_translation`]:go[`ForgetTranslation`] change the record in memory.
- :rust[`fallback_locale`]:go[`FallbackLocale`] names the language to show when a translation is missing.

Don't write to the database in these methods. Halogen saves the record afterwards, together with its other fields.

If you don't want a fallback, return :rust[`None`]:go[an empty string] from :rust[`fallback_locale`]:go[`FallbackLocale`].

## Available methods

| Option | Rust | Go | Does |
|---|---|---|---|
| Field | `translatable` | `Translatable` | Keep a value for each language. |
| Required languages | `required_locales` | `RequiredLocales` | Require a value in the languages you list. |
| Languages | `content_locale` on a panel | `ContentLocale` on a panel | Name a language your team writes in. |
| Driver | `translation_driver` on a panel | `TranslationDriver` on a panel | Set how translations are stored. |
| Column and entry | `translatable` on a column or entry | `Translatable` on a column or entry | Show the chosen language. |
| Sorting and search | `sort_nulls`, `without_search_folding` on a column | `SortNulls`, `WithoutSearchFolding` on a column | Place missing values first, or search the exact text. |
| Filter | `UntranslatedFilter::new` | `table.NewUntranslatedFilter` | Find records without a translation. |
| Your driver | `is_translatable`, `get_translation`, `set_translation`, `forget_translation`, `fallback_locale` | `IsTranslatable`, `GetTranslation`, `SetTranslation`, `ForgetTranslation`, `FallbackLocale` | Read and write translations. |
