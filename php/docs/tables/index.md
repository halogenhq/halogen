# Tables

Build a table your team can search, sort and filter on a resource's list page.

## Introduction

A table shows the records on a resource's list page, one in each row. You choose which values your team can compare and which actions they can take.

Which headphones are available, and what do they cost? To answer both questions, the shop lists each product's name, category, price and status:

```php title="app/Admin/ProductResource.php" preview="Products under a search box and Filters and Display buttons, each with its SKU under the name, Headphones, a dollar price and a green Active badge."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\SelectFilter;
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
            TextColumn::make($product->name)->description($product->sku)->sortable()->searchable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
            TextColumn::enum($product->status)
                ->badge(),
        ])->filters([
            SelectFilter::enum($product->status),
        ]);
    }
}
```

The SKU appears under the name, so your team can tell similar products apart. They can choose **Active** in the status filter and click **Price** to see the cheapest products first.

## Choosing the columns

The resource's `table` method receives the columns of your model. Pass the ones you want to show to `Table::make`, in the order they should appear.

Each column takes a property such as `$product->price`. If you misspell one in local development, the resource's pages show an error with the name you probably meant.

Choose a column by what your team needs to see:

- A [text column](text-column.md) shows text, a price in dollars or a status as a badge.
- A [relationship column](relationship-columns.md) shows the category's name or counts a customer's orders. It can also open a [card with more of the related record](relationship-columns.md#peeking-at-the-related-record), called a peek.
- There are also columns for [photos](image-column.md), [icons](icon-column.md), [color swatches](color-column.md), [progress bars](progress-column.md) and [lines of change over time](sparkline-column.md).
- An [editable column](editable-columns.md) lets your team change a value in place, for example while they count stock in the warehouse.

### Adding columns to an existing table

You may keep the columns that several pages share in an array. To add others after them, spread the array into `Table::make`. For example, the warehouse team needs the catalog with one more column for stock:

```php title="app/Admin/ProductResource.php" preview="A catalog with Name and Price followed by Stock, showing 25 headphones and 64 earbuds."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$catalog = [
    TextColumn::make($product->name),
    TextColumn::make($product->price)->money('USD'),
];

$stock = Table::make([...$catalog, TextColumn::make($product->stock)->numeric(0)]);
```

## Finding records

Your team can only search, filter and sort in the ways you allow. You may add a [search box](searching.md) for a name, or a [filter](filters.md) for a condition your team uses often. The `filters` method in the first example adds a choice of product statuses.

A user only sees the records that the [resource's scope](../resources/index.md) gives them. To keep a value from some users, use a [policy](columns.md#restricting-access-to-a-column). Hiding a column in the browser only saves space.

## Where to go next

- If your team checks the same queue every day, give it a [tab](tabs-and-saved-views.md). Each person can also save a view.
- [Group orders by customer](grouping.md) and total their values.
- Show orders on a [board](board.md) by their status, or sales on a [calendar](calendar.md).
- [Arrange products as cards](layout.md) or let your team [reorder records](reordering.md) by hand.
- [Show categories under their parents](tree.md), and move them from one to another.
- [Build a table from an API](custom-data.md). If the whole collection is small, the browser can search and sort it by itself.

## Available methods

These methods define the table in the examples above. See [columns](columns.md) for the options on each column.

| Option | Method | Does |
|---|---|---|
| Table | `Table::make` | Start a table for a model. |
| Columns | `Table::make` | Add columns in the order they should appear. |
| Filters | `filters` | Offer ways to narrow the list. |
