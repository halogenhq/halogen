# Summaries

Show totals, averages, counts and ranges below the columns of a table.

## Introduction

A summary shows a result below a column, such as a total. You may add one using the column's `summarize` method:

```php title="app/Admin/ProductResource.php" preview="Two products with 1240 and 6 in stock, above a Sum of 1,246 for This page and 1,366 for All products."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Sum;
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
            TextColumn::make($product->stock)->summarize(Sum::make()),
        ]);
    }
}
```

The first row covers the page your team is looking at. The second covers every record that matches the search, the filters and the current tab. If all the records fit on one page, only the second row appears.

When the table is [grouped](grouping.md), each group gets its own summary too. If a policy hides a column from a user, its summary is hidden as well.

## Showing a sum or an average

To add up the values, use `Sum`. To find their average, use `Average`. You may pass both together:

```php title="app/Admin/ProductResource.php" preview="Two products above a Sum of 1,246 and an Average of 623 for This page, then 1,366 and 455.33 for All products."
use Halogen\Table\Average;
use Halogen\Table\Sum;
use Halogen\Table\TextColumn;

TextColumn::make($product->name),
TextColumn::make($product->stock)->summarize(Sum::make(), Average::make()),
```

The average leaves out records without a value.

Both need a number. If the column holds text, the panel won't start.

Amounts in several currencies don't add up either. If a column shows [each record's own currency](text-column.md#text-formatting), the panel won't start with a sum, an average or a range on it. Summarize a column that holds the amounts in one currency instead, or [write your own summary](#writing-your-own-summary).

On a decimal column, such as a price, both are exact. The average has as many decimals as the prices, so 10.10 and 10.15 average 10.13.

## Showing a range or a count

To show the lowest and the highest value, use `Range`. To show how many records have a value, use `Count`. Here, the count tells your team how many orders have shipped:

```php title="app/Admin/OrderResource.php" preview="Two orders above their range, Nov 14, 2026 to Nov 20, 2026, and a Count of 1 shipped order."
use Halogen\Table\Count;
use Halogen\Table\Range;
use Halogen\Table\TextColumn;

TextColumn::make($order->number),
TextColumn::make($order->placed_at)->date()->summarize(Range::make()),
TextColumn::make($order->shipped_at)->date()->summarize(Count::make()),
```

A range works on numbers, dates and text.

## Counting each icon

On an [icon column](icon-column.md), a count may show how many records have each icon. Add the `icons` method:

```php title="app/Admin/OrderResource.php" preview="A Gift wrap column with a count beside each icon: one gift wrapped and one plain on this page, one and two in all."
use Halogen\Schema\Icon;
use Halogen\Table\Count;
use Halogen\Table\IconColumn;
use Halogen\Table\TextColumn;

TextColumn::make($order->number),
IconColumn::boolean($order->gift_wrap)
    ->trueIcon(Icon::Gift)
    ->labels([1 => 'Gift wrapped', 0 => 'Plain'])
    ->summarize(Count::make()->icons()),
```

The column must list its icons by value, as this one does. If a function picks the icon for each record, the database can't count them.

An icon column takes one count and no other summary.

## Writing your own summary

You may show another result from the database, such as the number of different countries you ship to. Give `CustomSummary::make` a name and the calculation:

```php title="app/Admin/OrderResource.php" preview="Orders to the United States and the United Kingdom above Countries, with 2 for This page and 3 for All orders."
use Halogen\Table\CustomSummary;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\DB;

TextColumn::make($order->number),
TextColumn::make($order->shipping_country)->summarize(
    CustomSummary::make('countries', DB::raw('count(distinct shipping_country)'))->label('Countries'),
),
```

The result takes the format of its column. If the column shows money or a date and your result is something else, add the `plain` method.

Your calculation runs in the same query as the other summaries.

The name starts with a lowercase letter and may also hold digits and underscores. If you don't set a label, Halogen makes one from the name.

This needs a table that reads from a model. A table with [custom data](custom-data.md) can't use it.

## Changing the label and number format

You may rename a summary using `label`. Numbers follow the panel's language, unless you pass a language tag such as `de-DE` to `locale`:

```php title="app/Admin/ProductResource.php" preview="A Stock column with its sum labelled Units, written as 1.246 and 1.366."
use Halogen\Table\Sum;
use Halogen\Table\TextColumn;

TextColumn::make($product->name),
TextColumn::make($product->stock)->summarize(Sum::make()->label('Units')->locale('de-DE')),
```

## Available methods

| Option | Method | Does |
|---|---|---|
| Summaries | `summarize` | Add one or more summaries to a column. |
| Total | `Sum` | Add up the values. |
| Average | `Average` | Find the mean of the values. |
| Range | `Range` | Show the lowest and highest value. |
| Count | `Count` | Count the records with a value. |
| Icons | `icons` | Split a count by the column's icons. |
| Your own | `CustomSummary::make` | Show the result of your own calculation. |
| Plain result | `plain` | Leave out the column's format. |
| Label | `label` | Change the text above the result. |
| Format | `locale` | Choose the language for numbers and dates. |
