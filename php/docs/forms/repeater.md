# Repeater

Let your team edit a list of items, each with the same fields, from a JSON column or related records.

## Introduction

A repeater lets your team add several items with the same fields, such as the addresses of a customer. Pass the column, the class of an item and the item's fields to the `make` method:

```php title="app/Admin/CustomerResource.php" preview="An Addresses field holding one card with a label, a street, a city and a country, above a button to add another."
use App\Admin\Items\Address;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Repeater;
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
            Repeater::make($customer->addresses, Address::class, Address::fields(...)),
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

The other examples of addresses on this page reuse `Address::fields`.

The column holds the items as JSON, so cast it to `array` in your model. The class of an item implements `Input`, and its constructor has a parameter for each field of the form:

```php title="app/Admin/Items/Address.php"
use Halogen\Action\Input;
use Halogen\Eloquent\Columns;
use Halogen\Form\TextInput;

/** An address that a customer ships to, one of the list on their record. */
final readonly class Address implements Input
{
    public function __construct(
        public string $label,
        public string $street,
        public string $city,
        public string $country,
        public ?string $postal_code = null,
        public bool $primary = false,
    ) {}

    /**
     * @param  Columns<self>  $address
     * @return list<TextInput>
     */
    public static function fields(Columns $address): array
    {
        return [
            TextInput::make($address->label)->required(),
            TextInput::make($address->street)->required(),
            TextInput::make($address->city)->required(),
            TextInput::make($address->country)->required(),
        ];
    }
}
```

:::warning
Each save writes the whole list again. If a field of the item isn't in the form, it goes back to the default of its constructor parameter. The panel doesn't start if that parameter has no default and can't be `null`. To keep a value without showing it, use a [hidden field](hidden.md).
:::

If each item has a different set of fields, use a [builder](builder.md). For a list of plain words, use a [tags input](tags-input.md). Like every field, a repeater has methods for its [label, help and required mark](fields.md).

## Arranging the items

### Putting fields in columns

By default, the fields of an item are stacked. You may put them side by side using the `columns` method of the repeater:

```php title="app/Admin/CustomerResource.php" preview="An address whose four fields sit in two columns."
use App\Admin\Items\Address;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))->columns(2),
```

### Showing the cards in a grid

You may put the cards themselves side by side using `grid`:

```php title="app/Admin/CustomerResource.php" preview="Two address cards side by side."
use Halogen\Eloquent\Columns;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->grid(2),
```

On a narrow screen, the cards are stacked again.

### Using a table

If the items have a few short fields, you may show each one as a row using the `table` method. In this example, a buying guide has a list of links:

```php title="app/Admin/Items/Link.php"
use Halogen\Action\Input;

final readonly class Link implements Input
{
    public function __construct(
        public string $label,
        public string $url,
        public bool $new_tab = false,
    ) {}
}
```

```php title="app/Admin/GuideResource.php" preview="A table of two links, each row with a label, an address and a toggle for a new tab."
use App\Admin\Items\Link;
use Halogen\Form\TableColumn;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

Repeater::make($guide->links, Link::class, fn (Columns $link): array => [
    TextInput::make($link->label)->required(),
    TextInput::make($link->url)->url()->required(),
    Toggle::make($link->new_tab),
])->table([
    TableColumn::make('Label'),
    TableColumn::make('Address'),
    TableColumn::make('New tab'),
]),
```

Pass one `TableColumn` for each field, in the same order. If you group fields in a [layout](layout.md), the group takes one column. The panel doesn't start if the numbers differ.

If the form is narrower than 36rem, as on a phone, the fields of a row are stacked under their headings.

You may adjust each column. This table marks the first as required, hides the second heading and wraps the third:

```php title="app/Admin/GuideResource.php" preview="A table of links with a required Label heading, an empty heading and a centered heading over two lines."
use Halogen\Schema\Alignment;

Repeater::make($guide->links, Link::class, fn (Columns $link): array => [
    TextInput::make($link->label)->required(),
    TextInput::make($link->url)->url()->required(),
    Toggle::make($link->new_tab),
])->table([
    TableColumn::make('Label')->markAsRequired()->width('10rem'),
    TableColumn::make('Address')->hiddenHeaderLabel(),
    TableColumn::make('Open in another tab')
        ->wrapHeader()
        ->alignment(Alignment::Center)
        ->width('6rem'),
]),
```

- `markAsRequired` adds an asterisk to the heading. The field itself still needs `required`.
- `hiddenHeaderLabel` hides the heading but keeps it for screen readers.
- `wrapHeader` lets a long heading take several lines.
- `alignment` aligns the heading.
- `width` takes a CSS length.

### Using one field per item

If an item has a single field, you may leave out the card using `simple`:

```php title="app/Admin/Items/Tip.php"
use Halogen\Action\Input;

