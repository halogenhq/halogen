# Layout

Style a table's rows, choose what a click does, show records as cards and word an empty list.

## Introduction

A table shows a row for each record and a column for each value. If your team needs to know what a list is for, you may give the table a `heading` and a `description`:

```php title="app/Admin/ProductResource.php" preview="A Stock count heading over a line of text and two products with their stock."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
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

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name),
            TextColumn::make($product->stock),
        ])->heading('Stock count')->description('Compare each shelf with these numbers.');
    }
}
```

To size, align or hide a single column, use the methods that [every column](columns.md) has.

## Styling the rows

To help the eye follow a wide row, you may shade every other record using `striped`:

```php title="app/Admin/ProductResource.php" preview="Three products with a shaded row in the middle."
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$striped = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->striped();
```

You may also draw a line between the columns using `columnBorders`:

```php title="app/Admin/ProductResource.php" preview="A line between the Name and Stock columns."
$bordered = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->columnBorders();
```

By default, rows are compact. For taller rows, pass `TableDensity::Comfortable` to `density`:

```php title="app/Admin/ProductResource.php" preview="Two products in taller rows."
use Halogen\Schema\TableDensity;

$roomy = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->density(TableDensity::Comfortable);
```

Your team may change the density for themselves under **Display**.

### Coloring a row

You may tint a row by the state of its record using `recordColorUsing`. This list marks the products that run low:

```php title="app/Admin/ProductResource.php" preview="A red tint behind the product with 25 units left."
use App\Models\Product;
use Halogen\Schema\Color;

$lowStock = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->recordColorUsing(fn (Product $product): ?Color => $product->stock < 30 ? Color::Danger : null);
```

The function runs on the server for each row. To leave a row as it is, return `null`. On a phone and on a [board](board.md), the record's card takes the tint.

Not everyone can tell two colors apart, so show a column that says the same, as the stock does here.

### Placing the row's actions

By default, a row's actions come after its last column. To put them between the checkbox and the first column, pass `RecordActionsPosition::BeforeColumns` to `recordActionsPosition`:

```php title="app/Admin/ProductResource.php" preview="An actions button before each product’s name."
use Halogen\Schema\RecordActionsPosition;

$actionsFirst = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->stock),
])->recordActionsPosition(RecordActionsPosition::BeforeColumns);
```

To put them before the checkbox as well, use `RecordActionsPosition::BeforeCells`. In each position, the actions stay in view while a wide table scrolls sideways.

## Grouping columns under a heading

You may put one heading over several columns using `ColumnGroup`. Place the group among the table's columns:

```php title="app/Admin/OrderResource.php" preview="A Fulfilment heading over two columns, Ships to with each order’s country and Shipped at with 10263’s date and Not yet for the others."
use Halogen\Table\ColumnGroup;
use Halogen\Table\TextColumn;

ColumnGroup::make('Fulfilment', [
    TextColumn::make($order->shipping_country)->label('Ships to'),
    TextColumn::make($order->shipped_at)->dateTime()->placeholder('Not yet'),
]),
```

By default, the heading sits in the center on one line. You may move it with `alignment`. If the heading is longer than its columns, `wrapHeader` lets it take several lines:

```php title="app/Admin/OrderResource.php" preview="A Fulfilment and delivery heading at the start of the Ships to and Shipped at columns."
use Halogen\Schema\Alignment;

ColumnGroup::make('Fulfilment and delivery', [
    TextColumn::make($order->shipping_country)->label('Ships to'),
    TextColumn::make($order->shipped_at)->date()->placeholder('Not yet'),
])->alignment(Alignment::Start)->wrapHeader(),
```

## Letting users arrange the columns

Your team can show, hide, reorder, pin and resize a table's columns under **Display**, once at least one column is [toggleable](columns.md#letting-users-choose-their-columns):

```php title="app/Admin/OrderResource.php" preview="A list of orders with a Display button, whose panel lists Number, Status and Total with a checkbox and a pin each."
use Halogen\Table\TextColumn;

TextColumn::make($order->number),
TextColumn::make($order->status)->toggleable(),
TextColumn::make($order->total)->money('USD')->toggleable(),
```

