# Repeatable Entry

Show each related record or stored item with entries of its own, one below another, side by side or in a table.

## Introduction

A repeatable entry shows the same entries for each item of a list. For example, a customer has several addresses, and each one has a label and a street. Pass the list to `RepeatableEntry::make` and the class and the entries of an item to `schema`:

```php title="app/Admin/CustomerResource.php" preview="A View page with the Home address at 1480 Valencia Street, a line, and the Office address at 600 Montgomery Street."
use App\Admin\Items\Address;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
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

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required(),
        ]);
    }

    public function infolist(Columns $customer): Infolist
    {
        return Infolist::make([
            RepeatableEntry::make($customer->addresses)
                ->schema(Address::class, fn (Columns $address): array => [
                    TextEntry::make($address->label),
                    TextEntry::make($address->street),
                ]),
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

By default, the items stack with a line between them. In a modal or an expanded table row, each item gets a card instead. A customer without addresses shows the entry's [placeholder](entries.md#explaining-a-value).

To let your team edit the list, use a [repeater](../forms/repeater.md) in the form.

## Reading items from a field

The column holds the addresses as JSON, so cast it to `array` on the model. The class of an item implements `Input`, and its constructor has a parameter for each value that an entry shows:

```php title="app/Admin/Items/Address.php"
use Halogen\Action\Input;

/** An address that a customer ships to, one of the list on their record. */
final readonly class Address implements Input
{
    public function __construct(
        public string $label,
        public string $street,
        public string $city,
        public string $country,
        public bool $primary = false,
    ) {}
}
```

The panel doesn't start if the column holds no list, such as an order's notes.

## Showing related records

You may show the records of a relationship using `RepeatableEntry::relationship`. It works with any relationship to many records. Here, the customer's orders appear in a [table](#showing-the-items-in-a-table):

```php title="app/Admin/CustomerResource.php" preview="A table of three orders with their number, status badge, total and date."
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;
use Halogen\Schema\Alignment;

RepeatableEntry::relationship($customer->orders)
    ->label('Orders')
    ->schema(Order::class, fn (Columns $order): array => [
        TextEntry::make($order->number)->prefix('#'),
        TextEntry::enum($order->status)
            ->badge(),
        TextEntry::make($order->total)->money('USD'),
        TextEntry::make($order->placed_at)->date(),
    ])
    ->table([
        TableColumn::make('Order'),
        TableColumn::make('Status'),
        TableColumn::make('Total')->alignment(Alignment::End)->width('8rem'),
        TableColumn::make('Placed'),
    ]),
```

If the panel has a resource for the related records, Halogen only loads those the user may list. A record that its policy doesn't let the user view shows without its private files.

The entries inside read the item itself. They can't show another relationship or sit in a section that loads later.

## Arranging the items

By default, the items stack and their entries share one column. You may put the items side by side using `grid` and arrange the entries inside each item using `columns`:

```php title="app/Admin/CustomerResource.php" preview="A View page with Home and Office side by side, each with a check or a cross, a street, a city and a country."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;
use Halogen\Schema\FontWeight;

RepeatableEntry::make($customer->addresses)
    ->schema(Address::class, fn (Columns $address): array => [
        TextEntry::make($address->label)->hiddenLabel()->weight(FontWeight::Medium),
        IconEntry::boolean($address->primary)
            ->labels([true => 'Primary', false => 'Other'])
            ->iconOnly(),
        TextEntry::make($address->street)->columnSpanFull(),
        TextEntry::make($address->city),
        TextEntry::make($address->country),
    ])
    ->label('Addresses')
    ->grid(2)
    ->columns(2),
```

When there's less room, fewer items share a row.

If the items are short, you may leave out the lines and the cards using `withoutContainer`:

```php title="app/Admin/CustomerResource.php" preview="A View page with the Home and Office addresses below each other without a line between them."
RepeatableEntry::make($customer->addresses)
    ->schema(Address::class, fn (Columns $address): array => [
        TextEntry::make($address->label),
        TextEntry::make($address->street),
    ])
    ->label('Addresses')
    ->withoutContainer(),
```

## Showing the items in a table

If your team compares the items, a table is easier to read. Pass a heading for each entry to `table`, as the orders above do. Use `TableColumn::make` to create one.

The first heading belongs to the first entry in `schema`, the second to the second, and so on. If the numbers differ, the panel fails to start. If a user may not see an entry, its heading disappears too.

If you put several entries in a [group](../forms/layout.md), they share one cell and need one heading. If you call `schema` again, its entries replace the ones you already added.

You may align a column using `alignment` and give it a fixed CSS width using `width`. The orders use both for their totals.

### Changing the headings

A narrow column may not need a visible heading. Use `hiddenHeaderLabel` to keep it for screen readers alone. To let a long heading take several lines, use `wrapHeader`:

```php title="app/Admin/CustomerResource.php" preview="A table of addresses with a check or a cross under an empty heading and a heading on two lines."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Entries\IconEntry;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TableColumn;
use Halogen\Entries\TextEntry;

RepeatableEntry::make($customer->addresses)
    ->schema(Address::class, fn (Columns $address): array => [
        IconEntry::boolean($address->primary)->iconOnly(),
        TextEntry::make($address->label),
        TextEntry::make($address->street),
    ])
    ->table([
        TableColumn::make('Primary')->hiddenHeaderLabel()->width('3rem'),
        TableColumn::make('What the customer calls it')->wrapHeader()->width('8rem'),
        TableColumn::make('Street'),
    ]),
```

## Limiting the number of items

By default, a repeatable entry shows up to 1,000 items. You may set another limit using `maxItemsForProcessing`:

```php title="app/Admin/OrderResource.php"
use App\Models\OrderItem;
use Halogen\Eloquent\Columns;
use Halogen\Entries\RepeatableEntry;
use Halogen\Entries\TextEntry;

RepeatableEntry::relationship($order->items)
    ->schema(OrderItem::class, fn (Columns $item): array => [
        TextEntry::make($item->quantity),
        TextEntry::make($item->unit_price)->money('USD'),
    ])
    ->maxItemsForProcessing(100),
```

If a record has more items than that, the View page fails with a 413 error. This way, your team never reads part of a list as if it were all of it.

If the list can keep growing, show the records in a [table below the page](../resources/managing-relationships.md) instead, which loads them a page at a time.

## Available methods

A repeatable entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Stored items | `RepeatableEntry::make` | Read a list from one field. |
| Related records | `RepeatableEntry::relationship` | Read a relationship to many records. |
| Contents | `schema` | Set the entries that each item shows. |
| Arrangement | `grid`, `columns` | Set the items in a row and the columns inside each. |
| Plain list | `withoutContainer` | Leave out the lines or cards between the items. |
| Table | `table`, `TableColumn::make` | Show the items as rows under headings. |
| Heading | `hiddenHeaderLabel`, `wrapHeader` | Hide a heading from view or let it wrap. |
| Column | `alignment`, `width` | Align a column or fix its width. |
| Limit | `maxItemsForProcessing` | Change the limit on items. |
