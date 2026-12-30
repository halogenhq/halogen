# Global Search

Let your team find a record from any page by typing part of its name in the command palette.

## Introduction

Global search finds a record from any page of the panel. Your team opens the [command palette](../panels/command-palette.md) with `Cmd+K` or `Ctrl+K`, types part of a customer's name and opens the customer. The results are grouped by resource.

If `make:halogen-resource` finds a text column that names the records, the resource it writes searches that column. For any other resource, choose the columns to search, using the `globalSearch` method:

```php title="app/Admin/CustomerResource.php"
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
final class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function globalSearch(Columns $customer): GlobalSearch
    {
        return GlobalSearch::make([$customer->name, $customer->email]);
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
            TextInput::make($customer->email)->email()->required()->unique(),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }
}
```

Each result shows the record's title, which comes from `recordTitle`. It opens the page that the record's row in the list opens: the Edit page, or the View page if the user may only view the record. If a resource has neither page, its records are results once you give them [a link of your own](#changing-the-title-and-link).

Users only find records they could reach from the list. They need permission to list the resource, and to view or update the record. The [resource's scope](../users/authorization.md) applies too.

## Choosing what to search

### Searching a related record

Your team may know the customer's name but not the order number. To search a column of a related record, name it through the relationship:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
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

    public function globalSearch(Columns $order): GlobalSearch
    {
        return GlobalSearch::make([$order->number, $order->customer->name]);
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->required()->maxLength(20),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ])->filters([SelectFilter::relationship($order->customer->name)]);
    }
}
```

Typing "Olivia" then finds both the customer and her orders. This only works for a `belongs_to` relationship.

If the table hides a column from some users, global search doesn't look in that column for them. Otherwise, a search could reveal the hidden value.

### Matching the whole phrase

By default, Halogen splits the search into words, and a record must match every word. "headphones black" finds "Black wireless headphones". The words may even match different columns. The other [search settings](../tables/searching.md) of the table apply here too.

If the exact phrase matters, turn this off using `withoutSplitTerms`:

```php title="app/Admin/ProductResource.php"
public function globalSearch(Columns $product): GlobalSearch
{
    return GlobalSearch::make([$product->name, $product->sku])->withoutSplitTerms();
}
```

To change the default for every resource, call `withoutSplitGlobalSearchTerms` on the panel. A resource can turn splitting back on using `splitTerms`.

## Changing the results

### Adding details

Two orders can look alike in a list of numbers. You may show a few values below each title using the `detailsUsing` method. If a value comes from a relationship, load it with the results in `queryUsing`:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\GlobalSearch\GlobalSearch;
use Illuminate\Database\Eloquent\Builder;

public function globalSearch(Columns $order): GlobalSearch
{
    return GlobalSearch::make([$order->number, $order->customer->name])
        ->queryUsing(fn (Builder $query): Builder => $query->with('customer'))
        ->detailsUsing(fn (Order $order): array => [
            'Customer' => $order->customer->name ?? '',
            'Total' => "\${$order->total}",
        ]);
}
```

:::warning
Everyone who finds the order sees these details. Leave out a value that only some of them may read.
:::

### Changing the title and link

You may build the title yourself using `titleUsing`, and open another page using `urlUsing`. In this example, an order opens in the filtered list, where your team has the row's buttons:

```php title="app/Admin/OrderResource.php"
public function globalSearch(Columns $order): GlobalSearch
{
    return GlobalSearch::make([$order->number, $order->customer->name])
        ->titleUsing(fn (Order $order): string => "Order #{$order->number}")
        ->urlUsing(fn (Order $order): string => self::indexUrl(['search' => $order->number]));
}
```

If you return no link for a record, its result opens the record's own page. A record without a page is then left out.

A link must use `http`, `https`, `mailto` or `tel`, or be a path in your application. Any other kind could run code in the browser, so Halogen drops the result.

### Adding more links

