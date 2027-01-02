# Entries

Label an entry, link it, decide who sees it and arrange it beside the others.

## Introduction

An entry shows one value of a record under a label. Here, two [text entries](text-entry.md) show a product's name and price:

```php title="app/Admin/ProductResource.php" preview="The name Aria Wireless Headphones beside a price of $249.00."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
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

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name),
            TextEntry::make($product->price)->money('USD'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
        ]);
    }
}
```

The methods on this page work on every kind of entry, such as an [icon](icon-entry.md), an [image](image-entry.md) or a [repeatable entry](repeatable-entry.md).

If no built-in entry fits your value, you may draw it with a [component of your own](../customization/custom-components.md).

## Changing the label

By default, Halogen makes the label from the column's name. For example, `created_at` becomes "Created at". You may write your own using `label`:

```php title="app/Admin/ProductResource.php" preview="An entry labelled SKU showing AUD-1001."
use Halogen\Entries\TextEntry;

TextEntry::make($product->sku)->label('SKU'),
```

You may also pass a key from your [language files](../panels/languages.md) to translate the label.

If the value speaks for itself, you may hide the label using `hiddenLabel`. A screen reader still announces it:

```php title="app/Admin/ProductResource.php" preview="Aria Wireless Headphones with no label above it."
TextEntry::make($product->name)->hiddenLabel(),
```

### Placing the label beside the value

By default, the label sits above the value. You may put both on one line using `inlineLabel`:

```php title="app/Admin/ProductResource.php" preview="Price and Stock side by side, with $249.00 and 25 on the same line as their labels."
TextEntry::make($product->price)->money('USD')->inlineLabel(),
TextEntry::make($product->stock)->numeric(0)->inlineLabel(),
```

Inline labels all have the same width, so the values line up. On a narrow page, the label moves back above.

## Explaining a value

By default, an empty value shows a dash. If the gap means something, you may say so using `placeholder`. Here, the order is still waiting to ship:

```php title="app/Admin/OrderResource.php" preview="Shipped at showing Not shipped yet in muted text."
use Halogen\Entries\TextEntry;

TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
```

To add a line of help below the value, use `helperText`:

```php title="app/Admin/ProductResource.php" preview="A stock of 25 with Reordered below 10 units underneath."
TextEntry::make($product->stock)->numeric(0)->helperText('Reordered below 10 units.'),
```

If only some people need the explanation, use `tooltip`. The text appears when someone hovers over the value or focuses it:

```php title="app/Admin/ProductResource.php"
TextEntry::make($product->stock)->numeric(0)->tooltip("Units on the warehouse's shelf"),
```

## Linking a value

You may turn a value into a link using `urlUsing`. Your function receives the record and returns the address:

```php title="app/Admin/CustomerResource.php" preview="An email address, ethan.carter@example.com, shown as a link."
use App\Models\Customer;
use Halogen\Entries\TextEntry;

TextEntry::make($customer->email)
    ->urlUsing(fn (Customer $customer): string => "mailto:{$customer->email}"),
```

If a record has nowhere to link to, return `null`.

The address may be a path in your application or start with `https`, `http`, `mailto` or `tel`. With any other scheme, the value appears without a link. A path inside the panel opens without reloading the page.

To open the link in another tab, add `openUrlInNewTab`:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;

TextEntry::make($product->slug)
    ->label('Store page')
    ->urlUsing(fn (Product $product): string => "https://shop.example.com/products/{$product->slug}")
    ->openUrlInNewTab(),
```

## Adding a button beside a value

You may offer a [record action](../actions/index.md) next to the value it changes. Pass the action's class to `suffixAction`. Here, your team can ship an order right beside its status:

```php title="app/Admin/OrderResource.php" preview="A View page for order 10316 with a truck button beside its amber Pending badge."
use App\Admin\Actions\MarkAsShipped;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;

public function viewHeaderActions(Columns $order): array
{
    return [MarkAsShipped::class];
}

public function infolist(Columns $order): Infolist
{
    return Infolist::make([
        TextEntry::enum($order->status)
            ->badge()
            ->suffixAction(MarkAsShipped::class),
    ]);
}
```

An action with an icon appears as an icon button, and one without appears as a link. It follows the same rules as an action at the top of the page. For example, if the action hides itself on this record, the button disappears.

:::warning
Add the action to the resource's `recordActions` or `viewHeaderActions` as well. If you leave it out, the panel doesn't start and names the action.
:::

If the button should open a page, create it with `UrlAction::make` and pass it to `suffixAction`:

```php title="app/Admin/ProductResource.php" preview="A View page with a button that opens another page beside the name Aria Wireless Headphones."
use App\Models\Product;
use Halogen\Action\UrlAction;
use Halogen\Schema\Icon;

TextEntry::make($product->name)->suffixAction(
    UrlAction::make('Preview')
        ->icon(Icon::ExternalLink)
        ->urlUsing(fn (Product $product): string => "https://shop.example.com/products/{$product->slug}?preview=1")
        ->openUrlInNewTab(),
),
```

### Adding a button to a section

If an action concerns several entries, you may put it beside the heading of their [section](../forms/sections.md) using `headerActions`:

```php title="app/Admin/OrderResource.php" preview="A Shipping section with a Mark as shipped button beside its heading, above Not shipped yet beside Ships to France."
use Halogen\Form\Section;

