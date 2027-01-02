# Sorting & Pagination

Choose the order of your records and how many appear on each page.

## Introduction

To let your team sort a table by a column, use `sortable`. Clicking the heading sorts the records, and clicking it again reverses the order:

```php title="app/Admin/OrderResource.php" preview="Orders 10263, 10264 and 10265 with an arrow beside Total, running from $378.00 down to $64.50."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
            TextColumn::relationship($order->customer->name)->label('Customer')->sortable(),
            TextColumn::make($order->total)->money('USD')->sortable(),
        ]);
    }
}
```

If several records share a value, your team may hold `Shift` and click another heading to break the tie. They may sort by up to five columns at once.

Below the table, your team can move between pages and choose how many records each one shows.

## Setting the default order

You may choose the order your team sees first using `defaultSort`. In this example, the latest orders come first:

```php title="app/Admin/OrderResource.php" preview="Orders with an arrow beside Placed at, from November 21 for order 10265 down to November 14 for order 10263."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use SortDirection;

$latestFirst = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime()->sortable(),
])->defaultSort($order->placed_at, SortDirection::Descending);
```

You may use any of the model's columns, even one that the table doesn't show.

To sort by more than one column, pass a list to `defaultSortBy`. Here, customers are sorted by country, then by name:

```php title="app/Admin/CustomerResource.php" preview="Customers sorted by country, with Poppy Turner in the United Kingdom above Ethan Carter in the United States."
use Halogen\Table\Sort;

$byCountry = Table::make([
    TextColumn::make($customer->country),
    TextColumn::make($customer->name),
])->defaultSortBy([Sort::ascending($customer->country), Sort::ascending($customer->name)]);
```

Use `Sort::ascending` for A to Z or oldest first, and `Sort::descending` for the reverse.

### Indexing the default order

Most visits to the table use its default order, so give it an index in your database. List the columns in the order that they sort, then add the primary key. Halogen always sorts by the key last, so records with equal values stay in the same place on every page.

A column that may be empty needs an index of its own shape, which depends on your database. [This table](../reference/databases.md#adding-an-index-for-a-column-that-may-be-empty) shows each one.

## Sorting by something that isn't a column

You may also write the order yourself. Pass a name to `Sort::using` with a function that sorts the query. In this example, orders that haven't shipped come first:

```php title="app/Admin/OrderResource.php" preview="Orders 10265 and 10264 with no shipping date above order 10263, which shipped on November 15."
use Halogen\Table\Sort;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\DB;
use SortDirection;

$waitingFirst = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->shipped_at)->dateTime(),
])->defaultSortBy([
    Sort::using('waiting_first', fn (Builder $query, SortDirection $direction) => $query
        ->orderBy(DB::raw('shipped_at is null'), $direction)
        ->orderBy('placed_at', $direction), SortDirection::Descending),
]);
```

The function receives the direction, so it can reverse the order when asked. A link to the table may use the name too, as in `?sort=waiting_first` or `?sort=-waiting_first`.

## Placing empty values

By default, records without a value come last in both directions. To put them first, use `sortNulls` on the column:

```php title="app/Admin/OrderResource.php" preview="Shipped at sorted upwards, with two empty dates above November 15, 2026."
use Halogen\Table\Nulls;
use Halogen\Table\TextColumn;

TextColumn::make($order->shipped_at)->dateTime()->sortable()->sortNulls(Nulls::First),
```

## Sorting codes

By default, text sorts alphabetically, and most databases keep capital and small letters together. If a column holds codes, you may tell the two apart using `sortCollation`:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\Collation;
use Halogen\Table\TextColumn;

TextColumn::make($product->sku)->sortable()->sortCollation(Collation::Binary),
```

## Choosing the page sizes

By default, a table shows 10 records per page, and your team may switch to 25, 50 or 100. To offer other sizes, use `paginated`:

```php title="app/Admin/OrderResource.php" preview="The last three of 103 orders above a page size select set to 50."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$pageSizes = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->paginated([25, 50, 100])->defaultPaginationPageOption(50);
```

The table starts with the first size. You may start with another using `defaultPaginationPageOption`, as above. A size that isn't in your list joins it. If a link asks for a size that you don't offer, the table uses the default.

Each size must be at least 1 and no more than the [selection limit](#limiting-bulk-selection).

If every size would show the whole list, there's no page size select. A narrow table hides it too, to make room for the buttons.

### Offering all records

If your team sometimes needs the whole list, you may add **All** to the page sizes using `allPaginationPageOption`:

```php title="app/Admin/OrderResource.php" preview="The last three of 1,003 orders above a page size select set to All."
$withAll = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->paginated([25, 50])->allPaginationPageOption();
```

**All** shows as many records as the selection limit allows, which is 1,000 by default.

### Showing everything on one page

For a short list, such as your categories, you may remove the page sizes using `withoutPagination`:

```php title="app/Admin/CategoryResource.php" preview="A list holding the Headphones category, with no page size select below it."
$onOnePage = Table::make([
    TextColumn::make($category->name),
])->withoutPagination();
```

If the list ever grows past the selection limit, the previous and next buttons come back.

## Adding first and last buttons

You may let your team jump to either end of the list using `extremePaginationLinks`:

```php title="app/Admin/OrderResource.php" preview="Page 1 of 14 between the Previous and Next buttons, with arrow buttons for the first and last page on either side."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$withEnds = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->extremePaginationLinks();
```

If the table doesn't count its records, only the first button appears.

## Paginating large tables

To show the total and the last page, the database counts every matching record. This can be slow on a large table, so you may limit or skip the count.

### Limiting the count

You may stop the count at a number you choose using `countLimit`. A longer list shows that number with a plus sign, and a shorter one shows its exact total:

```php title="app/Admin/CustomerResource.php" preview="Two customers above the text 1 to 2 of 10000+ and the Previous and Next buttons."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$countedInPart = Table::make([
    TextColumn::make($customer->name),
])->countLimit(10_000);
```

The badges on your [tabs](tabs-and-saved-views.md) stop at the same limit. The options below show no total, and the limit still counts for the badges.

### Skipping the count

If your team doesn't need the total, use `simplePaginate`. The table keeps its previous and next buttons but has no total or last page:

```php title="app/Admin/OrderResource.php"
$uncounted = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->simplePaginate();
```

To reach a page, the database still reads every record before it. If people go hundreds of pages deep, use `cursorPaginate`, which continues from the last record shown:

```php title="app/Admin/OrderResource.php"
use SortDirection;

$byCursor = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime(),
])->cursorPaginate()->defaultSort($order->placed_at, SortDirection::Descending);
```

### Loading more records while scrolling

You may replace the page buttons with a list that grows using `infiniteScroll`. When the user reaches the end, the table loads the next records:

```php title="app/Admin/OrderResource.php"
$scrolled = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->placed_at)->dateTime(),
])->infiniteScroll()->defaultSort($order->placed_at, SortDirection::Descending);
```

A table inside another page, such as one that [manages a relationship](../resources/managing-relationships.md), shows previous and next buttons instead.

### Keeping a cursor stable

Cursor pagination and infinite scroll both continue from the values of the last record. For this to work:

- Only sort and group by columns that can't be `null`. This includes the foreign key when you sort by a related record's column.
- Only sort by the table's own columns, or by those of a record that each row belongs to.
- Don't use an order you wrote yourself, since it has no column to continue from.
- Don't use [custom group titles](grouping.md#naming-each-group), which sort by their position in your list.
- Don't sort by a [total of related records](relationship-columns.md#sorting-by-a-total), such as a count or a sum.
- Don't sort by a related record's column if a global scope or a tenant may hide that record.
- Don't group by a related record.

Text sorts in the column's own order here, so your database decides whether capital and small letters stay together.

Neither works with full-text search or with `withoutPagination`. If your table combines options that can't work together, Halogen tells you when the panel starts.

## Limiting bulk selection

By default, a bulk action runs on up to 1,000 records. You may change this limit using `maxSelectableRecords`:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$fewSelectable = Table::make([
    TextColumn::make($order->number),
])->maxSelectableRecords(200);
```