The browser remembers each user's choices, and **Reset layout** brings yours back. If the table has ten columns or more, the panel also has a search box.

## Choosing what a click does

By default, clicking a row opens the record's edit page. If the user may only view the record, it opens the view page instead.

You may send the user to another address using `recordUrlUsing`. Here, a click opens the product's page in the store:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$toTheStore = Table::make([
    TextColumn::make($product->name),
])->recordUrlUsing(fn (Product $product): ?string => $product->status === ProductStatus::Active ? "/products/{$product->slug}" : null);
```

Return `null` for a record that shouldn't link anywhere. The address may be relative, or start with `http`, `https`, `mailto` or `tel`. A row with any other address isn't a link.

To leave every row without a link, use `withoutRecordUrl`. The row's actions still open the record:

```php title="app/Admin/ProductResource.php"
$withoutLinks = Table::make([
    TextColumn::make($product->name),
])->withoutRecordUrl();
```

### Previewing a record

If your team reads many orders in a row, you may keep them on the list. Pass `RecordClick::Preview` to `recordClick` to open the view page in a modal, under the [title of the record](../resources/labels-and-urls.md#name-individual-records):

```php title="app/Admin/OrderResource.php"
use Halogen\Schema\RecordClick;

$previewed = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->recordClick(RecordClick::Preview);
```

### Selecting a record

If your team mostly picks rows for a [bulk action](../actions/bulk-actions.md), a click anywhere on a row may select it. Pass `RecordClick::Select`:

```php title="app/Admin/OrderResource.php" preview="Two orders, the first one selected, with a Delete button in the header."
$selected = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])->recordClick(RecordClick::Select);
```

The table needs a bulk action for this. Without one, you may make the table `selectable` and [read the selection from a row's action](../actions/bulk-actions.md#reading-the-selection-from-a-row).

### Expanding a row

Some details are only useful for one record at a time. You may put them under the row using `expand`, which takes an [infolist](../infolists/index.md):

```php title="app/Admin/OrderResource.php" preview="A button before each order’s number that shows its delivery note."
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;

$expanded = Table::make([
    TextColumn::make($order->number),
    TextColumn::make($order->total)->money('USD'),
])
    ->expand(Infolist::make([TextEntry::make($order->notes)->label('Delivery note')]))
    ->expandSingle()
    ->recordClick(RecordClick::Expand);
```

A button at the start of each row opens the details, and Halogen only loads them then. In this example, a click on the row opens them too.

To close one row when the user opens another, use `expandSingle`.

### In widgets and relation managers

A [table widget](../widgets/dashboards.md#table-widgets) uses the address that you set here. Without one, its rows open the record's own page, even if a click previews or selects a record on the list.

A [relation manager](../resources/managing-relationships.md) has a table of its own, so set the address on that table. Without one, clicking a row opens the form of its **Edit** button, or else of its **View** button. If the user has neither, a click does nothing.

## Showing records as cards

On a phone, each record becomes a card with its values one above the other. You may [choose which values appear](columns.md#cards) on that card.

If your team needs to compare values across records, you may keep the rows on a phone using `withoutStackedOnMobile`. The table then scrolls sideways:

```php title="app/Admin/ProductResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$rowsOnPhones = Table::make([
    TextColumn::make($product->name),
    TextColumn::make($product->price)->money('USD'),
    TextColumn::make($product->stock),
])->withoutStackedOnMobile();
```

### Laying out a card

To show cards on every screen, place the columns in a `Split`, a `Stack` or a `Panel`. A split puts its parts side by side:

```php title="app/Admin/ProductResource.php" preview="Two product cards, each with the name at the start and the price at the end."
use Halogen\Schema\ContainerSize;
use Halogen\Schema\FontWeight;
use Halogen\Table\Split;

