# Filters

Narrow a table by a choice, a date, a yes or no question or a condition you write.

## Introduction

Filters let your team narrow a [table](index.md) without typing a search. Pass them to the `filters` method, in the order you want them to appear:

```php title="app/Admin/OrderResource.php" preview="The open Filters panel over a list of orders, with a Status select on All, empty From and To dates under Placed, and an Apply button."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\DateFilter;
use Halogen\Table\SelectFilter;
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
        return Table::make([TextColumn::make($order->number)])->filters([
            SelectFilter::enum($order->status),
            DateFilter::make($order->placed_at)->label('Placed'),
        ]);
    }
}
```

By default, Halogen names each filter after its column. You may choose another name using `label`, as the date filter does.

Each active filter appears above the table as a chip. Your team may click a chip to change its filter, or remove it with the button at its end. **Add filter** after the last chip turns on another one. These changes apply at once.

The filters are part of the URL, so your team may share a filtered table as a link. If a link holds a filter that Halogen can't read, the table opens without it and names it in a notice.

If a policy hides a column from a user, its filters are hidden too.

This page covers four kinds of filters. There is also a [query builder](query-builder.md) for rules that your team combines, and a filter for [deleted records](../resources/deleting-records.md).

## Select filter

A select filter keeps the records with the chosen value. Pass the choices to the `options` method:

```php title="app/Admin/OrderResource.php" preview="An open Status filter offering All, Waiting for payment and Being packed."
use Halogen\Table\SelectFilter;

SelectFilter::make($order->status)->options([
    'pending' => 'Waiting for payment',
    'processing' => 'Being packed',
]),
```

If the column holds an [enum](../resources/enums.md), use `SelectFilter::enum` to offer its values with their labels:

```php title="app/Admin/OrderResource.php"
SelectFilter::enum($order->status),
```

A filter with more than seven choices gets a search box. To always show one, use `searchable`.

### Choosing several values

You may let your team pick more than one value using `multiple`. The table then keeps the records that match any of them:

```php title="app/Admin/ProductResource.php" preview="An open Status filter with checkboxes for Draft, Active and Archived."
SelectFilter::enum($product->status)->multiple(),
```

### Changing the placeholder

Until someone chooses a value, the filter shows **All**. You may show another text using `placeholder`:

```php title="app/Admin/ProductResource.php" preview="A Status filter showing Any status."
SelectFilter::enum($product->status)->placeholder('Any status'),
```

### Finding records with no value

Some customers have no region. To let your team find them, use `emptyOption`. The choice is called **None** unless you set `emptyOptionLabel`:

```php title="app/Admin/CustomerResource.php" preview="An open Region filter offering All, No region, California, New York and Texas."
SelectFilter::make($customer->region)
    ->options(['CA' => 'California', 'NY' => 'New York', 'TX' => 'Texas'])
    ->emptyOption()
    ->emptyOptionLabel('No region'),
```

This works on a column or a relationship, as long as the filter takes one value.

### Loading the choices

If the choices come from your database, use `optionsUsing`. The function receives the user and runs on each visit:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use App\Models\User;

SelectFilter::make($order->shipping_country)->optionsUsing(
    fn (User $user): array => Order::query()
        ->distinct()
        ->orderBy('shipping_country')
        ->get('shipping_country')
        ->mapWithKeys(fn (Order $order): array => [$order->shipping_country => $order->shipping_country])
        ->all(),
),
```

Use only one of `options`, `SelectFilter::enum` and `optionsUsing` on a filter.

:::warning
The choices don't limit what a user may read, because a URL can hold a value that isn't among them. Set that limit in your [resource's scope](../resources/index.md).
:::

## Filtering by a related record

You may filter by a belongs-to relationship, such as an order's customer. Pass the relationship and the field that names each record to `SelectFilter::relationship`:

```php title="app/Admin/OrderResource.php" preview="A Customer filter showing All."
use Halogen\Table\SelectFilter;

SelectFilter::relationship($order->customer->name),
```

The panel needs a resource for the related model. The filter offers the records that this resource shows the user, and none if they can't open its list.

The filter loads up to 50 records with the page. If there are more, your team may search the rest by typing. To search a shorter list too, use `searchable`. It loads no records at first unless you add the `preload` method:

```php title="app/Admin/OrderResource.php"
SelectFilter::relationship($order->customer->name)->searchable()->preload(),
```

### Choosing which records to offer

You may narrow the related records using `queryUsing`. In this example, the filter only offers categories that sit under another one:

```php title="app/Admin/ProductResource.php"
use Illuminate\Database\Eloquent\Builder;

