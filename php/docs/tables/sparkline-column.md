# Sparkline Column

Draw how a record's numbers change over time as a small line in its row.

## Introduction

A count tells you how many orders a customer has placed, but not whether they still buy from you. A sparkline column draws their orders over time as a small line. Pass the date of the related records to `SparklineColumn::trend`:

```php title="app/Admin/CustomerResource.php" preview="Customers beside a line of their orders per month: several peaks for Ethan Carter, and one at the end for Poppy Turner."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Interval;
use Halogen\Table\SparklineColumn;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required(),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
            SparklineColumn::trend($customer->orders->placed_at)
                ->per(Interval::Month)
                ->last(12)
                ->label('Orders per month'),
        ]);
    }
}
```

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

One query reads the orders of every customer on the page, so a long page doesn't mean a query for each row.

Your team can't sort or search by this column, and an [export](../resources/exporting.md) leaves it out.

The relationship must lead to several records. It may be a `HasMany`, a `MorphMany` or a `BelongsToMany`.

If the panel has a resource for the related records, the line only counts those the user may see. Someone who can't list them sees the cell's placeholder. Without such a resource, the line includes every related record that isn't in the trash.

## Choosing the period

By default, the line has a point for each of the last 30 days. You may choose a longer step using `per` and the number of points using `last`. This line shows the last eight weeks:

```php title="app/Admin/CustomerResource.php" preview="An Orders per week column with three peaks for Ethan Carter and one at the end for Poppy Turner."
use Halogen\Schema\Interval;
use Halogen\Table\SparklineColumn;

SparklineColumn::trend($customer->orders->placed_at)
    ->per(Interval::Week)
    ->last(8)
    ->label('Orders per week'),
```

The last point is the current week, so it may still grow. A week without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customers spent instead, pass the order's total to `sum`:

```php title="app/Admin/CustomerResource.php" preview="A Spent per month column whose highest peak for Ethan Carter is the last month."
use Halogen\Schema\Interval;
use Halogen\Table\SparklineColumn;

SparklineColumn::trend($customer->orders->placed_at)
    ->sum($customer->orders->total)
    ->per(Interval::Month)
    ->last(12)
    ->label('Spent per month'),
```

You may use `avg`, `min` and `max` in the same way for the average, the smallest or the largest value.

A table may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the `color` method:

```php title="app/Admin/CustomerResource.php" preview="An Orders per month column with green lines."
use Halogen\Schema\Color;
use Halogen\Schema\Interval;
use Halogen\Table\SparklineColumn;

SparklineColumn::trend($customer->orders->placed_at)
    ->color(Color::Success)
    ->per(Interval::Month)
    ->last(12)
    ->label('Orders per month'),
```

## Loading the numbers from elsewhere

The numbers may live in another service, such as the visits that your analytics count. You may ask once for the whole page using `SparklineColumn::loaded`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\SparklineColumn;

SparklineColumn::loaded('views', DailyViews::of(...))->placeholder('No visits yet'),
```

```php title="app/Admin/DailyViews.php" preview="A Views column with a rising line for Aria Wireless Headphones and No visits yet for Pulse Sport Earbuds."
use App\Models\Product;
use Illuminate\Database\Eloquent\Collection;
use Illuminate\Support\Facades\Http;

final class DailyViews
{
    /**
     * @param  Collection<int, Product>  $products
     * @return array<int, list<int>>
     */
    public static function of(Collection $products): array
    {
        /** @var array<int, list<int>> */
        return Http::post('https://api.analytics.example/daily-views', ['products' => $products->modelKeys()])->throw()->json();
    }
}
```

This works like a [text column that loads its values](relationship-columns.md#textcolumnloaded). Your function receives every record on the page. It returns an array that holds the numbers of each record by its key, with the oldest first.

The rows appear before the numbers arrive. If a record is missing from the array, its cell shows the text you pass to `placeholder`.

Your function decides on the numbers, so methods such as `per` and `sum` don't apply here.

## Available methods

A sparkline column also has the [methods that columns share](columns.md), except for sorting and searching.

| Option | Method | Does |
|---|---|---|
| Related records | `SparklineColumn::trend` | Draw related records over time. |
| Period | `per`, `last` | Choose the step between two points and how many to draw. |
| Value | `sum`, `avg`, `min`, `max` | Count the records or work out a value from them. |
| Your own numbers | `SparklineColumn::loaded` | Load the numbers of a page in one call. |
| Color | `color` | Choose the color of the line. |
| Missing value | `placeholder` | Show text for a record without numbers. |