public function viewHeaderActions(Columns $order): array
{
    return [MarkAsShipped::class];
}

public function infolist(Columns $order): Infolist
{
    return Infolist::make([
        Section::make('Shipping')
            ->headerActions([MarkAsShipped::class])
            ->schema([
                TextEntry::make($order->shipped_at)->dateTime()->placeholder('Not shipped yet'),
                TextEntry::make($order->shipping_country)->label('Ships to'),
            ]),
    ]);
}
```

Pass the classes of the resource's record actions in an array. To open a page from the heading, add a `UrlAction`:

```php title="app/Admin/OrderResource.php" preview="A Customer section with an Open customer button beside its heading, above Ships to France."
use App\Models\Order;

Section::make('Customer')
    ->headerActions([
        UrlAction::make('Open customer')
            ->urlUsing(fn (Order $order): string => "/admin/customers/{$order->customer_id}/edit"),
    ])
    ->schema([TextEntry::make($order->shipping_country)->label('Ships to')]),
```

## Arranging entries in columns

By default, an infolist has up to four columns, as many as keep `14rem` each: one on a phone, two from `28rem`, three from `42rem` and four from `56rem`. A short value, such as a text, an icon, an image or a progress bar, takes one column.

These take the full row, because they may be long:

- [rich text, a list or clamped text](text-entry.md)
- [code and key-value pairs](code-and-key-value-entries.md)
- [repeated records](repeatable-entry.md)
- a [section](../forms/sections.md)

You may set the number of columns using `columns`. Here, three short values share a row:

```php title="app/Admin/ProductResource.php" preview="Name, SKU and Stock side by side in three columns."
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;

Infolist::make([
    TextEntry::make($product->name),
    TextEntry::make($product->sku)->label('SKU'),
    TextEntry::make($product->stock)->numeric(0),
])->columns(3)
```

To let an entry take several columns, use `columnSpan`. In this example, the name takes two and leaves one for the price:

```php title="app/Admin/ProductResource.php" preview="Aria Wireless Headphones across two columns with its price in the third."
Infolist::make([
    TextEntry::make($product->name)->columnSpan(2),
    TextEntry::make($product->price)->money('USD')->columnSpan(1),
])->columns(3)
```

Inside a [grid, a group or a fieldset](../forms/layout.md), every entry takes one column by default. You may give it the whole row using `columnSpanFull`:

```php title="app/Admin/OrderResource.php" preview="Number and Total side by side above Notes across the full width."
use Halogen\Form\Grid;

Grid::make()->schema([
    TextEntry::make($order->number),
    TextEntry::make($order->total)->money('USD'),
    TextEntry::make($order->notes)->columnSpanFull(),
]),
```

### Changing the layout with the width

You may choose different numbers for narrow and wide containers. Pass an array of widths to `columns` and `columnSpan`. Here, the entries stack until the container is 32rem wide:

```php title="app/Admin/ProductResource.php" preview="The name across two columns beside the price, and one above the other in a narrow container."
Infolist::make([
    TextEntry::make($product->name)->columnSpan(['default' => 1, 'lg' => 2]),
    TextEntry::make($product->price)->money('USD')->columnSpan(1),
])->columns(['default' => 1, 'lg' => 3])
```

### Choosing a starting column and order

You may leave a gap before an entry using `columnStart`, which counts the columns from one. This example leaves the first column empty:

```php title="app/Admin/ProductResource.php" preview="Name in the second column and SKU in the third, with a gap before them."
Infolist::make([
    TextEntry::make($product->name)->columnSpan(1)->columnStart(2),
    TextEntry::make($product->sku)->label('SKU')->columnSpan(1),
])->columns(3)
```

To move an entry on screen without moving its code, use `columnOrder`. Negative numbers come before the entries without an order, and positive numbers come after them:

```php title="app/Admin/ProductResource.php" preview="Name appears before SKU, which the code lists first."
TextEntry::make($product->sku)->label('SKU')->columnSpan(1),
TextEntry::make($product->name)->columnSpan(1)->columnOrder(-1),
```

Both methods take a responsive value too.

### Aligning a value

By default, a value starts at the same edge as its label. You may move it to the center or the end of its column using `alignment`:

```php title="app/Admin/OrderResource.php" preview="A total of $378.00 at the right edge below its label at the left."
use Halogen\Schema\Alignment;

TextEntry::make($order->total)->money('USD')->alignment(Alignment::End),
```

## Deciding who sees a value

Some values are only for part of your team. For example, only admins may know what the shop pays its supplier. You may write that rule as an [ability](../users/authorization.md) on the product's policy:

```php title="app/Policies/ProductPolicy.php"
use App\Models\User;

public function viewCost(User $user): bool
{
    return $user->isAdmin();
}
```

Then pass the ability to `visibleFor`. It must be an ability that takes only the user, without a record:

```php title="app/Admin/ProductResource.php"
use Halogen\Entries\TextEntry;