SelectFilter::relationship($product->category->name)
    ->queryUsing(fn (Builder $query) => $query->whereNotNull('parent_id')),
```

If the URL names a record that you left out, the table shows no results.

### Changing the label of each record

If two customers share a name, you may add their email address using `optionLabelUsing`:

```php title="app/Admin/OrderResource.php"
use App\Models\Customer;

SelectFilter::relationship($order->customer->name)
    ->optionLabelUsing(fn (Customer $customer): string => "{$customer->name} ({$customer->email})"),
```

The filter still searches the field you named, which is the customer's name here.

## Filtering by a value elsewhere

Sometimes you want to filter by a detail of a related record, not by the record itself. For example, you may filter orders by the country their customer lives in. Give the filter a name using `SelectFilter::query`, then write the query in the `queryUsing` method:

```php title="app/Admin/QueryResource.php"
use Halogen\Table\SelectFilter;
use Illuminate\Database\Eloquent\Builder;

SelectFilter::query('customer_country')
    ->label('Customer’s country')
    ->multiple()
    ->searchResultsUsing(countriesMatching(...))
    ->optionLabelsUsing(countryLabels(...))
    ->queryUsing(fn (Builder $query, array $countries) => $query->whereHas(
        'customer',
        fn (Builder $customers) => $customers->whereIn('country', $countries),
    )),
```

If you know the choices, pass them to `options` as usual. Here, two functions supply them. The one in `searchResultsUsing` finds the choices as the user types. The one in `optionLabelsUsing` finds the label of a value that is already chosen:

```php title="app/countries.php"
use App\Models\Customer;

/** @return array<string, string> The first 50 countries that customers live in whose name holds `$search`. */
function countriesMatching(string $search): array
{
    $countries = Customer::query()->whereLike('country', "%{$search}%")->distinct()->orderBy('country')->limit(50)->get('country');

    return $countries->mapWithKeys(fn (Customer $customer): array => [$customer->country => $customer->country])->all();
}

/**
 * @param  list<string>  $countries
 * @return array<string, string> Those that a customer lives in.
 */
function countryLabels(array $countries): array
{
    $known = Customer::query()->whereIn('country', $countries)->distinct()->get('country');

    return $known->mapWithKeys(fn (Customer $customer): array => [$customer->country => $customer->country])->all();
}
```

A search needs both functions. If the second one has no label for a value, Halogen ignores the value.

## Ternary filter

A ternary filter asks a yes or no question. On a boolean column, **Yes** keeps the records that are true:

```php title="app/Admin/ProductResource.php" preview="An open Featured filter offering All, Yes and No."
use Halogen\Table\TernaryFilter;

TernaryFilter::make($product->featured),
```

On any other column that may be empty, **Yes** keeps the records that have a value. Start this filter with `TernaryFilter::nullable`. You may give each answer a better name using `placeholder`, `trueLabel` and `falseLabel`:

```php title="app/Admin/OrderResource.php" preview="An open Shipped filter offering Shipped or not, Shipped and Not shipped yet."
TernaryFilter::nullable($order->shipped_at)
    ->label('Shipped')
    ->placeholder('Shipped or not')
    ->trueLabel('Shipped')
    ->falseLabel('Not shipped yet'),
```

### Asking about other records

If no column holds the answer, give the filter a name using `TernaryFilter::query`. Then write the query for both answers in the `queryUsing` method. This one asks whether a customer has ordered anything:

```php title="app/Admin/QueryResource.php"
use Illuminate\Database\Eloquent\Builder;

TernaryFilter::query('has_orders')
    ->label('Has ordered')
    ->queryUsing(fn (Builder $query, bool $hasOrders) => $hasOrders ? $query->has('orders') : $query->doesntHave('orders')),
```

## Date filter

A date filter keeps the records between two days:

```php title="app/Admin/OrderResource.php" preview="A Placed filter with empty From and To dates."
use Halogen\Table\DateFilter;

