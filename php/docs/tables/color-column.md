# Color Column

Show a swatch beside each color and let your team copy the values.

## Introduction

A color column shows a swatch beside a CSS color such as `#2563eb`. Pass a field that holds one color or a list to `ColorColumn::make`:

```php title="app/Admin/ProductResource.php" preview="Two products with a Colors column: two swatches for the headphones and one for the earbuds, each beside its hex code."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ColorColumn;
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

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
            ColorColumn::make($product->colors),
        ]);
    }
}
```

The code beside the swatch helps your team tell similar shades apart. If the field holds a single color, you may also let them [search](searching.md) for its code using `searchable`.

## Copying several colors

If your team needs the colors for a product page, you may add a copy button using `copyable`. It copies every color in the cell, separated by a comma and a space.

By default, swatches stay on one line. If the field holds a list, you may let it continue on another line using `wrap`:

```php title="app/Admin/ProductResource.php" preview="A Comes in column with three swatches and their codes in the first row, one in the second and a copy button on each row."
use Halogen\Table\ColorColumn;

ColorColumn::make($product->colors)->label('Comes in')->copyable()->wrap(),
```

## Available methods

A color column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Colors | `ColorColumn::make` | Show a swatch and the text of each color. |
| Clipboard | `copyable` | Copy all the color values in the cell. |
| Wrapping | `wrap` | Let swatches take more than one line. |
