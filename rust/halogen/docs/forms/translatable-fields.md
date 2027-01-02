# Translatable Fields

Write a field in several languages, require some of them and find what isn't translated yet.

## Introduction

If your store sells in several languages, a product needs its summary in each of them. The `translatable` method keeps them all on one record:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::summary)
            .translatable()
            .max_length(160)])
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
}
```

A switcher at the top of the form picks the language that the field shows. Your team may write the English summary, switch to Vietnamese and write that one, then save both together. They may also [show two languages](#showing-two-languages) and translate one beside the other.

This page is about the content that your team writes. To show the panel itself in another language, see [languages](../panels/languages.md).

## Preparing the application

You need three things: a column for the translations, the list of languages and a driver.

### Storing the translations

The column holds JSON, with one value for each language. In the model, its type is `Option<Json<Value>>`:

```rs title="src/models/product.rs"
/// The line under the name on the store page, in each of the shop's languages, as
/// `{"en": "Soft linen, washed", "vi": "Vải lanh mềm, đã giặt"}`.
pub summary: Option<Json<Value>>,
```

### Choosing the languages

Name the languages your team writes in using `content_locale` on the panel. Each one has a tag, such as `en` or `pt-BR`, and the name that the switcher shows:

```rs title="src/admin/mod.rs"
// The store sells in English and Vietnamese, whatever language the team reads.
.content_locale("en", "English")
.content_locale("vi", "Vietnamese")
.translation_driver(ShopTranslations)
```

Each tag must be a valid language tag (BCP 47), and you may use it once. If you write `pt_BR`, as Laravel names its language files, the column holds the text under `pt-BR`.

The first language is the main one. It's the one that a [condition](#using-the-field-in-a-condition) reads and that a required field asks for.

The example also passes a translation driver to `translation_driver`. The driver reads and writes the column. A translations package may provide one, or you may [write your own](#write-a-driver).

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

By default, the `required` method only asks for the main language. To ask for others, list them using `required_locales`:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components([TextInput::new(Product::summary)
        .translatable()
        .required_locales(["en", "vi"])])
}
```

You don't need to call `required` as well. Each language must be one that the panel lists, or the panel doesn't start.

### Validating a translation

The other [rules](validation.md) apply to every language. If the Vietnamese summary is longer than its limit, the save fails even while the form shows English. The switcher marks Vietnamese, and the error is returned under `summary.vi`.

A translatable field can't be unique.

### Using the field in a condition

A [condition](conditional-fields.md) on a translatable field reads the main language. In this example, a product may be featured once its English summary is filled in:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput, Toggle, field};

use crate::models::Product;

pub fn form(form: Form<Product>) -> Form<Product> {
    form.components((
        TextInput::new(Product::summary).translatable(),
        Toggle::new(Product::featured).visible_when(field(Product::summary).filled()),
    ))
}
```

Filling in the Vietnamese summary alone doesn't change the toggle.

## Showing the translations

Call `translatable` on a [text column](../tables/text-column.md#showing-translated-text) to show the translation in the list. The list then has a switcher of its own:

```rs title="src/admin/resources/products.rs"
TextColumn::new(Product::summary)
    .translatable()
    .sortable()
    .searchable()
    .placeholder("No summary")
    .toggleable(),
```

- Your team sorts by the language they chose. Products without a value in it come last, unless you change that using `sort_nulls`.
- A search looks in the chosen language, and in the driver's fallback language if your panel lists it. It ignores capitals and accents unless you use `without_search_folding`.
- If a product has no translation, the column shows the fallback and names its language.

On the View page, a [text entry](../infolists/text-entry.md) has the same method:

```rs title="src/admin/resources/products.rs"
TextEntry::new(Product::summary)
    .translatable()
    .placeholder("No summary")
    .column_span_full(),
```

A [record's title](../resources/labels-and-urls.md#name-individual-records) may be a translated column too. Its pages, its messages and the selects that offer it name the record in the chosen language, or in the fallback. The selects also sort and search by that name, as a list does with a translated column.

A column or an entry that shows a translated column of a [related record](../tables/relationship-columns.md) needs no method. It shows the chosen language or the fallback, and the list sorts and searches by it.

### Finding missing translations

To see which products still need a translation, add an `UntranslatedFilter` to the list:

```rs title="src/admin/resources/products.rs"
UntranslatedFilter::new(Product::summary)
    .label("Summary not translated into"),