No page size can be larger than the limit. If you go below 100, set your own page sizes too.

When your team selects a whole page, the table offers to select every record that matches the search and filters. The offer needs a total, and one within the limit. With a [queued action](../actions/queued-actions.md#queuing-a-selection), it goes up to 100,000 records. To remove it, use `selectCurrentPageOnly`:

```php title="app/Admin/OrderResource.php"
$onePageSelectable = Table::make([
    TextColumn::make($order->number),
])->selectCurrentPageOnly();
```

Your team may still select records on several pages by hand. You may read more about selection under [bulk actions](../actions/bulk-actions.md).

## Loading a slow table

If the query takes a while, you may show the page before its records using `lazyLoaded`. The table's outline appears first, and the records follow:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$lazy = Table::make([
    TextColumn::make($order->number),
])->lazyLoaded();
```

A list with infinite scroll still loads its first records with the page. You can't use this on a table that manages a relationship.

## Available methods

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Default order | `defaultSort`, `defaultSortBy` | Sort by one column, or by several in turn. |
| Direction | `Sort::ascending`, `Sort::descending` | Choose a direction for each column. |
| Your own order | `Sort::using` | Name an order and sort the query yourself. |
| Page sizes | `paginated`, `defaultPaginationPageOption` | Offer page sizes and choose the first one. |
| All records | `allPaginationPageOption`, `withoutPagination` | Add **All** to the sizes, or show one page without sizes. |
| Ends | `extremePaginationLinks` | Add buttons for the first and last page. |
| Count | `countLimit`, `simplePaginate` | Stop counting at a limit, or don't count. |
| Deep pages | `cursorPaginate` | Continue from the last record shown. |
| Scrolling | `infiniteScroll` | Load more records at the end of the list. |
| Selection | `maxSelectableRecords`, `selectCurrentPageOnly` | Limit bulk selection, or remove the offer to select every match. |
| Loading | `lazyLoaded` | Show the page before its records. |

These methods go on a column:

| Option | Method | Does |
|---|---|---|
| Sorting | `sortable` | Let your team sort by the column. |
| Empty values | `sortNulls` | Place empty values first or last. |
| Letters | `sortCollation` | Choose how the database compares text. |