final readonly class Tip implements Input
{
    public function __construct(public string $text) {}
}
```

```php title="app/Admin/GuideResource.php" preview="Two tips, each a single text input with a button to delete it."
use App\Admin\Items\Tip;

Repeater::make($guide->tips, Tip::class, fn (Columns $tip): array => [
    TextInput::make($tip->text)->hiddenLabel()->required(),
])->simple(),
```

The column still holds a list of objects, and each one here has a `text`.

### Saving space

You may reduce the space around the fields using `compact`:

```php title="app/Admin/CustomerResource.php" preview="An address card with less space around its fields."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->compact(),
```

This works for cards and for tables.

## Labeling the items

By default, a card's heading is its position, such as "Item 1". You may show the value of a field instead using `itemLabel`:

```php title="app/Admin/CustomerResource.php" preview="An address card headed Home."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label),
```

The heading changes as your team types. While the field is empty, the card shows its position.

To show both, add `itemNumbers`:

```php title="app/Admin/CustomerResource.php" preview="An address card headed 1. Home."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->itemNumbers(),
```

## Adding items

### Customizing the add button

By default, the button under the list says "Add to" and the field's label. You may change its text using `addActionLabel`:

```php title="app/Admin/CustomerResource.php" preview="A button that says Add address under an address card."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->addActionLabel('Add address'),
```

### Adding an item between others

By default, your team adds an item at the end. You may show a button between every two cards using the `addBetween` method:

```php title="app/Admin/CustomerResource.php" preview="A plus button between the Home and Office cards."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->addBetween(),
```

This has no effect in a grid or a table.

### Copying an item

You may add a button that copies an item using `cloneable`:

```php title="app/Admin/CustomerResource.php" preview="An address card with a copy button beside the delete button."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->cloneable(),
```

The copy appears right after the original.

### Starting with a few items

By default, the list is empty on the create page. You may start with a few items to fill in using `defaultItems`. Each one holds the default values of its fields:

```php title="app/Admin/CustomerResource.php" preview="Two empty address cards on a Create form."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->defaultItems(2),
```

If the list has a higher [minimum](#limiting-the-number-of-items), it starts with that many instead. The edit page always shows the items that are saved.

## Limiting the number of items

You may set the lowest and highest number of items using `minItems` and `maxItems`:

```php title="app/Admin/CustomerResource.php" preview="Two address cards without a button to add a third."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->minItems(1)
    ->maxItems(2),
```

Once the list is full, the buttons that add an item disappear.

The panel doesn't start if the highest number is less than the lowest, or less than the number of items the list starts with.

### Limiting the size of a request

By default, a list may hold 500 items when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. A list inside an item has a limit of its own. You may change this number using `maxItemsForProcessing`:

```php title="app/Admin/CustomerResource.php"
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->maxItemsForProcessing(1_000),
```

## Requiring different values

Sometimes no two items may hold the same value. You may check this by calling the `distinct` method on a field of the item. In this example, each address needs its own label, and only one may be the primary address:

```php title="app/Admin/CustomerResource.php"
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

