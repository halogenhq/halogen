# Sparkline Entry

Draw how a record's numbers change over time as a small line on its page.

## Introduction

A sparkline entry draws a small line of how something changes over time. For example, a customer's page may show whether they order more or less often than before. Pass the date of the related records to `SparklineEntry::trend`:

```php title="app/Admin/CustomerResource.php" preview="Orders per month above a line with several peaks."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\SparklineEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Schema\Interval;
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

    public function infolist(Columns $customer): Infolist
    {
        return Infolist::make([
            SparklineEntry::trend($customer->orders->placed_at)
                ->per(Interval::Month)
                ->last(12)
                ->label('Orders per month'),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name),
        ]);
    }
}
```

The line has no axes or numbers. If your team needs to read the values, use a [chart](../widgets/charts.md). A screen reader announces the lowest, the highest and the last value.

Halogen makes the default label from the names of the relationship and the date, so you'll usually want to write your own using `label`.

The relationship may be a `HasMany`, a `MorphMany` or a `BelongsToMany`. Halogen checks it when the panel starts.

If the panel has a resource for the related records, the line only counts those the user may see. Someone who can't list them sees the entry's [placeholder](entries.md#explaining-a-value).

This entry only works in an infolist, because a form doesn't load related records. To draw a line in each row of a list, use a [sparkline column](../tables/sparkline-column.md).

## Choosing the period

By default, the line has a point for each of the last 30 days:

```php title="app/Admin/CustomerResource.php" preview="Orders in the last 30 days above a flat line with one peak in the middle."
use Halogen\Entries\SparklineEntry;

SparklineEntry::trend($customer->orders->placed_at)->label('Orders in the last 30 days'),
```

If your customers order less often, a day is too short to show a pattern. You may choose a longer step using `per` and the number of points using `last`. The first example on this page draws 12 months, so it covers a year. A point may also stand for a minute, an hour, a week or a year.

The last point is the current day or month, so it may still grow. A period without orders is 0. Weeks start on Monday, and every day, week, month or year starts at midnight in the [user's time zone](../panels/languages.md#time-zones).

## Adding up a value

By default, the line counts the related records. To draw what the customer spent instead, pass the order's total to `sum`:

```php title="app/Admin/CustomerResource.php" preview="Spent per month above a line that ends at its highest peak."
use Halogen\Entries\SparklineEntry;
use Halogen\Schema\Interval;

SparklineEntry::trend($customer->orders->placed_at)
    ->sum($customer->orders->total)
    ->per(Interval::Month)
    ->last(12)
    ->label('Spent per month'),
```

You may use `avg`, `min` and `max` in the same way for the average, the smallest or the largest value. The column must hold numbers.

An infolist may only hold one trend for the same relationship and date. For example, you can't show the orders per month and the amount per month side by side.

## Changing the color

The line has the primary color. You may choose another using the `color` method:

```php title="app/Admin/CustomerResource.php" preview="Orders per month above a green line."
use Halogen\Entries\SparklineEntry;
use Halogen\Schema\Color;
use Halogen\Schema\Interval;

SparklineEntry::trend($customer->orders->placed_at)
    ->per(Interval::Month)
    ->last(12)
    ->color(Color::Success)
    ->label('Orders per month'),
```

## Loading the numbers from another service

If the numbers live somewhere else, use `SparklineEntry::loaded`. Give the entry a name and a function that loads the numbers. Here, an analytics service counts the visits to each product:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\SparklineEntry;

SparklineEntry::loaded('views', DailyViews::of(...))
    ->label('Visits a day')
    ->placeholder('No visits yet'),
```

```php title="app/Admin/DailyViews.php" preview="Visits a day above a line that rises and falls every week."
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

The function receives a collection of products and returns the numbers of each by its key, with the oldest first. You may share it with a [sparkline column](../tables/sparkline-column.md#loading-the-numbers-from-elsewhere), which asks for a whole page at once. On the View page, the collection holds one product.

If the answer leaves the key out, the entry shows its `placeholder`.

Your function decides on the numbers, so `per`, `last` and `sum` don't apply here. The panel fails to start if you call one of them.

## Available methods

A sparkline entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Related records | `SparklineEntry::trend` | Draw related records over time. |
| Period | `per`, `last` | Choose the step between two points and how many to draw. |
| Value | `sum`, `avg`, `min`, `max` | Count the records or work out a value from them. |
| Your own numbers | `SparklineEntry::loaded` | Load the numbers by key. |
| Color | `color` | Choose the color of the line. |