Split::make([
    TextColumn::make($product->name)->weight(FontWeight::Semibold)->grow(),
    TextColumn::make($product->price)->money('USD'),
])->from(ContainerSize::Xs),
```

The `from` method sets how wide a card must be for this. Below that width, the price moves under the name. The name fills the space that the price leaves because its column uses [`grow`](columns.md#fitting-the-available-space).

To put parts one above the other, use a stack. You may align its parts using `alignment`:

```php title="app/Admin/ProductResource.php" preview="Product cards with the SKU under the name and the stock under the price."
use Halogen\Schema\Alignment;
use Halogen\Table\Stack;

Split::make([
    Stack::make([
        TextColumn::make($product->name)->weight(FontWeight::Semibold),
        TextColumn::make($product->sku)->label('SKU'),
    ]),
    Stack::make([
        TextColumn::make($product->price)->money('USD'),
        TextColumn::make($product->stock)->suffix(' units'),
    ])->alignment(Alignment::End),
]),
```

A table of cards has no headings to click. If a column is sortable, the user chooses the order under **Display**.

### Hiding details in a panel

For details that few people need, you may add a `Panel` at the foot of the card. To keep it closed until the user presses **Show details**, use `collapsed`:

```php title="app/Admin/ProductResource.php" preview="A product card with its panel open on the SKU and the stock, over a card with a Show details button."
use Halogen\Table\Panel;

TextColumn::make($product->name)->weight(FontWeight::Semibold),
Panel::make([
    TextColumn::make($product->sku)->label('SKU'),
    TextColumn::make($product->stock)->suffix(' units'),
])->collapsed(),
```

To start with the panel open, use `collapsible` instead. Without either method, the panel is always open and has no button.

### Placing cards side by side

By default, each card takes a whole line. You may fit more on a line using `contentGrid`:

```php title="app/Admin/ProductResource.php" preview="Two product cards beside each other."
$twoAcross = Table::make([
    TextColumn::make($product->name)->weight(FontWeight::Semibold),
    TextColumn::make($product->price)->money('USD'),
])->contentGrid(2);
```

Halogen shows up to this many cards on a line, as long as each has at least `14rem`. To choose the count for each width yourself, pass an array to the same method:

```php title="app/Admin/ProductResource.php" preview="Three product cards beside each other."
$upToThree = Table::make([
    TextColumn::make($product->name)->weight(FontWeight::Semibold),
    TextColumn::make($product->price)->money('USD'),
])->contentGrid(['default' => 1, 'md' => 2, 'xl' => 3]);
```

The widths are those of the list, not the window. The `default` is the count until the list reaches the first width.

## Making a table read-only

You may let some users read a table without changing it. Pass a policy ability to `readOnlyFor`. In this example, only admins may change the catalog:

```php title="app/Policies/ProductPolicy.php"
use App\Models\User;

public function readCatalogOnly(User $user): bool
{
    return ! $user->isAdmin();
}
```

```php title="app/Admin/ProductResource.php"
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$readOnly = Table::make([
    TextColumn::make($product->name)->searchable(),
])->readOnlyFor('readCatalogOnly');
```

For these users, the table has no actions except the one that opens the view page, no checkboxes and no [reordering](reordering.md). [Editable columns](editable-columns.md) still show their values, but nobody can change them. Halogen checks the ability on every request and answers a refused change with a `403`.

:::warning
The ability covers the table, not the record's own pages. If the edit page offers an action, the user may still run it there. Halogen asks only your ability here, not the function that [answers before the policies](../users/authorization.md#answering-before-the-policies).
:::

## Wording an empty table

Before the first product, the resource's list reads "No products yet". Users who may add one see a **New product** button there. In any other table, such as one on a record's page, the words are "No products".

A table without records shows no search, filters or **Display**. They come with the first record. If the list has [tabs](tabs-and-saved-views.md), saved views or a filter for deleted records, those stay, so users can look there.

You may explain what belongs in the list using `emptyStateHeading`, `emptyStateDescription` and `emptyStateIcon`:

```php title="app/Admin/ProductResource.php" preview="An empty product list with a package icon, No products in the catalog and Products show here once an admin adds them."
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

