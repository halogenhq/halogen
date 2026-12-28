# Code Editor

Let your team edit code or JSON with line numbers.

## Introduction

A code editor lets your team edit code with line numbers. In this example, it holds the data that a product page gives to search engines:

```php title="app/Admin/ProductResource.php" preview="A Structured data editor holding six numbered lines of code."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\CodeEditor;
use Halogen\Form\Form;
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
            CodeEditor::make($product->structured_data)->nullable(),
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

Long lines wrap, and the text is saved as your team wrote it. If you call the `nullable` method, an empty editor saves null.

For a list of names and values, a [key-value field](key-value.md) is easier to fill in. Like every field, a code editor has methods for its [label, help and required mark](fields.md).

## Editing JSON

If the text is JSON, say so using the `language` method:

```php title="app/Admin/ProductResource.php" preview="The same editor with the names and values in color."
use Halogen\Form\CodeEditor;
use Halogen\Schema\Language;

CodeEditor::make($product->structured_data)->nullable()->language(Language::Json),
```

The editor then colors the text, and the server refuses text that isn't valid JSON. JSON is the only language that you may choose.

### Using a JSON column

The editor also works on a JSON column, which your model casts to `array`. Your team sees the value with indentation, and Halogen turns the text back into JSON when someone saves the form. If the text isn't valid JSON, the field shows an error.

By default, the text of a JSON column has no colors. Call `language` here too if you want them.

## Setting a default value

You may start the create page with some code using the `default` method. Write it as text, even for a JSON column:

```php title="app/Admin/ProductResource.php" preview="A Structured data editor on a Create form, starting with one line of JSON."
use Halogen\Form\CodeEditor;
use Halogen\Schema\Language;

CodeEditor::make($product->structured_data)
    ->nullable()
    ->language(Language::Json)
    ->default('{ "@context": "https://schema.org" }'),
```

## Available methods

A code editor also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Editor | `CodeEditor::make` | Edit code or a JSON column. |
| Language | `language` | Color the text and check that it's valid JSON. |
| Default | `default` | Start a new record with some code. |
