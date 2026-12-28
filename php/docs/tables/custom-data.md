# Custom Data

Show rows from another service in a table, or let the browser search and sort a short list.

## Introduction

A table usually reads its rows from one of your models. If they come from another service, such as the shipping rates of a carrier, you may show them on a [page](../panels/custom-pages.md) without storing them first.

You write three things: a type for one row, a source that reads the rows and a page with the table.

If you also want to view, edit or delete such records, use a [resource with its own data source](../resources/custom-data-sources.md) instead.

## Describing a row

Start with a model that holds one row. Each attribute may become a column:

```php title="app/Models/ShippingRate.php"
use Illuminate\Database\Eloquent\Model;

/**
 * @property string $service
 * @property string $price
 * @property int $days
 */
final class ShippingRate extends Model
{
    protected $primaryKey = 'service';

    protected $keyType = 'string';

    public $incrementing = false;

    protected $guarded = [];

    /** @return array<string, string> */
    protected function casts(): array
    {
        return ['price' => 'decimal:2', 'days' => 'integer'];
    }
}
```

The model needs no table in your database. Its key must be different in each row, because Halogen uses it to tell the rows apart.

## Reading the rows

The source returns one page of rows. Halogen passes it the state of the table:

```php title="app/Admin/CarrierRates.php"
use App\Models\ShippingRate;
use Halogen\Eloquent\Columns;
use Halogen\Table\SourcePage;
use Halogen\Table\SourceQuery;
use Halogen\Table\Table;
use Halogen\Table\TableSource;
use Halogen\Table\TextColumn;
use Illuminate\Support\Facades\Http;
use SortDirection;

/** @extends TableSource<ShippingRate> */
final class CarrierRates extends TableSource
{
    protected string $model = ShippingRate::class;

    public function table(Columns $rate): Table
    {
        return Table::make([
            TextColumn::make($rate->service),
            TextColumn::make($rate->price)->money('USD')->sortable(),
            TextColumn::make($rate->days)->numeric(0)->suffix(' days'),
        ])->defaultSort($rate->price)->paginated([2, 10, 25]);
    }

    public function sortable(Columns $rate): array
    {
        return [$rate->price, $rate->service];
    }

    public function records(SourceQuery $query): SourcePage
    {
        $rates = Http::get('https://api.carrier.example/rates')->throw()->collect()->mapInto(ShippingRate::class);
        foreach (array_reverse($query->sort) as $field => $direction) {
            $rates = $rates->sortBy($field, descending: $direction === SortDirection::Descending);
        }

        return new SourcePage($rates->slice($query->offset(), $query->perPage), total: $rates->count());
    }
}
```

This carrier returns all of its rates at once, so the source sorts them, counts them and keeps the page that the user asked for. If your service can sort and page for you, pass the values on to it.

The order of these steps matters:

1. Remove the rows that the user may not see.
2. Search and filter the rest.
3. Count the rows that are left.
4. Sort them by every field in the query.
5. Skip `offset` rows and return one page.

### Reading the query

The query has these values:

| Value | In code | Holds |
|---|---|---|
| Search | `search` | The text in the search box. |
| Sort | `sort` | The fields to sort by, in order. |
| Filters | `filters` | The chosen filters by name. |
| Page | `page`, `perPage` | The page number and its size. |
| Offset | `offset` | How many rows to skip. |

The query also has `searched`, the names of the columns that this user may search. Look for the text in those alone.

If the table has pages, Halogen adds the key to the end of the sort unless it's there already. Two rows with the same price then keep their order, so no row appears on two pages.

### Saying what the source can do

A service may not be able to sort by every field. List the fields it can sort by in the `sortable` method, including the key. The table may only make those columns sortable.

By default, a source doesn't search or filter. Return `true` from `isSearchable` once yours looks at the search text. Return the names of the filters it applies from `filterable`.

When the panel starts, Halogen compares the table with what the source can do. If the table offers something else, the panel doesn't start.

### Leaving out the total

If your service doesn't say how many rows it has, leave out the total. The table then shows **Previous** and **Next** without page numbers.

Return up to `$query->limit()` rows, which is one more than the page holds. If the extra row is there, Halogen offers **Next** without showing the row.

## Adding the table to a page

The source builds the table with the same columns as any other. Name the source in the `table` method of your page:

```php title="app/Admin/ShippingRatesPage.php"
use Halogen\Action\NoInput;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;

/** @extends Page<NoInput> */
final class ShippingRatesPage extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function form(Columns $input): Form
    {
        return Form::make([]);
    }

    public function table(): string
    {
        return CarrierRates::class;
    }
}
```

Anyone who may open the page sees the table. Its rows have no pages or actions of their own. A source table can't use tabs, groups, reordering, cursor pagination, expanded rows or a summary you wrote yourself.

A [built-in summary](summaries.md) covers only the rows on the page. If one page holds every row, that is the whole list.

## Searching and sorting in the browser

For a short list, such as a store's categories, you may send every record to the browser at once. Searching and sorting then don't need the server. Use `clientSide` on the table of a resource:

```php title="app/Admin/CategoryResource.php" preview="Three categories and their product counts under a search box."
use App\Models\Category;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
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
        return Form::make([TextInput::make($category->name)->required()]);
    }

    public function table(Columns $category): Table
    {
        return Table::make([
            TextColumn::make($category->name)->sortable()->searchable(),
            TextColumn::count($category->products)->label('Products')->sortable(),
        ])->clientSide();
    }
}
```

The table shows its records on one page. [Filters](filters.md) and [tabs](tabs-and-saved-views.md) still ask the server for their records.

Use this for a list of up to 1,000 records. If you raise the table's [selection limit](../actions/bulk-actions.md#limiting-the-selection) above that, the panel doesn't start.

The browser only knows the text it has, so you can't combine this with:

- groups and summaries you wrote yourself
- a search through your own query, in a related record's column or in a field that the table doesn't show
- a [search mode](searching.md) other than the default
- a sort by another column or through your own query

## Available methods

| Option | Method | Does |
|---|---|---|
| Row | `Model` | Describe one row and its key. |
| Source | `TableSource`, `records` | Read a page of rows. |
| Abilities | `sortable`, `isSearchable`, `filterable` | Say what the source can sort, search and filter. |
| Result | `SourcePage` | Return the rows and their total. |
| Page | `offset`, `limit` | Work out which rows to return. |
| Table | `Page::table` | Show the source on a page. |
| Browser | `clientSide` | Search and sort in the browser. |