TextEntry::make($product->cost)->money('USD')->visibleFor('viewCost'),
```

The server checks the ability before it sends the page. A user without it receives neither the entry nor its value.

### Checking the record

If the answer depends on the record, use `visibleUsing`. Here, the entry only appears once the order has shipped:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;

TextEntry::make($order->shipped_at)
    ->dateTime()
    ->visibleUsing(fn (Order $order): bool => $order->shipped_at !== null),
```

The function runs on the server, so a hidden value never reaches the browser. The [HTTP API](../ai-and-api/http-api.md) leaves the value out of the record too.

:::warning
Tables and exports don't run this function. To keep a value from a user there as well, use `visibleFor`.
:::

### Hiding a whole section

You may use both methods on a section or another layout. If either check fails, the server leaves out everything inside. Here, the margin gives away the cost, so one section protects them both:

```php title="app/Admin/ProductResource.php" preview="A Purchasing section with a cost of $118.50 and a margin of $130.50."
use App\Models\Product;
use Halogen\Form\Section;

Section::make('Purchasing')
    ->visibleFor('viewCost')
    ->visibleUsing(fn (Product $product): bool => $product->cost !== null)
    ->schema([
        TextEntry::make($product->cost)->money('USD'),
        TextEntry::computed('margin', fn (Product $product): ?string => $product->cost === null
            ? null
            : bcsub($product->price, $product->cost, 2))->money('USD'),
    ]),
```

## Loading a section later

A long page may hold values that few people read. You may load them only when someone scrolls to their section, using `lazy`:

```php title="app/Admin/ProductResource.php" preview="The name Aria Wireless Headphones above a Search engines section with gray bars in place of its entries."
use Halogen\Entries\CodeEntry;
use Halogen\Entries\TextEntry;
use Halogen\Form\Section;
use Halogen\Schema\Language;

TextEntry::make($product->name)->columnSpanFull(),
Section::make('Search engines')
    ->lazy()
    ->collapsible()
    ->schema([
        TextEntry::make($product->keywords)->separator(',')->badge(),
        CodeEntry::make($product->structured_data)->language(Language::Json),
    ]),
```

While the entries load, the section shows gray bars in their place. If a lazy section holds another one, each loads by itself. If you translate the heading with `__()`, name the section yourself, as in `key('search-engines')`.

## Using an entry in a form

You may put an entry between the fields of a [form](../forms/index.md). The form shows it, but doesn't validate or save it. Here, your team sees when the order was placed while they edit its number:

```php title="app/Admin/OrderResource.php" preview="An edit page with an order number of 10263 above Placed, Nov 14, 2026, 9:30 AM."
use Halogen\Eloquent\Columns;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Schema\Operation;

public function form(Columns $order): Form
{
    return Form::make([
        TextInput::make($order->number)->prefix('#')->required(),
        TextEntry::make($order->placed_at)
            ->label('Placed')
            ->dateTime()
            ->hiddenOn(Operation::Create),
    ]);
}
```

The create page has no record to read, so an entry shows its placeholder there. That's why the example leaves the entry out of that page using `hiddenOn`.

If it's shorter to say where the entry belongs, use `visibleOn`:

```php title="app/Admin/OrderResource.php"
TextEntry::make($order->shipped_at)
    ->dateTime()
    ->placeholder('Not shipped yet')
    ->visibleOn(Operation::Edit),
```

You may pass several pages to either method.

If you calculate the value, give the entry a name that no field of the form uses.

A form only takes an entry that shows the record's own value:

- a [text entry](text-entry.md) with a stored or calculated value
- an [icon](icon-entry.md), [image](image-entry.md) or [file entry](file-entry.md), a [color or progress entry](color-and-progress-entries.md) or a [code or key-value entry](code-and-key-value-entries.md) with a stored value

Related records, counts, sums and trends need an infolist. So does an entry with a suffix action or `visibleUsing`. If a form holds one of these, the panel doesn't start.

To hide an entry of a form from some users, call `visibleFor` on the section around it.

## Available methods

| Option | Method | Does |
|---|---|---|
| Label | `label`, `hiddenLabel`, `inlineLabel` | Change, hide or move the label. |
| Empty value | `placeholder` | Say what a missing value means. |
| Help | `helperText`, `tooltip` | Explain the value below it or on hover and focus. |
| Alignment | `alignment` | Place the value at the start, center or end. |
| Link | `urlUsing`, `openUrlInNewTab` | Link the value and open another tab. |
| Button | `suffixAction` | Offer an action or a page after the value. |
| Section buttons | `headerActions` | Put buttons beside a section's heading. |
| Columns | `columns` on the infolist | Set the number of columns. |
| Width | `columnSpan`, `columnSpanFull` | Take several columns or the full row. |
| Position | `columnStart`, `columnOrder` | Set a starting column or the order on screen. |
| Access | `visibleFor` | Require an ability to receive the value. |
| Record | `visibleUsing` | Check the record before sending the value. |
| Pages | `hiddenOn`, `visibleOn` | Leave the entry out of a form's page or keep it to one. |
| Loading | `lazy` on a section | Load the values when the section comes into view. |
