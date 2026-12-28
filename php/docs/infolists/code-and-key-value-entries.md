# Code & Key-Value Entries

Show JSON with its syntax highlighted, or a product's specifications as a table of two columns.

## Introduction

A code entry shows text the way a programmer reads it. A key-value entry shows names and values as a table. For example, a product's page may show the data it sends to search engines and the product's specifications.

## Showing code

Pass the field to `CodeEntry::make` and name its language using `language`:

```php title="app/Admin/ProductResource.php" preview="Highlighted JSON with the product’s type, brand and barcode."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\CodeEntry;
use Halogen\Entries\Infolist;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Language;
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
            TextInput::make($product->name)->required(),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            CodeEntry::make($product->structured_data)->language(Language::Json),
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

JSON is the only language that Halogen highlights. Without a language, the entry shows plain text in a monospace font.

The field may hold text or a JSON value. Text appears exactly as you stored it, including its line breaks and spaces. A JSON value is indented for you.

### Copying the code

You may add a copy button using `copyable`:

```php title="app/Admin/ProductResource.php" preview="Highlighted JSON beside a copy button."
CodeEntry::make($product->structured_data)
    ->language(Language::Json)
    ->copyable(),
```

## Showing keys and values

Pass a field that holds a map of text to `KeyValueEntry::make`:

```php title="app/Admin/ProductResource.php" preview="A table with Battery, Bluetooth and Weight beside their values under the headings Key and Value."
use Halogen\Entries\KeyValueEntry;

KeyValueEntry::make($product->specifications),
```

The column holds the map as JSON, so cast it to `array` on the model. If the order of the rows matters, store a list of pairs, such as `[['Battery', '30 hours']]`. The panel doesn't start if the column holds plain text.

A key without a value shows a dash. To let your team edit the same pairs, use a [key-value field](../forms/key-value.md).

### Naming the columns

By default, the headings are Key and Value. You may change them using `keyLabel` and `valueLabel`:

```php title="app/Admin/ProductResource.php" preview="The same table under the headings Specification and Detail."
KeyValueEntry::make($product->specifications)
    ->keyLabel('Specification')
    ->valueLabel('Detail'),
```

## Available methods

Both entries also have the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Code | `CodeEntry::make` | Show text or a JSON value as code. |
| Language | `language` | Highlight JSON. |
| Copy | `copyable` | Copy the code. |
| Keys and values | `KeyValueEntry::make` | Show a map or a list of pairs as a table. |
| Headings | `keyLabel`, `valueLabel` | Replace Key and Value. |
