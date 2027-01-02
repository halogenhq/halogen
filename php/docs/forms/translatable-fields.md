# Translatable Fields

Write a field in several languages, require some of them and find what isn't translated yet.

## Introduction

If your store sells in several languages, a product needs its summary in each of them. The `translatable` method keeps them all on one record:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->summary)->translatable()->maxLength(160),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
```

A switcher at the top of the form picks the language that the field shows. Your team may write the English summary, switch to Vietnamese and write that one, then save both together. They may also [show two languages](#showing-two-languages) and translate one beside the other.

This page is about the content that your team writes. To show the panel itself in another language, see [languages](../panels/languages.md).

## Preparing the application

You need three things: a column for the translations, the list of languages and a driver.

### Storing the translations

The column holds JSON, with one value for each language. In the model, cast it to an array:

```php title="app/Models/Product.php"
'summary' => 'array',
```

### Choosing the languages

Name the languages your team writes in using `contentLocale` on the panel. Each one has a tag, such as `en` or `pt-BR`, and the name that the switcher shows:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\ProductTranslations;

// The store sells in English and Vietnamese, whatever language the team reads.
->contentLocale('en', 'English')
->contentLocale('vi', 'Vietnamese')
->translationDriver(ProductTranslations::class)
```

Each tag must be a valid language tag (BCP 47), and you may use it once. If you write `pt_BR`, as Laravel names its language files, the column holds the text under `pt-BR`.

The first language is the main one. It's the one that a [condition](#using-the-field-in-a-condition) reads and that a required field asks for.

The example also passes a translation driver to `translationDriver`. The driver reads and writes the column. A translations package may provide one, or you may [write your own](#write-a-driver).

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

By default, the `required` method only asks for the main language. To ask for others, list them using `requiredLocales`:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\TextInput;

TextInput::make($product->summary)->translatable()->requiredLocales('en', 'vi'),
```

You don't need to call `required` as well. Each language must be one that the panel lists, or the panel doesn't start.

### Validating a translation

The other [rules](validation.md) apply to every language. If the Vietnamese summary is longer than its limit, the save fails even while the form shows English. The switcher marks Vietnamese, and the error is returned under `summary.vi`.

A translatable field can't be unique.

### Using the field in a condition

A [condition](conditional-fields.md) on a translatable field reads the main language. In this example, a product may be featured once its English summary is filled in:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\Toggle;

use function Halogen\Form\field;

TextInput::make($product->summary)->translatable(),
Toggle::make($product->featured)->visibleWhen(field($product->summary)->filled()),
```

Filling in the Vietnamese summary alone doesn't change the toggle.

## Showing the translations

Call `translatable` on a [text column](../tables/text-column.md#showing-translated-text) to show the translation in the list. The list then has a switcher of its own:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\TextColumn;

TextColumn::make($product->summary)
    ->translatable()
    ->sortable()
    ->searchable()
    ->placeholder('No summary')
    ->toggleable(),
```

- Your team sorts by the language they chose. Products without a value in it come last, unless you change that using `sortNulls`.
- A search looks in the chosen language, and in the driver's fallback language if your panel lists it. It ignores capitals and accents unless you use `withoutSearchFolding`.
- If a product has no translation, the column shows the fallback and names its language.

On the View page, a [text entry](../infolists/text-entry.md) has the same method:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\TextEntry;

TextEntry::make($product->summary)
    ->translatable()
    ->placeholder('No summary')
    ->columnSpanFull(),
```

A [record's title](../resources/labels-and-urls.md#name-individual-records) may be a translated column too. Its pages, its messages and the selects that offer it name the record in the chosen language, or in the fallback. The selects also sort and search by that name, as a list does with a translated column.

A column or an entry that shows a translated column of a [related record](../tables/relationship-columns.md) needs no method. It shows the chosen language or the fallback, and the list sorts and searches by it.

### Finding missing translations

To see which products still need a translation, add an `UntranslatedFilter` to the list:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\UntranslatedFilter;

UntranslatedFilter::make($product->summary)->label('Summary not translated into'),
```

The filter offers your languages. When someone picks Vietnamese, the list shows the products without a Vietnamese summary.

## Exporting and importing translations

An [export](../resources/exporting.md) has one column for each language, such as `summary_en` and `summary_vi`. A missing translation is an empty cell.

An [import](../resources/importing.md) reads the same columns. An empty cell removes that translation, unless you use `ignoreBlankState`. If you use `requiredMapping`, the file must have the column of the main language.

## Writing a driver

A driver tells Halogen how your application stores its translations. Write a class that implements the `TranslationDriver` interface. The shop keeps each summary in a JSON object with one key for each language, so its driver reads and writes that object:

```php title="app/Admin/ProductTranslations.php"
use App\Models\Product;
use Halogen\I18n\Translation;
use Halogen\I18n\TranslationDriver;
use Illuminate\Database\Eloquent\Model;
use InvalidArgumentException;

final class ProductTranslations implements TranslationDriver
{
    public function isTranslatable(Model $model, string $column): bool
    {
        return $model instanceof Product && $column === 'summary';
    }

    public function getTranslation(Model $record, string $column, string $locale, bool $fallback): ?Translation
    {
        $summary = $this->product($record)->summary ?? [];
        foreach ($fallback ? [$locale, $this->fallbackLocale()] : [$locale] as $one) {
            if (isset($summary[$one])) {
                return new Translation($summary[$one], $one);
            }
        }

        return null;
    }

    public function setTranslation(Model $record, string $column, string $locale, string $value): void
    {
        $product = $this->product($record);
        $product->summary = [...$product->summary ?? [], $locale => $value];
    }

    public function forgetTranslation(Model $record, string $column, string $locale): void
    {
        $product = $this->product($record);
        $product->summary = array_diff_key($product->summary ?? [], [$locale => true]);
    }

    public function fallbackLocale(): string
    {
        return 'en';
    }

    private function product(Model $record): Product
    {
        return $record instanceof Product ? $record : throw new InvalidArgumentException($record::class.' has no translations.');
    }
}
```

Each method answers one question or makes one change:

- `isTranslatable` says which columns have translations.
- `getTranslation` returns the value and the language it's in. If Halogen allows a fallback, it may return another language.
- `setTranslation` and `forgetTranslation` change the record in memory.
- `fallbackLocale` names the language to show when a translation is missing. If you don't want a fallback, return `null`.

Don't write to the database in these methods. Halogen saves the record afterwards, together with its other fields.

If your models use Spatie's laravel-translatable, you don't need to write a driver. The [Translatable plugin](https://halogenhq.dev/plugins/translatable) has one.

## Available methods

| Option | Method | Does |
|---|---|---|
| Field | `translatable` | Keep a value for each language. |
| Required languages | `requiredLocales` | Require a value in the languages you list. |
| Languages | `contentLocale` on a panel | Name a language your team writes in. |
| Driver | `translationDriver` on a panel | Set how translations are stored. |
| Column and entry | `translatable` on a column or entry | Show the chosen language. |
| Sorting and search | `sortNulls`, `withoutSearchFolding` on a column | Place missing values first, or search the exact text. |
| Filter | `UntranslatedFilter::make` | Find records without a translation. |
| Your driver | `isTranslatable`, `getTranslation`, `setTranslation`, `forgetTranslation`, `fallbackLocale` | Read and write translations. |