Repeater::make($customer->addresses, Address::class, fn (Columns $address): array => [
    TextInput::make($address->label)->required()->distinct(),
    TextInput::make($address->street)->required(),
    TextInput::make($address->city)->required(),
    TextInput::make($address->country)->required(),
    Toggle::make($address->primary)->distinct(),
]),
```

On a toggle, at most one item may be on. Empty fields don't count. In a field with several choices, each choice may appear in one item only.

## Reordering items

Your team may drag the items by their handles, or press the buttons that move an item up or down. The handles also work from the keyboard. Press Space to pick up an item, move it with the arrow keys and press Space again. If the items are [rows of a table](#using-a-table), the moves are in each row's menu until the form is wide enough for the buttons.

You may leave out the buttons using the `withoutReorderingButtons` method. Only do this for a list whose order hardly matters, since some people can't drag:

```php title="app/Admin/CustomerResource.php" preview="Two address cards, each with a handle and a delete button."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->withoutReorderingButtons(),
```

If the order doesn't matter, you may remove the handles and the buttons using `withoutReordering`:

```php title="app/Admin/CustomerResource.php" preview="An address card without a handle or buttons to move it."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->withoutReordering(),
```

## Folding the cards

If a list gets long, you may let your team fold the cards using the `collapsible` method:

```php title="app/Admin/CustomerResource.php" preview="An open address card with a button to fold it."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->collapsible(),
```

To start with every card folded, use `collapsed`. You don't need to call both methods:

```php title="app/Admin/CustomerResource.php" preview="Two folded address cards, Home and Office."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->collapsed(),
```

If the list has two cards or more, buttons above it fold and open all of them at once. A card opens by itself if one of its fields has an error. An item that someone adds starts open.

## Removing items

A deleted item disappears from the form at once, and from the record when someone saves the form. Until then, a message offers to put it back. You may ask your team to confirm first using `requiresDeleteConfirmation`:

```php title="app/Admin/CustomerResource.php" preview="A dialog that asks whether to delete Home."
use App\Admin\Items\Address;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->requiresDeleteConfirmation(),
```

If your team should only edit the items that are already there, you may remove the add button using `withoutAdding` and the delete buttons using `withoutDeleting`:

```php title="app/Admin/CustomerResource.php" preview="An address card without buttons to add or delete."
Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->withoutAdding()
    ->withoutDeleting(),
```

If the items are in a column, these methods only change the form. The server still accepts a longer or shorter list, so also limit the number of items with `minItems` and `maxItems`.

## Adding buttons to each item

You may add your own buttons to each item using `extraItemActions`. This one copies the street to the clipboard:

```php title="app/Admin/CustomerResource.php" preview="An address card with a Copy street button in its heading."
use App\Admin\Items\Address;
use Halogen\Action\ClientAction;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;

Repeater::make($customer->addresses, Address::class, Address::fields(...))
    ->itemLabel(fn (Columns $address) => $address->label)
    ->extraItemActions(fn (Columns $address): array => [
        ClientAction::copy('Copy street', $address->street),
    ]),
```

These buttons work in the browser, so they may copy a value or fill in a field. They can only use the fields of the item's form. For the actions you may use, see [form actions](form-actions.md).

## Reading the form around an item

An item may follow a field outside the list. For example, each address may ask for a postal code only when the customer lives in the United States. A [condition](conditional-fields.md#reading-the-form-around-an-item) reads such a field, and so may the [options of a select](select.md#depending-on-the-form-around-an-item).

## What an item may hold

Most fields work inside an item, with a few exceptions:

- A field of a JSON column can't use the `unique` rule. To keep the items of one list different, see [requiring different values](#requiring-different-values).
- A field can't have a form action that runs on the server.
- A select can't choose from a [table](relationship-select.md#choosing-a-record-from-a-table). It may still [create and edit its options](relationship-select.md#where-a-select-may-open-a-form). In a JSON column, use `Select::records`, since the items have no relationship to read.
- The items of a JSON column can't hold a repeater of related records.

A JSON column is saved as a whole. If the user may not see or change one field of the items, they can't edit the list.

### Asking for a password in an item

An item may ask for a [password](text-input.md#asking-for-a-password). This only works in a repeater of [related records](#editing-related-records). The page shows the item without it, and leaving the field blank keeps the saved one.

## Editing related records

A repeater may also edit the records of a has-many relationship, such as the items of an order. Pass the relationship to `Repeater::hasMany`:

```php title="app/Admin/OrderResource.php" preview="A table of two order items, each with a product, a quantity and a unit price."
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;
use Halogen\Form\Select;
use Halogen\Form\TableColumn;
use Halogen\Form\TextInput;

Repeater::hasMany($order->items, fn (Columns $item): array => [
    Select::relationship($item->product->name)->searchable()->required(),
    TextInput::make($item->quantity)->required()->minValue(1),
    TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
])
    ->table([
        TableColumn::make('Product')->markAsRequired(),
        TableColumn::make('Quantity')->markAsRequired()->width('8rem'),
        TableColumn::make('Unit price')->markAsRequired()->width('10rem'),
    ])
    ->label('Items')
    ->addActionLabel('Add item'),