DateFilter::make($order->placed_at)->label('Placed'),
```

Both days are included, and your team may leave either one empty.

The calendar also lists ranges that move with today, such as **Last 7 days**, **This week** and **Before today**. The URL and a saved view keep the range by its name, as in `filter[placed_at]=last_7_days`, so they show the last seven days whenever your team opens them. A week starts on the same day as in the calendar, which your panel's [number and date format](../panels/languages.md#write-numbers-in-the-readers-locale) decides. The [HTTP API](../ai-and-api/http-api.md) and AI take the same names.

If the column holds a time, you may let your team choose the hour and minute too, using `time`. An end time of 17:30 includes that whole minute:

```php title="app/Admin/OrderResource.php" preview="A Placed filter with a date and a time for both From and To."
DateFilter::make($order->placed_at)->label('Placed')->time(),
```

Days start and end in the user's time zone. To set it for the panel, use `timezone` or `timezoneUsing`, as described under [time zones](../panels/languages.md#time-zones).

## Query filter

A query filter is a checkbox for a condition you write. Give it a name and a function that narrows the query:

```php title="app/Admin/QueryResource.php" preview="An unchecked Low stock checkbox in the Filters panel."
use Halogen\Table\QueryFilter;
use Illuminate\Database\Eloquent\Builder;

QueryFilter::make('low_stock')
    ->label('Low stock')
    ->queryUsing(fn (Builder $query) => $query->where('stock', '<', 10)),
```

To show a switch in place of the checkbox, add `toggle`:

```php title="app/Admin/QueryResource.php" preview="A Low stock switch turned off in the Filters panel."
QueryFilter::make('low_stock')
    ->label('Low stock')
    ->toggle()
    ->queryUsing(fn (Builder $query) => $query->where('stock', '<', 10)),
```

### Asking for several values

If your condition needs more than a checkbox, you may give the filter a form. First, write a class for its values:

```php title="app/Admin/Filters/PriceRange.php"
use Halogen\Action\Input;

final readonly class PriceRange implements Input
{
    public function __construct(public ?string $min, public ?string $max) {}
}
```

Then, pass the class to `FormFilter::make` with a function that returns the inputs, and use its values in your query:

```php title="app/Admin/ProductResource.php" preview="A Price filter with From and To inputs, each with a dollar sign."
use App\Admin\Filters\PriceRange;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;
use Halogen\Table\FormFilter;

$price = FormFilter::make('price', PriceRange::class, fn (Columns $range): array => [
    TextInput::make($range->min)->label('From')->prefix('$')->numeric()->nullable(),
    TextInput::make($range->max)->label('To')->prefix('$')->numeric()->nullable(),
])->queryUsing(fn (Builder $query, PriceRange $range) => $query
    ->when($range->min !== null, fn (Builder $query) => $query->where('price', '>=', $range->min))
    ->when($range->max !== null, fn (Builder $query) => $query->where('price', '<=', $range->max)));
```

The form checks its values like any other [form](../forms/validation.md). If one of them isn't valid, the filter does nothing.

A filter only narrows the list, so its form can't upload a file or change a field with `afterStateUpdated`.

If only some users may filter by a field, use `visibleFor` on it. For everyone else, the filter ignores the field's value, even in a link. You may read more under [who may see a field](../forms/fields.md#deciding-who-may-see-or-change-a-field).

### Choosing a record in the form

Sometimes a filter needs a record and a few other values together. For example, your team may look for the large orders of one customer. Give the class a value for the record's key:

```php title="app/Admin/Filters/CustomerOrders.php"
use Halogen\Action\Input;

final readonly class CustomerOrders implements Input
{
    public function __construct(public ?int $customer_id, public ?string $min_total) {}
}
```

Then add a [relationship select](../forms/relationship-select.md) to the form:

```php title="app/Admin/OrderResource.php" preview="An Orders of a customer filter with a Customer select and a Total from input with a dollar sign."
use App\Admin\Filters\CustomerOrders;
use Halogen\Form\Select;

FormFilter::make('orders_of', CustomerOrders::class, fn (Columns $orders): array => [
    Select::relationship($order->customer->name)->label('Customer')->nullable(),
    TextInput::make($orders->min_total)->label('Total from')->prefix('$')->numeric()->nullable(),
])->label('Orders of a customer')->queryUsing(fn (Builder $query, CustomerOrders $orders) => $query
    ->when($orders->customer_id, fn (Builder $query, int $customer) => $query->where('customer_id', $customer))
    ->when($orders->min_total, fn (Builder $query, string $total) => $query->where('total', '>=', $total))),
