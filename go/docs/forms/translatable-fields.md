# Translatable Fields

Write a field in several languages, require some of them and find what isn't translated yet.

## Introduction

If your store sells in several languages, a product needs its summary in each of them. The `Translatable` method keeps them all on one record:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products writes a product's summary in each of the store's languages.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Summary).Translatable().MaxLength(160),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

A switcher at the top of the form picks the language that the field shows. Your team may write the English summary, switch to Vietnamese and write that one, then save both together. They may also [show two languages](#showing-two-languages) and translate one beside the other.

This page is about the content that your team writes. To show the panel itself in another language, see [languages](../panels/languages.md).

## Preparing the application

You need three things: a column for the translations, the list of languages and a driver.

### Storing the translations

The column holds JSON, with one value for each language. In the model, its type is `*db.JSON[any]`:

```go title="models/catalog.go"
// Summary is the line under the name on the store page, in each of the
// shop's languages, as {"en": "Soft linen, washed", "vi": "Vải lanh mềm,
// đã giặt"}.
Summary *db.JSON[any] `json:"summary"`
```

### Choosing the languages

Name the languages your team writes in using `ContentLocale` on the panel. Each one has a tag, such as `en` or `pt-BR`, and the name that the switcher shows:

```go title="admin/panel.go"
// The store sells in English and Vietnamese, whatever language the team reads.
ContentLocale("en", "English").
ContentLocale("vi", "Vietnamese").
TranslationDriver(translations{}).
```

Each tag must be a valid language tag (BCP 47), and you may use it once. If you write `pt_BR`, as Laravel names its language files, the column holds the text under `pt-BR`.

The first language is the main one. It's the one that a [condition](#using-the-field-in-a-condition) reads and that a required field asks for.

The example also passes a translation driver to `TranslationDriver`. The driver reads and writes the column. A translations package may provide one, or you may [write your own](#write-a-driver).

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

By default, the `Required` method only asks for the main language. To ask for others, list them using `RequiredLocales`:

```go title="admin/products.go"

// TranslatedSummaryForm asks for the summary in both of the shop's languages.
func TranslatedSummaryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Summary).Translatable().RequiredLocales("en", "vi"),
	)
}

```

You don't need to call `Required` as well. Each language must be one that the panel lists, or the panel doesn't start.

### Validating a translation

The other [rules](validation.md) apply to every language. If the Vietnamese summary is longer than its limit, the save fails even while the form shows English. The switcher marks Vietnamese, and the error is returned under `summary.vi`.

A translatable field can't be unique.

### Using the field in a condition

A [condition](conditional-fields.md) on a translatable field reads the main language. In this example, a product may be featured once its English summary is filled in:

```go title="admin/products.go"

// FeaturedSummaryForm offers to feature a product once it has a summary.
func FeaturedSummaryForm(p *models.Product) *form.Form {
	return form.New(
		form.NewTextInput(&p.Summary).Translatable(),
		form.NewToggle(&p.Featured).VisibleWhen(form.Field(&p.Summary).Filled()),
	)
}

```

Filling in the Vietnamese summary alone doesn't change the toggle.

## Showing the translations

Call `Translatable` on a [text column](../tables/text-column.md#showing-translated-text) to show the translation in the list. The list then has a switcher of its own:

```go title="admin/products.go"
table.NewTextColumn(&p.Summary).
	Translatable().
	Sortable().
	Searchable().
	Placeholder("No summary").
	Toggleable(),
```

- Your team sorts by the language they chose. Products without a value in it come last, unless you change that using `SortNulls`.
- A search looks in the chosen language, and in the driver's fallback language if your panel lists it. It ignores capitals and accents unless you use `WithoutSearchFolding`.
- If a product has no translation, the column shows the fallback and names its language.

On the View page, a [text entry](../infolists/text-entry.md) has the same method:

```go title="admin/products.go"
entries.NewTextEntry(&p.Summary).
	Translatable().
	Placeholder("No summary").
	ColumnSpanFull(),
```

A [record's title](../resources/labels-and-urls.md#name-individual-records) may be a translated column too. Its pages, its messages and the selects that offer it name the record in the chosen language, or in the fallback. The selects also sort and search by that name, as a list does with a translated column.

A column or an entry that shows a translated column of a [related record](../tables/relationship-columns.md) needs no method. It shows the chosen language or the fallback, and the list sorts and searches by it.

### Finding missing translations

To see which products still need a translation, add a `NewUntranslatedFilter` to the list:

```go title="admin/products.go"
table.NewUntranslatedFilter(&p.Summary).Label("Summary not translated into"),
```

The filter offers your languages. When someone picks Vietnamese, the list shows the products without a Vietnamese summary.

## Exporting and importing translations

An [export](../resources/exporting.md) has one column for each language, such as `summary_en` and `summary_vi`. A missing translation is an empty cell.

An [import](../resources/importing.md) reads the same columns. An empty cell removes that translation, unless you use `IgnoreBlankState`. If you use `RequiredMapping`, the file must have the column of the main language.

## Writing a driver

A driver tells Halogen how your application stores its translations. Implement the `halogen.TranslationDriver` interface for a type of your own. The shop keeps each summary in a JSON object with one key for each language, so its driver reads and writes that object:

```go title="admin/translations.go"
import (
	"context"
	"fmt"
	"maps"

	"go.laravel.com/db"

	"shop/models"
)

// translations reads and writes the product's summary as the JSON map that its
// column holds, falling back to English.
type translations struct{}

func (translations) IsTranslatable(model any, column string) bool {
	_, isProduct := model.(*models.Product)

	return isProduct && column == "summary"
}

func (t translations) GetTranslation(ctx context.Context, record any, column, locale string, fallback bool) (any, string, bool, error) {
	summary, err := summaryOf(record, column)
	if err != nil {
		return nil, "", false, err
	}
	locales := []string{locale}
	if fallback {
		locales = append(locales, t.FallbackLocale(ctx))
	}
	for _, locale := range locales {
		if value, ok := summary[locale]; ok && value != nil {
			return value, locale, true, nil
		}
	}

	return nil, "", false, nil
}

func (translations) SetTranslation(_ context.Context, record any, column, locale string, value any) error {
	summary, err := summaryOf(record, column)
	if err != nil {
		return err
	}
	summary[locale] = value
	record.(*models.Product).Summary = &db.JSON[any]{V: summary}

	return nil
}

func (translations) ForgetTranslation(_ context.Context, record any, column, locale string) error {
	summary, err := summaryOf(record, column)
	if err != nil {
		return err
	}
	delete(summary, locale)
	record.(*models.Product).Summary = &db.JSON[any]{V: summary}

	return nil
}

func (translations) FallbackLocale(context.Context) string {
	return "en"
}

// A copy of the summary's map: a change in place would reach every copy of the product that shares it.
func summaryOf(record any, column string) (map[string]any, error) {
	product, ok := record.(*models.Product)
	if !ok || column != "summary" {
		return nil, fmt.Errorf("translations: %T's %s isn't translatable", record, column)
	}
	var held map[string]any
	if product.Summary != nil {
		held, _ = product.Summary.V.(map[string]any)
	}
	if held == nil {
		return map[string]any{}, nil
	}

	return maps.Clone(held), nil
}

```

Each method answers one question or makes one change:

- `IsTranslatable` says which columns have translations.
- `GetTranslation` returns the value and the language it's in. If Halogen allows a fallback, it may return another language.
- `SetTranslation` and `ForgetTranslation` change the record in memory.
- `FallbackLocale` names the language to show when a translation is missing. If you don't want a fallback, return an empty string.

Don't write to the database in these methods. Halogen saves the record afterwards, together with its other fields.

If your models use Spatie's laravel-translatable, you don't need to write a driver. The [Translatable plugin](https://halogenhq.dev/plugins/translatable) has one.

## Available methods

| Option | Method | Does |
|---|---|---|
| Field | `Translatable` | Keep a value for each language. |
| Required languages | `RequiredLocales` | Require a value in the languages you list. |
| Languages | `ContentLocale` on a panel | Name a language your team writes in. |
| Driver | `TranslationDriver` on a panel | Set how translations are stored. |
| Column and entry | `Translatable` on a column or entry | Show the chosen language. |
| Sorting and search | `SortNulls`, `WithoutSearchFolding` on a column | Place missing values first, or search the exact text. |
| Filter | `table.NewUntranslatedFilter` | Find records without a translation. |
| Your driver | `IsTranslatable`, `GetTranslation`, `SetTranslation`, `ForgetTranslation`, `FallbackLocale` | Read and write translations. |