```

When someone saves the form, Halogen updates these records and creates one for each item that they added or copied. This happens in the same transaction as the order, so a failure undoes everything.

:::warning
A record that is missing from the list is deleted. If its resource keeps a [trash](../resources/deleting-records.md), the record moves there, and the list leaves out the records that are already in it. If your team should only see part of the records, use a [relation manager](../resources/managing-relationships.md) instead.
:::

If you call `withoutDeleting`, missing records stay in the database.

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start. The [policy](../users/policies.md) of that resource decides who may create, update and delete each record. If it refuses one, nothing is saved.

A relation manager also suits longer lists, since your team may search and sort them.

### Keeping the order

By default, related records are listed by their keys and can't be moved. If the related table has an integer column for the position, pass it to `orderColumn`:

```php title="app/Admin/GuideResource.php"
Repeater::hasMany($guide->steps, fn (Columns $step): array => [
    TextInput::make($step->title)->required(),
])->orderColumn(fn (Columns $step) => $step->position),
```

Your team may then reorder the items. Each save writes their positions, starting from 1.

### Repeating records inside records

The items of a has-many repeater may hold another one. In this example, a customer has orders, and each order has items:

```php title="app/Admin/CustomerResource.php" preview="An order card with its number, total, country and date, holding a nested card for one item."
use Halogen\Form\DateTimePicker;

Repeater::hasMany($customer->orders, fn (Columns $order): array => [
    TextInput::make($order->number)->required()->maxLength(20),
    TextInput::make($order->total)->prefix('$')->required()->minValue(0),
    TextInput::make($order->shipping_country)->required()->maxLength(100),
    DateTimePicker::make($order->placed_at)->required(),
    Repeater::hasMany($order->items, fn (Columns $item): array => [
        Select::relationship($item->product->name)->label('Product')->required(),
        TextInput::make($item->quantity)->required()->minValue(1),
        TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
    ])->columnSpanFull(),
])->columns(2),
```

When an order is removed, its items are deleted first. If the inner repeater has `withoutDeleting`, nobody can remove an order that still has items, and the save is refused.

### Copying the items with their record

When your team [copies a record](../actions/built-in-actions.md#copying-the-items-of-a-repeater), its items stay with the original unless you name the repeater's relationship in `copiedItems`.

### Showing a total

A function on the repeater runs each time someone changes, adds or removes an item. Use it to [add up the items](conditional-fields.md#adding-up-a-repeater) while someone fills in the form, to [change their fields](conditional-fields.md#filling-the-items-of-a-repeater) or to [add and remove items](conditional-fields.md#adding-and-removing-the-items-of-a-repeater).

### Uploading files

An item may hold a [file upload](file-upload.md) too. This form edits the manuals of the products in a category:

```php title="app/Admin/CategoryResource.php" preview="A Manuals field holding the name of a product and its PDF."
use Halogen\Form\FileUpload;

Repeater::hasMany($category->products, fn (Columns $product): array => [
    TextInput::make($product->name)->required()->maxLength(255),
    FileUpload::make($product->manual)
        ->disk('public')
        ->directory('manuals')
        ->acceptedFileTypes('application/pdf'),
])
    ->label('Manuals')
    ->withoutAdding()
    ->withoutDeleting(),
```

### Running code when an item is saved

You may run your own code when a related record is written. The `afterCreate` and `afterDelete` methods run after a record is created or deleted. In this example, adding an item takes it out of the stock, and deleting it puts it back:

```php title="app/Admin/OrderResource.php"
use App\Models\OrderItem;
use Halogen\Form\Field;
use Halogen\Form\Form;

public function form(Columns $order): Form
{
    return Form::make([
        Repeater::hasMany($order->items, $this->itemFields(...))
            ->afterCreate(fn (OrderItem $item) => $item->product()->decrement('stock', $item->quantity))
            ->afterDelete(fn (OrderItem $item) => $item->product()->increment('stock', $item->quantity)),
    ]);
}

/**
 * @param  Columns<OrderItem>  $item
 * @return list<Field>
 */
private function itemFields(Columns $item): array
{
    return [
        Select::relationship($item->product->name)->label('Product')->required(),
        TextInput::make($item->quantity)->required()->minValue(1),
        TextInput::make($item->unit_price)->prefix('$')->required()->minValue(0),
    ];
}
```

There are two more methods:

- `afterSave` runs after an existing record is updated, but not for an item without changes.
- `beforeDelete` runs before a record is deleted, once the policy allows it.

Here, a changed item sends the order back to pending, and nobody can delete the items of a shipped order:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;

Repeater::hasMany($order->items, $this->itemFields(...))
    ->afterSave(fn (OrderItem $item) => $item->order()->update(['status' => OrderStatus::Pending]))
    ->beforeDelete(fn (OrderItem $item) => abort_if(
        $item->order?->shipped_at !== null,
        409,
        "This order has shipped. Its items can't be deleted.",
    )),
```