```

The select searches on the server as it does in any form. It offers the records that the customers' resource shows the user, and none if they can't open its list. If the URL names a record that the select doesn't offer, the filter does nothing.

You may limit or label the records with the select's own methods, such as `queryUsing` and `optionLabelUsing`. A select in a filter can't create a record or open a table to choose from.

### Describing the active filter

By default, only the filter's label appears above the table. To show the chosen values, use `indicatorsUsing`. It returns a list of labels, each made with `Indicator::make`:

```php title="app/Admin/ProductResource.php" preview="The labels From $50 and Up to $200 above the table, each with a remove button."
use Halogen\Table\Indicator;

FormFilter::make('price', PriceRange::class, fn (Columns $range): array => [
    TextInput::make($range->min)->label('From')->prefix('$')->numeric()->nullable(),
    TextInput::make($range->max)->label('To')->prefix('$')->numeric()->nullable(),
])
    ->queryUsing(fn (Builder $query, PriceRange $range) => $query
        ->when($range->min !== null, fn (Builder $query) => $query->where('price', '>=', $range->min))
        ->when($range->max !== null, fn (Builder $query) => $query->where('price', '<=', $range->max)))
    ->indicatorsUsing(fn (PriceRange $range, Columns $columns): array => array_values(array_filter([
        $range->min === null ? null : Indicator::make("From \${$range->min}")->removing($columns->min),
        $range->max === null ? null : Indicator::make("Up to \${$range->max}")->removing($columns->max),
    ]))),
```

Here, each price gets its own label. A label has no remove button unless you add one. Pass `removing` the name of the value that the button clears, so your team may clear one price and keep the other.

To clear the whole filter with one button, use `removable` instead:

```php title="app/Admin/ProductResource.php" preview="One label, In the price range, with a remove button above the table."
FormFilter::make('price', PriceRange::class, fn (Columns $range): array => [
    TextInput::make($range->min)->label('From')->prefix('$')->numeric()->nullable(),
    TextInput::make($range->max)->label('To')->prefix('$')->numeric()->nullable(),
])
    ->queryUsing(fn (Builder $query, PriceRange $range) => $query
        ->when($range->min !== null, fn (Builder $query) => $query->where('price', '>=', $range->min))
        ->when($range->max !== null, fn (Builder $query) => $query->where('price', '<=', $range->max)))
    ->indicatorsUsing(fn (): array => [Indicator::make('In the price range')->removable()]),
```

## Setting default values

A table may open with some of its filters already on. Pass the values to the `default` method of a select filter:

```php title="app/Admin/OrderResource.php" preview="Orders 10264 and 10265 under an active filter reading Status: Pending, Processing."
use App\Enums\OrderStatus;
use Halogen\Table\SelectFilter;

SelectFilter::enum($order->status)->multiple()->default(OrderStatus::Pending, OrderStatus::Processing),
```

A ternary filter takes `true` for yes or `false` for no:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\TernaryFilter;

TernaryFilter::make($product->featured)->default(true),
```

A date filter takes a `DateRange`, such as the last seven days:

```php title="app/Admin/OrderResource.php"
use Halogen\Schema\DateRange;
use Halogen\Table\DateFilter;

DateFilter::make($order->placed_at)->label('Placed')->default(DateRange::Last7Days),
```

On a query filter, `default` takes no value and checks the box:

```php title="app/Admin/QueryResource.php" preview="Orders 10264 and 10265 under an active To ship filter."
use Halogen\Table\QueryFilter;
use Illuminate\Database\Eloquent\Builder;

QueryFilter::make('open')
    ->label('To ship')
    ->default()
    ->queryUsing(fn (Builder $query) => $query->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])),
```

Defaults apply while the URL sets none of the table's filters. Your team may still clear them.

## Using a column twice

If two filters use the same column, they need different names in the URL. You may set one using `name`:

```php title="app/Admin/OrderResource.php"
use Halogen\Table\SelectFilter;

SelectFilter::enum($order->status),
SelectFilter::enum($order->status)->name('any_status')->label('Any status')->multiple(),
```

## Keeping a filter in view

