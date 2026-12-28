# Progress Column

Compare a number with a target and change the bar's color as it fills.

## Introduction

A progress column shows a number beside a bar. For example, if a shelf holds 100 units, pass the stock to `ProgressColumn::make` and the capacity to `maxValue`:

```php title="app/Admin/ProductResource.php" preview="A sortable Stock column with a quarter-full bar for 25 of 100 and a longer bar for 64 of 100."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\ProgressColumn;
use Halogen\Table\Table;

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
            ProgressColumn::make($product->stock)->maxValue(100)->sortable(),
        ]);
    }
}
```

The column must hold a number. If it doesn't, the panel fails to start.

If you have 110 units, the bar is full and the text still reads **110 of 100**. [Sorting](columns.md#sorting-and-searching) uses the actual number, even when each row has a different maximum.

## Choosing a maximum

Every progress column needs a maximum. If you use the same number for every row, it must be greater than zero.

### Using another field

To compare a sale price with the regular price, pass the regular price to `max`. If there's no sale price, you may show a message using `placeholder`:

```php title="app/Admin/ProductResource.php" preview="A Sale price column with 199 of 249 and Not on sale for the second product."
use Halogen\Table\ProgressColumn;

ProgressColumn::make($product->sale_price)->max($product->price)->placeholder('Not on sale'),
```

If the maximum is missing or zero, or if the user may not see it, the cell shows the value alone.

### Calculating the maximum

If the maximum depends on the record, use `maxUsing`. In this example, the warehouse keeps a minimum and a maximum stock level for each product. The function runs on the server and returns the second number:

```php title="app/Admin/ProductResource.php" preview="A Stock column showing 25 of 60 for one product and 64 of 120 for another."
use App\Models\Product;

ProgressColumn::make($product->stock)
    ->maxUsing(fn (Product $product): ?int => $product->stock_levels[1] ?? null),
```

To show the number without a bar, return `null`.

:::warning
Everyone who sees the column can read the maximum. If you calculate it from a private value, [restrict the column](columns.md#restricting-access-to-a-column).
:::

## Changing the bar's color

By default, a bar uses the primary color and changes to the success color when it's full. You may set the starting color using `color` and change it at certain percentages using `thresholds`.

In this example, the bar starts red, turns amber at 20% and green at 50%:

```php title="app/Admin/ProductResource.php" preview="A Stock column with an amber bar beside 25 of 100 and a green bar beside 64 of 100."
use Halogen\Schema\Color;
use Halogen\Table\ProgressColumn;

ProgressColumn::make($product->stock)
    ->maxValue(100)
    ->color(Color::Danger)
    ->thresholds([20 => Color::Warning, 50 => Color::Success]),
```

Halogen uses the highest threshold the value reaches. If you give the same percentage two colors, the last one wins.

### Warning when a value gets too high

Sometimes a full bar is bad news. If a product's cost reaches its selling price, you earn nothing from it. In that case, use `lowerIsBetter`. The bar shows a warning from 75% and the danger color from 100%:

```php title="app/Admin/ProductResource.php" preview="An amber bar for a cost of 80 out of 100, a full red bar for 110 out of 100 and No cost yet for a missing cost."
ProgressColumn::make($product->cost)
    ->max($product->price)
    ->placeholder('No cost yet')
    ->lowerIsBetter(),
```

If only some users may [see product costs](columns.md#restricting-access-to-a-column), apply the same policy to this column.

## Explaining a value

You may add a line below the bar using `descriptionUsing`. Here, only products with fewer than 30 units get a reminder:

```php title="app/Admin/ProductResource.php" preview="A Stock column with Running low under the bar of 25 of 100, and no text under the bar of 64 of 100."
use App\Models\Product;
use Halogen\Table\ProgressColumn;

ProgressColumn::make($product->stock)
    ->maxValue(100)
    ->descriptionUsing(fn (Product $product): ?string => $product->stock < 30 ? 'Running low' : null),
```

To show text on hover or focus, use `tooltipUsing`:

```php title="app/Admin/ProductResource.php"
ProgressColumn::make($product->stock)
    ->maxValue(100)
    ->tooltipUsing(fn (Product $product): string => "{$product->stock} units in stock"),
```

Both functions run on the server for each record. If a row doesn't need an explanation, return .

## Measuring related records

You may measure how many related records there are using `ProgressColumn::count`. Here, the shop rewards customers on their tenth order:

```php title="app/Admin/CustomerResource.php" preview="Ethan Carter with a bar for 7 of 10 orders and Poppy Turner with a bar for 1 of 10."
use Halogen\Table\ProgressColumn;

ProgressColumn::count($customer->orders)->label('Loyalty')->maxValue(10),
```

If the reward depends on how much a customer spends, use `ProgressColumn::sum`. Pass the relationship and the field to add up:

```php title="app/Admin/CustomerResource.php" preview="Ethan Carter with a full bar for 1,149 of 1,000 and Poppy Turner with a short bar for 129 of 1,000."
ProgressColumn::sum($customer->orders->total)->label('Spent')->maxValue(1_000),
```

:::warning
A count or a sum includes every related record that isn't in the trash, even those the user may not view. In a list of records that several tenants share, it includes those of the current tenant alone. If the number is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

Your team may [sort by a count or a sum](relationship-columns.md#sorting-by-a-total) once you make the column sortable.

## Available methods

A progress column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Value | `ProgressColumn::make` | Show a number as a bar. |
| Maximum | `maxValue`, `max`, `maxUsing` | Use a fixed target, a field or a function. |
| Colors | `color`, `thresholds` | Choose the starting color and when it changes. |
| Warning | `lowerIsBetter` | Warn at 75% and show danger at 100%. |
| Missing value | `placeholder` | Show text when the number is missing. |
| Context | `descriptionUsing`, `tooltipUsing` | Explain the bar below it or on hover and focus. |
| Related records | `ProgressColumn::count`, `ProgressColumn::sum` | Measure a count or sum against a target. |