All four run in the same transaction as the save, so an error undoes everything.

## Editing a join table

In a many-to-many relationship, the join table may have columns of its own. For example, a supplier has many products, with a delivery time for each. Pass the relationship and the column to show as the label to `Repeater::belongsToMany`:

```php title="app/Admin/SupplierResource.php"
use App\Models\Supply;
use Halogen\Eloquent\Columns;
use Halogen\Form\Repeater;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

Repeater::belongsToMany($supplier->products->name, Supply::class, fn (Columns $supply): array => [
    Toggle::make($supply->preferred),
    TextInput::make($supply->lead_time_days)->nullable()->suffix('days')->minValue(1),
])
    ->relatedLabel('Product')
    ->columns(2),
```

The second argument is the model of the join table. Name it in the relationship's `using` method, with its columns in `withPivot`:

```php title="app/Models/Supplier.php"
use Illuminate\Database\Eloquent\Relations\BelongsToMany;

/** @return BelongsToMany<Product, $this, Supply> */
public function products(): BelongsToMany
{
    return $this->belongsToMany(Product::class)->using(Supply::class)->withPivot('preferred', 'lead_time_days');
}
```

```php title="app/Models/Supply.php" preview="A Products field with a card for Aria Wireless Headphones, marked as preferred, with a lead time of 5 days."
use Illuminate\Database\Eloquent\Relations\Pivot;

/**
 * @property bool $preferred
 * @property int|null $lead_time_days
 */
final class Supply extends Pivot
{
    protected $table = 'product_supplier';

    protected function casts(): array
    {
        return ['preferred' => 'boolean', 'lead_time_days' => 'integer'];
    }
}
```

Each item starts with a select for the related record, and the same record can't appear twice. The other fields belong to the join row. If the join row has nothing to fill in, return an empty array.

The `relatedLabel` method names the select. The select offers the records that the related model's [resource](../resources/index.md) lets the user list.

When someone saves the form, Halogen updates the join rows to match the list, in the same transaction as the supplier. The items can't be reordered. If your team only needs to choose the records, use a [relationship select](relationship-select.md#many-to-many-relationships).

## Available methods

A repeater also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Repeater | `Repeater::make` | Edit a list in a JSON column. |
| Fields | the last argument of `make` | Set the fields of an item. |
| Columns | `columns` | Put the fields side by side. |
| Grid | `grid` | Put the cards side by side. |
| Table | `table`, `TableColumn::make` | Show each item as a row. |
| Table headings | `markAsRequired`, `hiddenHeaderLabel`, `wrapHeader`, `alignment`, `width` | Adjust a column of the table. |
| One field | `simple` | Show one field without a card. |
| Space | `compact` | Tighten the space around the fields. |
| Item label | `itemLabel`, `itemNumbers` | Name each card. |
| Add button | `addActionLabel` | Change the button's text. |
| Insert | `addBetween` | Add an item between two others. |
| Copy | `cloneable` | Copy an item. |
| Default | `defaultItems` | Start a new record with a few items. |
| Count | `minItems`, `maxItems` | Limit the number of items. |
| Processing | `maxItemsForProcessing` | Limit the items that the server reads. |
| Different values | `distinct` on a field | Refuse a value that another item has. |
| Order | `withoutReordering`, `withoutReorderingButtons` | Keep the items in place, or move them by their handles alone. |
| Folding | `collapsible`, `collapsed` | Fold the cards. |
| Confirmation | `requiresDeleteConfirmation` | Ask before an item is deleted. |
| Fixed list | `withoutAdding`, `withoutDeleting` | Remove the add or delete buttons. |
| Item buttons | `extraItemActions` | Add buttons to each item. |
| Related records | `Repeater::hasMany`, `orderColumn` | Edit related records and keep their order. |
| Hooks | `afterCreate`, `afterSave`, `beforeDelete`, `afterDelete` | Run code as a related record is written. |
| Join table | `Repeater::belongsToMany`, `relatedLabel` | Edit linked records and their join rows. |