If your table has many filters, use `alwaysVisible` on the ones your team needs most. The others wait under **Add filter** until someone adds them or a link turns them on:

```php title="app/Admin/OrderResource.php" preview="The Filters panel with only a Status select and an Add filter button."
use Halogen\Table\DateFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;

$busyOrders = Table::make([TextColumn::make($order->number)])->filters([
    SelectFilter::enum($order->status)->alwaysVisible(),
    DateFilter::make($order->placed_at)->label('Placed'),
    TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
]);
```

## Changing where filters appear

By default, the filters open in a small panel under the **Filters** button. If they need more room, you may open them in a modal using `filtersLayout`:

```php title="app/Admin/OrderResource.php" preview="A Filters modal with a Status select, From and To dates under Placed, and a Shipped select."
use Halogen\Schema\FiltersLayout;
use Halogen\Table\DateFilter;
use Halogen\Table\SelectFilter;
use Halogen\Table\Table;
use Halogen\Table\TernaryFilter;
use Halogen\Table\TextColumn;

$inModal = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::Modal);
```

You may also keep them on the page, above, below or on either side of the table:

```php title="app/Admin/OrderResource.php"
$aboveOrders = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::BeforeContentCollapsible);
```

These are the layouts, each a value of `FiltersLayout`:

| Place | In code |
|---|---|
| Panel under the button | `Dropdown` |
| Modal | `Modal` |
| Above the table | `AboveContent`, `AboveContentCollapsible` |
| Below the table | `BelowContent` |
| Before the table | `BeforeContent`, `BeforeContentCollapsible` |
| After the table | `AfterContent`, `AfterContentCollapsible` |

Filters before or after the table stay in view while the page scrolls. A collapsible layout has a button that hides the filters.

When the table has little room, every layout goes back to the **Filters** button. On a phone, the button opens a sheet at the bottom of the screen.

### Putting a filter beside the search

If your team uses a filter all day, you may give it a button of its own next to the search using `promoted`:

```php title="app/Admin/OrderResource.php" preview="A Status button between the search and the Filters button."
$ordersByStatus = Table::make([TextColumn::make($order->number)])->filters([
    SelectFilter::enum($order->status)->promoted(),
    DateFilter::make($order->placed_at)->label('Placed'),
    TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
]);
```

It works at once, and the button shows the chosen value. The filter also stays under **Filters** with the others, where your team finds it when the table is narrow. If you promote every filter, the **Filters** button only appears then.

Keep it to the few filters that your team needs most, since more than three take a row of their own under the search. A layout that shows the filters on the page has no use for `promoted`, so nothing changes there.

### Waiting for the Apply button

In a panel, a modal or a phone's sheet, the filters wait until the user presses **Apply**. To filter as soon as something changes, use `withoutDeferredFilters`:

```php title="app/Admin/OrderResource.php" preview="The Filters panel with Status and Placed and no Apply button."
$immediate = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
    ])
    ->withoutDeferredFilters();
```

Filters that stay on the page do the opposite and work immediately. If your query is slow, you may add the button there using `deferFilters`:

```php title="app/Admin/OrderResource.php"
$applied = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
    ])
    ->filtersLayout(FiltersLayout::AboveContent)
    ->deferFilters();
```

### Arranging filters in columns

By default, filters use up to four columns when there is room. To set the number yourself, use `filtersFormColumns`:

```php title="app/Admin/OrderResource.php"
$inColumns = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::AboveContent)
    ->filtersFormColumns(3);
```

You may also change the number with the width of the form, passing an array of widths:

```php title="app/Admin/OrderResource.php"
$responsive = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::AboveContent)
    ->filtersFormColumns(['default' => 1, 'sm' => 2, 'lg' => 3]);
```

### Changing the size

You may set the width of the panel or modal using `filtersFormWidth`. To make the filters scroll past a certain height, use `filtersFormMaxHeight`:

```php title="app/Admin/OrderResource.php" preview="A wider Filters modal with Status and Placed side by side and Shipped below them."
use Halogen\Schema\Width;

$inWideModal = Table::make([TextColumn::make($order->number)])
    ->filters([
        SelectFilter::enum($order->status),
        DateFilter::make($order->placed_at)->label('Placed'),
        TernaryFilter::nullable($order->shipped_at)->label('Shipped'),
    ])
    ->filtersLayout(FiltersLayout::Modal)
    ->filtersFormWidth(Width::ThreeXl)
    ->filtersFormMaxHeight('70vh');
```