$worded = Table::make([
    TextColumn::make($product->name),
])
    ->emptyStateHeading('No products in the catalog')
    ->emptyStateDescription('Products show here once an admin adds them.')
    ->emptyStateIcon(Icon::PackageOpen);
```

When a search or a filter finds nothing, Halogen keeps the tools, and shows a different message and a button to clear them. A list that opens with [default filters](filters.md#setting-default-values) keeps its tools too, and reads "No products" until someone searches or changes a filter.

### Offering an action

You may offer an action that fills the list using `emptyStateActions`. The action must be one of the list page's header actions:

```php title="app/Admin/ProductResource.php"
use App\Admin\Actions\SyncSupplierCatalog;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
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
        return Form::make([TextInput::make($product->name)->required()]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([TextColumn::make($product->name)])
            ->emptyStateActions(SyncSupplierCatalog::class);
    }

    public function indexHeaderActions(): array
    {
        return [SyncSupplierCatalog::class];
    }
}
```

```php title="app/Admin/Actions/SyncSupplierCatalog.php" preview="An empty product list with a Sync supplier catalog button at the top of the page and another under No products yet."
use App\Models\Product;
use App\Services\SupplierCatalog;
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\NoInput;
use Halogen\Action\ResourceAction;
use Halogen\Schema\Icon;

/** @extends ResourceAction<Product, NoInput> */
final class SyncSupplierCatalog extends ResourceAction
{
    public function __construct(private readonly SupplierCatalog $catalog) {}

    public function ability(): string
    {
        return 'create';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Sync supplier catalog')->icon(Icon::RefreshCw);
    }

    public function handle(): ActionResult
    {
        $synced = $this->catalog->sync();

        return ActionResult::success("{$synced} products synced as drafts.");
    }
}
```

To offer more than one, pass each action to the method.

### Using your own component

You may also draw the empty state with a [component of your own](../customization/custom-components.md).

Pass its name and the values that it receives to `emptyState`:

```php title="app/Admin/ProductResource.php"
$drawn = Table::make([
    TextColumn::make($product->name),
])->emptyState('CatalogEmpty', ['guideUrl' => 'https://help.example.com/catalog']);
```

Register the component in your [asset module](../customization/custom-components.md) under the name `CatalogEmpty`.

## Available methods

You may use these methods on a table. The last rows list the parts of a card.

| Option | Method | Does |
|---|---|---|
| Table text | `heading`, `description` | Add a heading and a line of text above the table. |
| Row style | `striped`, `columnBorders` | Shade every other row or draw lines between columns. |
| Row height | `density` | Start with compact or comfortable rows. |
| Row color | `recordColorUsing` | Tint a row by its record. |
| Actions | `recordActionsPosition` | Put the row's actions before or after the columns. |
| Shared heading | `ColumnGroup` | Put a heading over several columns. |
| Heading style | `alignment`, `wrapHeader` | Align a group's heading or let it wrap. |
| Row link | `recordUrlUsing`, `withoutRecordUrl` | Choose where a row leads. |
| Row click | `recordClick` | Open, preview, select or expand the record. |
| Selection | `selectable` | Show checkboxes for row actions that read the selection. |
| Expansion | `expand`, `expandSingle` | Show details under a row. |
| Phones | `withoutStackedOnMobile` | Keep rows on a phone. |
| Cards | `contentGrid` | Show records as cards and set how many fit on a line. |
| Access | `readOnlyFor` | Remove changes for the users an ability allows. |
| Empty table | `emptyStateHeading`, `emptyStateDescription`, `emptyStateIcon` | Explain what belongs here. |
| First step | `emptyStateActions` | Offer a header action in an empty list. |
| Own component | `emptyState` | Draw the empty state yourself. |
| Side by side | `Split`, `from` | Put parts beside each other from a card width. |
| Stack | `Stack`, `alignment` | Put parts one above the other. |
| Panel | `Panel`, `collapsible`, `collapsed` | Put details on their own surface. |