You may offer other links beside a result using the `actions` method. This example writes to the customer, or opens their orders in another tab with the customer filter [from above](#searching-a-related-record):

```php title="app/Admin/CustomerResource.php"
use App\Models\Customer;
use Halogen\Action\UrlAction;

public function globalSearch(Columns $customer): GlobalSearch
{
    return GlobalSearch::make([$customer->name, $customer->email])
        ->actions([
            UrlAction::make('Email')->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
            UrlAction::make('Orders')
                ->urlUsing(fn (Customer $customer): string => OrderResource::indexUrl(['filter' => ['customer' => $customer->id]]))
                ->openUrlInNewTab(),
        ]);
}
```

`UrlAction::make` takes the link's text, and `urlUsing` builds its address from the record. Use `openUrlInNewTab` to keep the current page open. To hide a link for some records, return `false` from `visibleUsing`. To check the user, pass an ability of the policy to `visibleFor`.

If a link's address isn't allowed, Halogen drops that link and keeps the result.

### Limiting and ordering the results

By default, each resource shows up to ten results. You may change this using `limit`, which takes at least one. To order the groups, use `sort`. Smaller numbers come first:

```php title="app/Admin/OrderResource.php"
public function globalSearch(Columns $order): GlobalSearch
{
    return GlobalSearch::make([$order->number, $order->customer->name])
        ->limit(5)
        ->sort(1);
}
```

### Finding the closest record first

By default, the records with the highest primary keys come first inside a group.  If your team types whole order numbers, put the closest records first using `rankResults`:

```php title="app/Admin/OrderResource.php"
public function globalSearch(Columns $order): GlobalSearch
{
    return GlobalSearch::make([$order->number, $order->customer->name])->rankResults();
}
```

For the search "INV-10", the group then has this order:

1. A record that has exactly "INV-10" in one of the searched columns.
2. A record with a searched column that starts with it, such as "INV-1042".
3. The other matches.

To find the closest records, the database compares every match of the search, so a common word takes longer in a large table.

If you sort the query yourself in `queryUsing`, your order comes before the closest match.

:::warning
To compare the matches, the database reads all of them. Without this option, it stops once the group is full. The larger the table and the shorter the search, the longer it takes: a single letter matches almost every record. On PostgreSQL, add a [trigram index](../tables/searching.md#trigram) to each searched column. It helps most with longer searches.
:::

### Opening every match in the list

If a resource has more matches than its limit, its group ends with a link such as **All results in Customers**. It opens the list with the same search.

The list must show the same records as the search, so the link only appears if the list:

- searches the same columns, without a search function of your own.
- splits the search into words the same way.
- has no tabs, or has a tab that keeps every record. The link opens that tab.

If the table has [filters with a default](../tables/filters.md#setting-default-values), the link opens the list without them. A [nested resource](nested-resources.md) has no link, because its list shows the records of one parent.

## Including nested records

Global search also finds the records of a [nested resource](nested-resources.md), so your team doesn't have to open the parent first. Name the parent in the details, since "Desk lamp" alone doesn't say which order it's in:

```php title="app/Admin/OrderItemResource.php"
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\GlobalSearch\GlobalSearch;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;

/** @extends \Halogen\Resource<OrderItem> */
final class OrderItemResource extends Resource
{
    public function parentRelationship(Columns $item): Relation
    {
        return $item->order;
    }

    public function navigationLabel(): string
    {
        return 'Items';
    }

    public function globalSearch(Columns $item): GlobalSearch
    {
        return GlobalSearch::make([$item->product->name])
            ->queryUsing(fn (Builder $query): Builder => $query->with(['product', 'order']))
            ->titleUsing(fn (OrderItem $item): string => $item->product->name ?? '')
            ->detailsUsing(fn (OrderItem $item): array => ['Order' => "#{$item->order?->number}"]);
    }

    public function form(Columns $item): Form
    {
        return Form::make([
            TextInput::make($item->quantity)->required()->minValue(1),
        ]);
    }

    public function table(Columns $item): Table
    {
        return Table::make([
            TextColumn::relationship($item->product->name)->label('Product'),
        ]);
    }
}
```

Users only find an item if they can reach its order. The link opens the item under that order.

## Searching your own sources

You may add results that don't come from a resource, such as the pages of your team's handbook. Write a `GlobalSearchProvider` that names the group and returns its results in order:

```php title="app/Search/Handbook.php"
use Halogen\GlobalSearch\GlobalSearchProvider;
use Halogen\Schema\GlobalSearchResult;
use Illuminate\Contracts\Auth\Authenticatable;
use Illuminate\Support\Str;

final class Handbook implements GlobalSearchProvider
{
    private const array PAGES = [
        'Packing fragile orders' => 'https://handbook.example.com/packing',
        'Refunds and returns' => 'https://handbook.example.com/refunds',
        'Shipping rates' => 'https://handbook.example.com/shipping',
    ];

    public function id(): string
    {
        return 'handbook';
    }

    public function label(): string
    {
        return 'Handbook';
    }

    public function results(string $search, Authenticatable $user): array
    {
        $found = [];
        foreach (self::PAGES as $title => $url) {
            if (Str::contains($title, $search, ignoreCase: true)) {
                $found[] = new GlobalSearchResult($title, $url);
            }
        }

        return $found;
    }
}
```

The `id` must be unique in the panel and written in kebab case. Add the provider to the panel using the `globalSearchProviders` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Search\Handbook;

->globalSearchProviders([Handbook::class]);
```

:::warning
Halogen can't check who may read a provider's results. If some are private, check the user before you return them.
:::

If a result or one of its links has an address that isn't allowed, Halogen drops the whole result and reports it.

These groups come after those of the resources. A search has two seconds in total. Halogen asks one source after another. Once the time is up, it leaves out those that it hasn't asked yet and writes a line to the log.

## Configuring the palette's search

The palette waits half a second after the last key before it searches. You may change this using `globalSearchDebounce`, in milliseconds, up to five seconds. You may also choose the shortcuts that open the palette using `globalSearchKeyBindings`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Action\Key;
use Halogen\Action\KeyBinding;

->globalSearchDebounce(300)
->globalSearchKeyBindings(
    KeyBinding::make(Key::K)->primary(),
    KeyBinding::make(Key::Slash)->primary(),
);
```

`primary` is `Cmd` on a Mac and `Ctrl` elsewhere. Your list replaces the default shortcut and needs at least one entry.

Halogen searches for the first 1,000 characters. Each user may send 60 searches per minute.

### Turning search off

If the palette should only list pages and commands, turn off the search for records using the `withoutGlobalSearch` method:

```php title="app/Providers/AdminPanelProvider.php"
->withoutGlobalSearch();
```

A panel with a provider needs its search. If you keep both calls, `assertPanelBoots` fails.

## Testing global search

A test can check that a member of the team finds a record and that its link is right:

```php title="tests/Feature/GlobalSearchTest.php"
use App\Enums\Role;
use App\Models\Customer;
use App\Models\User;
use Tests\TestCase;

use function Pest\Laravel\actingAs;

it('finds an order by its customer', function () {
    /** @var TestCase $this */
    $olivia = Customer::query()->has('orders')->firstOrFail();
    $order = $olivia->orders()->firstOrFail();
    actingAs(User::query()->where('role', Role::Staff)->firstOrFail());

    [$customers, $orders] = $this->panel()->globalSearch($olivia->name);

    expect(array_column($customers->results, 'url'))->toContain(url("/admin/customers/{$olivia->id}/edit"))
        ->and(array_column($orders->results, 'url'))->toContain(url("/admin/orders/{$order->number}/edit"));
});
```

If some records are private, also test that a user without access doesn't find them.

## Available methods

These methods decide what the palette finds and how it shows each result.

| Option | Method | Does |
|---|---|---|
| Columns | `globalSearch`, `GlobalSearch::make` | Choose the columns to search. |
| Related columns | `$order->customer->name` | Search a column of a related record. |
| Words | `splitTerms`, `withoutSplitTerms`, `withoutSplitGlobalSearchTerms` | Match each word or the whole phrase. |
| Query | `queryUsing` | Load relationships or change the order. |
| Title | `titleUsing` | Build the title of a result. |
| Details | `detailsUsing` | Show values below the title. |
| Link | `urlUsing` | Open another page. |
| More links | `actions` | Offer links beside the result. |
| One link | `UrlAction::make`, `urlUsing`, `openUrlInNewTab` | Set a link's text, address and tab. |
| Hidden link | `visibleUsing`, `visibleFor` | Show a link for some records or users. |
| Limit | `limit` | Change the number of results. |
| Closest first | `rankResults` | Put exact matches first. |
| Order | `sort` | Order the groups. |
| Own source | `globalSearchProviders` | Add results from outside the resources. |
| Delay | `globalSearchDebounce` | Change the wait after typing. |
| Shortcuts | `globalSearchKeyBindings` | Choose the keys that open the palette. |
| Off | `withoutGlobalSearch` | Stop the palette from searching records. |