The height is a positive number with a unit: `px`, `rem`, `em`, `vh`, `dvh` or `svh`.

### Grouping filters

You may arrange your filters in grids and sections using `filtersFormSchema`. Give a grid its number of columns and a section its heading. Then list the names of the filters that go inside:

```php title="app/Admin/ProductResource.php" preview="A Filters modal with Status beside Featured, above a Store page section holding On sale and Has a manual."
use Halogen\Table\FiltersGrid;
use Halogen\Table\FiltersSection;

$grouped = Table::make([TextColumn::make($product->name)])
    ->filters([
        SelectFilter::enum($product->status),
        TernaryFilter::make($product->featured),
        TernaryFilter::nullable($product->sale_price)->label('On sale'),
        TernaryFilter::nullable($product->manual)->label('Has a manual'),
    ])
    ->filtersLayout(FiltersLayout::Modal)
    ->filtersFormSchema([
        FiltersGrid::make(['status', 'featured'])->columns(2),
        FiltersSection::make('Store page', ['sale_price', 'manual'])
            ->description('What customers see beside the photos.')
            ->columns(2)
            ->collapsible(),
    ]);
```

A section may have a `description` and its own `columns`. If you add `collapsible`, your team can fold it.

Filters that you don't name come after the groups. If you name one twice or misspell it, the panel won't start.

To change the number of columns with the width, pass an array to `columns`, as you do to `filtersFormColumns`.

## Available methods

These methods go on a filter:

| Option | Method | Does |
|---|---|---|
| Label | `label` | Change the filter's name. |
| URL name | `name` | Tell two filters on one column apart. |
| In view | `alwaysVisible` | Keep the filter in view and move others under **Add filter**. |
| Beside the search | `promoted` | Give the filter a button of its own. |
| Default | `default` | Turn the filter on when the table opens. |
| Choices | `options`, `SelectFilter::enum`, `optionsUsing` | List the choices of a select filter or load them. |
| Several values | `multiple` | Let your team choose more than one value. |
| Placeholder | `placeholder` | Change the text of the choice that clears the filter. |
| No value | `emptyOption`, `emptyOptionLabel` | Offer the records without a value, under a label. |
| Relationship | `SelectFilter::relationship` | Filter by a related record. |
| Searching choices | `searchable`, `preload` | Search the choices and load the first ones with the page. |
| Record labels | `optionLabelUsing` | Write the label of each related record. |
| Your own select | `SelectFilter::query` | Offer choices for a query you write. |
| Found choices | `searchResultsUsing`, `optionLabelsUsing` | Find choices as the user types and label the chosen ones. |
| Answers | `trueLabel`, `falseLabel` | Rename **Yes** and **No** in a ternary filter. |
| Your own question | `TernaryFilter::query` | Ask a yes or no question with a query you write. |
| Time | `time` | Add hours and minutes to a date filter. |
| Ranges | `DateRange` | Name the range that a date filter opens on. |
| Query | `queryUsing` | Write the query, or narrow the related records on offer. |
| Switch | `toggle` | Show a switch in place of a checkbox. |
| Form | `FormFilter::make` | Give a query filter several inputs. |
| Record in a form | `Select::relationship` | Choose a related record beside the form's other inputs. |
| Active labels | `indicatorsUsing`, `Indicator::make` | Describe the chosen values above the table. |
| Removing a label | `removable`, `removing` | Add a button that clears the whole filter or one of its values. |

These methods go on the table:

| Option | Method | Does |
|---|---|---|
| Filters | `filters` | Add filters to the table. |
| Layout | `filtersLayout` | Choose where the filters appear. |
| Apply button | `deferFilters`, `withoutDeferredFilters` | Wait for **Apply** or filter at once. |
| Columns | `filtersFormColumns` | Set the number of columns. |
| Size | `filtersFormWidth`, `filtersFormMaxHeight` | Set the width and the height at which filters scroll. |
| Groups | `filtersFormSchema`, `FiltersGrid::make`, `FiltersSection::make` | Arrange the filters in grids and sections. |

| Section | `description`, `columns`, `collapsible` | Explain a section, set its columns or let it fold. |