```

The filter offers your languages. When someone picks Vietnamese, the list shows the products without a Vietnamese summary.

## Exporting and importing translations

An [export](../resources/exporting.md) has one column for each language, such as `summary_en` and `summary_vi`. A missing translation is an empty cell.

An [import](../resources/importing.md) reads the same columns. An empty cell removes that translation, unless you use `ignore_blank_state`. If you use `required_mapping`, the file must have the column of the main language.

## Writing a driver

A driver tells Halogen how your application stores its translations. Implement the `TranslationDriver` trait for a type of your own. The shop keeps each summary in a JSON object with one key for each language, so its driver reads and writes that object:

```rs title="src/translations.rs"
use std::any::TypeId;

use halogen::ErasedRecord;
use halogen::custom::BoxFuture;
use halogen::form::{Translation, TranslationDriver};
use laravel::db::Json;
use serde_json::{Map, Value};

use crate::models::Product;

/// Reads and writes the product's summary, falling back to English.
pub struct ShopTranslations;

impl TranslationDriver for ShopTranslations {
    fn is_translatable(&self, model: TypeId, column: &str) -> bool {
        model == TypeId::of::<Product>() && column == "summary"
    }

    fn get_translation(
        &self,
        record: &ErasedRecord<'_>,
        _column: &str,
        locale: &str,
        fallback: bool,
    ) -> laravel::Result<Option<Translation>> {
        let summary = summary(record.downcast_ref::<Product>()?);
        let fallback = self.fallback_locale().filter(|_| fallback);
        Ok([Some(locale), fallback]
            .into_iter()
            .flatten()
            .find_map(|locale| {
                let value = summary.get(locale).filter(|value| !value.is_null())?;
                Some(Translation {
                    value: value.clone(),
                    locale: locale.to_owned(),
                })
            }))
    }

    fn set_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        _column: &'a str,
        locale: &'a str,
        value: Value,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let product = record.downcast_mut::<Product>()?;
            let mut summary = summary(product);
            summary.insert(locale.to_owned(), value);
            product.summary = Some(Json(Value::Object(summary)));
            Ok(())
        })
    }

    fn forget_translation<'a>(
        &'a self,
        record: &'a mut ErasedRecord<'static>,
        _column: &'a str,
        locale: &'a str,
    ) -> BoxFuture<'a, ()> {
        Box::pin(async move {
            let product = record.downcast_mut::<Product>()?;
            let mut summary = summary(product);
            summary.remove(locale);
            product.summary = Some(Json(Value::Object(summary)));
            Ok(())
        })
    }

    fn fallback_locale(&self) -> Option<&str> {
        Some("en")
    }
}

// A product without a summary yet holds `None`.
fn summary(product: &Product) -> Map<String, Value> {
    match &product.summary {
        Some(Json(Value::Object(summary))) => summary.clone(),
        _ => Map::new(),
    }
}
```

Each method answers one question or makes one change:

- `is_translatable` says which columns have translations.
- `get_translation` returns the value and the language it's in. If Halogen allows a fallback, it may return another language.
- `set_translation` and `forget_translation` change the record in memory.
- `fallback_locale` names the language to show when a translation is missing. If you don't want a fallback, return `None`.

Don't write to the database in these methods. Halogen saves the record afterwards, together with its other fields.

If your models use Spatie's laravel-translatable, you don't need to write a driver. The [Translatable plugin](https://halogenhq.dev/plugins/translatable) has one.

## Available methods

| Option | Method | Does |
|---|---|---|
| Field | `translatable` | Keep a value for each language. |
| Required languages | `required_locales` | Require a value in the languages you list. |
| Languages | `content_locale` on a panel | Name a language your team writes in. |
| Driver | `translation_driver` on a panel | Set how translations are stored. |
| Column and entry | `translatable` on a column or entry | Show the chosen language. |
| Sorting and search | `sort_nulls`, `without_search_folding` on a column | Place missing values first, or search the exact text. |
| Filter | `UntranslatedFilter::new` | Find records without a translation. |
| Your driver | `is_translatable`, `get_translation`, `set_translation`, `forget_translation`, `fallback_locale` | Read and write translations. |
