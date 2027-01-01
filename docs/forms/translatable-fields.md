---
title: Translatable Fields
description: Write a field in several languages, require some of them and find what isn't translated yet.
---

## Introduction

If your store sells in several languages, a product needs its summary in each of them. The :rust[`translatable`]:go[`Translatable`]:php[`translatable`] method keeps them all on one record:

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/field]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/translatable-fields/admin/resource.go#forms/translatable-fields/field]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Forms/TranslatableFields/ProductResource.php#forms/translatable-fields/field]{meta='title="app/Admin/ProductResource.php"'}

A switcher at the top of the form picks the language that the field shows. Your team may write the English summary, switch to Vietnamese and write that one, then save both together. They may also [show two languages](#showing-two-languages) and translate one beside the other.

This page is about the content that your team writes. To show the panel itself in another language, see [languages](../panels/languages.md).

## Preparing the application

You need three things: a column for the translations, the list of languages and a driver.

### Storing the translations

The column holds JSON, with one value for each language. :rust[In the model, its type is `Option<Json<Value>>`:]:go[In the model, its type is `*db.JSON[any]`:]:php[In the model, cast it to an array:]

::include[../../rust/examples/shop/src/models/product.rs#forms/translatable-fields/model]{meta='title="src/models/product.rs"'}

::include[../../go/examples/shop/models/catalog.go#forms/translatable-fields/model]{meta='title="models/catalog.go"'}

::include[../../php/examples/shop/app/Models/Product.php#forms/translatable-fields/model]{meta='title="app/Models/Product.php"'}

### Choosing the languages [#name-the-panels-content-locales]

Name the languages your team writes in using :rust[`content_locale`]:go[`ContentLocale`]:php[`contentLocale`] on the panel. Each one has a tag, such as `en` or `pt-BR`, and the name that the switcher shows:

::include[../../rust/examples/shop/src/admin/mod.rs#forms/translatable-fields/panel]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#forms/translatable-fields/panel]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/app/Providers/AdminPanelProvider.php#forms/translatable-fields/panel]{meta='title="app/Providers/AdminPanelProvider.php"'}

Each tag must be a valid language tag (BCP 47), and you may use it once. If you write `pt_BR`, as Laravel names its language files, the column holds the text under `pt-BR`.

The first language is the main one. It's the one that a [condition](#using-the-field-in-a-condition) reads and that a required field asks for.

The example also passes a translation driver to :rust[`translation_driver`]:go[`TranslationDriver`]:php[`translationDriver`]. The driver reads and writes the column. A translations package may provide one, or you may [write your own](#write-a-driver).

The panel doesn't start if a form has a translatable field and the languages, the driver or the JSON column is missing. It also doesn't start if the driver doesn't know the column.

## Editing the translations

The form opens in the language named in the page's address, as in `?locale=vi`, so you may share a link to one language. Without a language in the address, Halogen picks the first of these that you list:

- The user's own language.
- A related one, such as `pt-BR` for someone who reads `pt-PT`.
- The main language.

Switching languages sends nothing to the server, and the text already typed stays in the form. The switcher has an asterisk beside each language that a field requires. It also marks the languages that have an error or a missing value. The label of a required field has an asterisk only in the languages that need a value.

When someone saves, each language is stored by itself:

- A value replaces the translation in that language.
- An empty value removes it.
- A language that a request leaves out keeps its value.
- A language your panel doesn't list keeps its value too.

### Showing two languages

To translate a text, it helps to see it. The button beside the switcher shows each translatable field twice, in the language of the switcher and in a second one. You don't need to set anything up: every form with two languages or more has the button.

- Both inputs may be edited, and each has its language in its label, such as "Summary (Vietnamese)".
- The two sit side by side, or one under the other where the form is narrow, such as on a phone.
- The second language is the main one, or the next one if the form already shows the main one. If your panel lists three languages or more, a second switcher picks another.
- The browser remembers the choice, so the next record opens with the same two languages.

Fields [joined under one label](layout.md#fused-group) show one language.

### Requiring a translation

By default, the :rust[`required`]:go[`Required`]:php[`required`] method only asks for the main language. To ask for others, list them using :rust[`required_locales`]:go[`RequiredLocales`]:php[`requiredLocales`]:

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/required-locales]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/translatable-fields/admin/products.go#forms/translatable-fields/required-locales]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/translatable-fields.php#forms/translatable-fields/required-locales]{meta='title="app/Admin/ProductResource.php"'}

You don't need to call :rust[`required`]:go[`Required`]:php[`required`] as well. Each language must be one that the panel lists, or the panel doesn't start.

### Validating a translation

The other [rules](validation.md) apply to every language. If the Vietnamese summary is longer than its limit, the save fails even while the form shows English. The switcher marks Vietnamese, and the error is returned under `summary.vi`.

A translatable field can't be unique.

### Using the field in a condition

A [condition](conditional-fields.md) on a translatable field reads the main language. In this example, a product may be featured once its English summary is filled in:

::include[../../rust/examples/shop/docs/forms/src/translatable_fields.rs#forms/translatable-fields/expression]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/forms/translatable-fields/admin/products.go#forms/translatable-fields/expression]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/forms/translatable-fields.php#forms/translatable-fields/expression]{meta='title="app/Admin/ProductResource.php"'}

Filling in the Vietnamese summary alone doesn't change the toggle.

## Showing the translations

Call :rust[`translatable`]:go[`Translatable`]:php[`translatable`] on a [text column](../tables/text-column.md#showing-translated-text) to show the translation in the list. The list then has a switcher of its own:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/column]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/column]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/app/Admin/ProductResource.php#forms/translatable-fields/column]{meta='title="app/Admin/ProductResource.php"'}

- Your team sorts by the language they chose. Products without a value in it come last, unless you change that using :rust[`sort_nulls`]:go[`SortNulls`]:php[`sortNulls`].
- A search looks in the chosen language, and in the driver's fallback language if your panel lists it. It ignores capitals and accents unless you use :rust[`without_search_folding`]:go[`WithoutSearchFolding`]:php[`withoutSearchFolding`].
- If a product has no translation, the column shows the fallback and names its language.

On the View page, a [text entry](../infolists/text-entry.md) has the same method:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/entry]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/entry]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/app/Admin/ProductResource.php#forms/translatable-fields/entry]{meta='title="app/Admin/ProductResource.php"'}

A [record's title](../resources/labels-and-urls.md#name-individual-records) may be a translated column too. Its pages, its messages and the selects that offer it name the record in the chosen language, or in the fallback. The selects also sort and search by that name, as a list does with a translated column.

A column or an entry that shows a translated column of a [related record](../tables/relationship-columns.md) needs no method. It shows the chosen language or the fallback, and the list sorts and searches by it.

### Finding missing translations

To see which products still need a translation, add :rust[an `UntranslatedFilter`]:go[a `NewUntranslatedFilter`]:php[an `UntranslatedFilter`] to the list:

::include[../../rust/examples/shop/src/admin/resources/products.rs#forms/translatable-fields/filter]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/admin/products.go#forms/translatable-fields/filter]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/app/Admin/ProductResource.php#forms/translatable-fields/filter]{meta='title="app/Admin/ProductResource.php"'}

The filter offers your languages. When someone picks Vietnamese, the list shows the products without a Vietnamese summary.

## Exporting and importing translations

An [export](../resources/exporting.md) has one column for each language, such as `summary_en` and `summary_vi`. A missing translation is an empty cell.

An [import](../resources/importing.md) reads the same columns. An empty cell removes that translation, unless you use :rust[`ignore_blank_state`]:go[`IgnoreBlankState`]:php[`ignoreBlankState`]. If you use :rust[`required_mapping`]:go[`RequiredMapping`]:php[`requiredMapping`], the file must have the column of the main language.

## Writing a driver [#write-a-driver]

A driver tells Halogen how your application stores its translations. :rust[Implement the `TranslationDriver` trait for a type of your own.]:go[Implement the `halogen.TranslationDriver` interface for a type of your own.]:php[Write a class that implements the `TranslationDriver` interface.] The shop keeps each summary in a JSON object with one key for each language, so its driver reads and writes that object:

::include[../../rust/examples/shop/src/translations.rs#forms/translatable-fields/driver]{meta='title="src/translations.rs"'}

::include[../../go/examples/shop/admin/translations.go#forms/translatable-fields/driver]{meta='title="admin/translations.go"'}

::include[../../php/examples/shop/app/Admin/ProductTranslations.php#forms/translatable-fields/driver]{meta='title="app/Admin/ProductTranslations.php"'}

Each method answers one question or makes one change:

- :rust[`is_translatable`]:go[`IsTranslatable`]:php[`isTranslatable`] says which columns have translations.
- :rust[`get_translation`]:go[`GetTranslation`]:php[`getTranslation`] returns the value and the language it's in. If Halogen allows a fallback, it may return another language.
- :rust[`set_translation`]:go[`SetTranslation`]:php[`setTranslation`] and :rust[`forget_translation`]:go[`ForgetTranslation`]:php[`forgetTranslation`] change the record in memory.
- :rust[`fallback_locale`]:go[`FallbackLocale`]:php[`fallbackLocale`] names the language to show when a translation is missing. If you don't want a fallback, return :rust[`None`]:go[an empty string]:php[`null`].

Don't write to the database in these methods. Halogen saves the record afterwards, together with its other fields.

If your models use Spatie's laravel-translatable, you don't need to write a driver. The [Translatable plugin](https://halogenhq.dev/plugins/translatable) has one.

## Available methods

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Field | `translatable` | `Translatable` | `translatable` | Keep a value for each language. |
| Required languages | `required_locales` | `RequiredLocales` | `requiredLocales` | Require a value in the languages you list. |
| Languages | `content_locale` on a panel | `ContentLocale` on a panel | `contentLocale` on a panel | Name a language your team writes in. |
| Driver | `translation_driver` on a panel | `TranslationDriver` on a panel | `translationDriver` on a panel | Set how translations are stored. |
| Column and entry | `translatable` on a column or entry | `Translatable` on a column or entry | `translatable` on a column or entry | Show the chosen language. |
| Sorting and search | `sort_nulls`, `without_search_folding` on a column | `SortNulls`, `WithoutSearchFolding` on a column | `sortNulls`, `withoutSearchFolding` on a column | Place missing values first, or search the exact text. |
| Filter | `UntranslatedFilter::new` | `table.NewUntranslatedFilter` | `UntranslatedFilter::make` | Find records without a translation. |
| Your driver | `is_translatable`, `get_translation`, `set_translation`, `forget_translation`, `fallback_locale` | `IsTranslatable`, `GetTranslation`, `SetTranslation`, `ForgetTranslation`, `FallbackLocale` | `isTranslatable`, `getTranslation`, `setTranslation`, `forgetTranslation`, `fallbackLocale` | Read and write translations. |
