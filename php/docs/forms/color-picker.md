# Color Picker

Let your team pick a color or type its code.

## Introduction

A color picker lets your team choose a color, and saves its code in a text column:

```php title="app/Admin/CategoryResource.php" preview="An open Color picker with blue chosen and the input holding #1d4ed8."
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\ColorPicker;
use Halogen\Form\Form;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Category> */
final class CategoryResource extends Resource
{
    public function recordTitle(Columns $category): Column
    {
        return $category->name;
    }

    public function form(Columns $category): Form
    {
        return Form::make([
            ColorPicker::make($category->color)->nullable(),
        ]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name),
        ]);
    }
}
```

The square in the input opens the picker. If someone already knows the code, they may type it instead.

By default, the column holds a hexadecimal code such as `#1d4ed8`. The server refuses text that isn't a color in that format. If you call the `nullable` method, the input also has a button to clear the color.

Like every field, a color picker has methods for its [label, help and required mark](fields.md).

## Changing the format

You may save the color in another notation using the `format` method. In this example, the store's theme expects OKLCH:

```php title="app/Admin/CategoryResource.php" preview="A Color input holding oklch(0.488 0.243 264.376)."
use Halogen\Form\ColorPicker;
use Halogen\Schema\ColorFormat;

ColorPicker::make($category->color)->nullable()->format(ColorFormat::Oklch),
```

You may choose from these formats:

| Format | In code | Example |
|---|---|---|
| Hexadecimal | `ColorFormat::Hex` | `#f59e0b` |
| RGB | `ColorFormat::Rgb` | `rgb(245 158 11)` |
| HSL | `ColorFormat::Hsl` | `hsl(37.69 92.13% 50.2%)` |
| OKLCH | `ColorFormat::Oklch` | `oklch(0.7686 0.1647 70.08)` |

A picker takes one format and refuses the others.

## Choosing transparency

If the color may be see-through, you may add a slider for its transparency using `alpha`:

```php title="app/Admin/CategoryResource.php" preview="An open Color picker with a second slider for transparency, holding #1d4ed880."
use Halogen\Form\ColorPicker;

ColorPicker::make($category->color)->nullable()->alpha(),
```

The transparency becomes part of the code, as in `#1d4ed880` or `rgb(29 78 216 / 0.5)`. Without this method, the picker only offers solid colors, but the server still accepts a transparent one.

## Suggesting colors

If your store has its own colors, you may show them in the picker using `swatches`:

```php title="app/Admin/CategoryResource.php" preview="An open Color picker with blue, green and orange swatches at the bottom."
use Halogen\Form\ColorPicker;

ColorPicker::make($category->color)->nullable()->swatches('#1d4ed8', '#16a34a', '#ea580c'),
```

Your team chooses one of them with a click. They may still pick any other color.

## Setting a default value

You may start the create page with a color using the `default` method:

```php title="app/Admin/CategoryResource.php" preview="A Color input filled with #1d4ed8 on the create page."
use Halogen\Form\ColorPicker;

ColorPicker::make($category->color)->nullable()->default('#1d4ed8'),
```

If the color depends on who opens the form, pass a function to `defaultUsing`. A [default](fields.md#setting-a-default) never changes a record that already exists.

## Available methods

A color picker also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Color | `ColorPicker::make` | Pick a color and save its code. |
| Notation | `format` | Save RGB, HSL or OKLCH instead of hexadecimal. |
| Transparency | `alpha` | Show a slider for transparency. |
| Palette | `swatches` | Suggest colors in the picker. |
| Initial value | `default`, `defaultUsing` | Prefill the create page. |
