# Managing Relationships

List, create, attach and associate related records on the pages of the record that owns them.

## Introduction

A relation manager is a table of related records on the Edit and View pages of their owner. Your team opens a customer and finds that customer's orders below the form. They can add, edit and delete orders there without leaving the page.

If you need something smaller or larger, use another tool:

- To choose one related record in a form, use a [relationship select](../forms/relationship-select.md).
- To edit a few short rows with their owner, use a [repeater](../forms/repeater.md).
- To give each related record its own pages, use a [nested resource](nested-resources.md).

## Creating a relation manager

The `make:halogen-relation-manager` command writes a manager for a relationship. Give it the owner's model and the relationship's name:

```sh
php artisan make:halogen-relation-manager Customer orders
```

The command reads the related table, and fills in the form and the columns. Run your migrations first.

A manager has its own `form` and `table`, which work like those of a resource. The owner's resource lists it by returning it from `relationManagers`, which the command does for you:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use App\Models\Customer;
use App\Models\Order;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Schema\Icon;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Customer, Order> */
class CustomerOrders extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->orders;
    }

    public function icon(): Icon
    {
        return Icon::ShoppingCart;
    }

    public function form(Columns $order): Form
    {
        return Form::make([
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20)->unique(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->prefix('#')->searchable(),
            TextColumn::enum($order->status)
                ->badge(),
            TextColumn::make($order->total)->money('USD'),
            TextColumn::make($order->placed_at)->dateTime()->sortable(),
        ]);
    }
}
```

```php title="app/Admin/CustomerResource.php" preview="The orders of a customer with their number, status, total and date, under a New order button."
use App\Admin\RelationManagers\CustomerOrders;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Customer> */
class CustomerResource extends Resource
{
    public function recordTitle(Columns $customer): Column
    {
        return $customer->name;
    }

    public function form(Columns $customer): Form
    {
        return Form::make([
            TextInput::make($customer->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->searchable(),
        ]);
    }

    public function relationManagers(): array
    {
        return [CustomerOrders::class];
    }
}
```

The `relationship` method receives the columns of the owner and returns one of its relationships. It may be a `HasMany`, `MorphMany`, `BelongsToMany`, `MorphToMany` or `HasManyThrough`. The `@extends` line names the two models for PHPStan and your editor.

By default, the header has a create button, and each row has **Edit** and **Delete**. The forms open over the page. Clicking a row opens the same form as its **Edit** button, or as its **View** button if there's no **Edit**. Without either, it does nothing. An order created here belongs to the customer, so the form needs no customer field.

**View** shows the related record as its own View page does, so an order opens with the [infolist](../infolists/index.md) of the orders' resource. If that resource has no infolist, **View** shows the manager's form with every field read-only. A form that also writes [a join row](#show-the-join-rows-columns) always shows, since the infolist can't hold those fields.

You must also register a resource for the related model in the panel. The manager uses that resource's scope and policy, so your team sees the same orders here as on the Orders list. It doesn't run that resource's lifecycle hooks. It has [its own](#running-code-around-a-write).

### Changing the names and inputs

The names in buttons and messages come from the related resource. So does the check for [stale saves](editing-records.md#stale-saves).

A relationship select in the form may [create and edit its options](../forms/relationship-select.md#creating-a-record-from-the-select), and [choose from a table](../forms/relationship-select.md#choosing-a-record-from-a-table).

### Taking files

The form may take [files](../forms/file-upload.md). The manager keeps and deletes them the way the resource's own form does:

```php title="app/Admin/RelationManagers/SupplierProducts.php" preview="The form of a product under its supplier, with the name Aria Wireless Headphones and a manual, aria-manual.pdf."
use Halogen\Form\FileUpload;

public function form(Columns $product): Form
{
    return Form::make([
        TextInput::make($product->name)->required()->maxLength(255),
        FileUpload::make($product->manual)
            ->disk('public')
            ->directory('manuals')
            ->acceptedFileTypes('application/pdf'),
    ]);
}
```

Put the file field in the related resource's form too, so its files are deleted when someone deletes the record on that resource's own page.

The modals of the manager's own actions take no file. If you need one there, use a nested resource and [show its list on the parent's page](nested-resources.md#list-the-records-in-a-relation-manager).

## Deciding who can use a manager

The manager only appears if the user may list the related records. The page then decides what they can do:

- On Edit, they may use every button that the policy of the related model allows.
- On View, they may look at a record, export, and run your own actions. The built-in buttons that write, such as create, edit, delete and attach, are left out.

The user also needs access to the owner: `update` on the customer for Edit, and `view` for View.

Your own actions show on View because each one checks its own permission. For example, a support agent who may not edit a customer can still open them and mark one of their orders as shipped, if the policy of the order allows it. To keep an action off View, refuse it in its policy.

### Writing from the View page

If your team should also create, edit and delete from View, return `false` from `isReadOnly`:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
public function isReadOnly(): bool
{
    return false;
}
```

If the manager lists a [nested resource](nested-resources.md), call `withoutReadOnly` on it instead. The policy of the related model still decides each write. A user who may only view the customer can then change the orders that the policy allows.

## Changing the title and icon

By default, the title comes from the relationship's name. You may change it using `title`, and add an icon using `icon`:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use Halogen\Schema\Icon;

public function title(): string
{
    return 'Purchases';
}

public function icon(): Icon
{
    return Icon::ShoppingBag;
}
```

## Showing several managers

A single manager appears as a section below the form. Several managers appear as tabs, in the order you add them:

```php title="app/Admin/CustomerResource.php"
use App\Admin\RelationManagers\CustomerItems;
use App\Admin\RelationManagers\CustomerOrders;

public function relationManagers(): array
{
    return [CustomerOrders::class, CustomerItems::class];
}
```

To link to a tab, add its relationship to the address, such as `?relation=orders`.

### Loading a table with the page

A manager loads its table when the user first scrolls to it or opens its tab. To send the orders with the page, return `true` from `isEager`. The page then waits for that query.

You may also leave a manager out of one page using `hiddenOn`. Here, the items only appear on View:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
public function isEager(): bool
{
    return true;
}
```

```php title="app/Admin/RelationManagers/CustomerItems.php"
use Halogen\Schema\Operation;

public function hiddenOn(): array
{
    return [Operation::Edit];
}
```

Managers never appear on Create, because the owner doesn't exist yet.

### Grouping managers in one tab

You may put several managers under one tab using `RelationGroup::make`. It may have an `icon` too:

```php title="app/Admin/CustomerResource.php"
use Halogen\RelationGroup;
use Halogen\Schema\Icon;

public function relationManagers(): array
{
    return [
        RelationGroup::make('Sales', [CustomerOrders::class, CustomerItems::class])->icon(Icon::ShoppingCart),
    ];
}
```

### Placing the form in a tab

If the form is long, your team has to scroll past it to reach the orders. You may make the form the first tab instead by returning `true` from `hasCombinedRelationManagers`:

```php title="app/Admin/CustomerResource.php"
public function hasCombinedRelationManagers(): bool
{
    return true;
}
```

### Counting records on the tab

You may show a count beside the title using `badge`. This example shows no badge for a customer without orders:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use Halogen\Schema\NavigationBadge;
use Illuminate\Database\Eloquent\Model;

public function badge(Model $customer): ?NavigationBadge
{
    $orders = $customer->orders()->count();

    return $orders === 0 ? null : new NavigationBadge((string) $orders);
}
```

Halogen doesn't apply the related resource's scope to this query. If the scope hides some orders from the user, add the same condition to the count. If the query fails, the tab shows no badge and Laravel reports the error.

### Hiding a manager for some owners

To show a manager for only some owners, return a boolean from `isVisible`. It receives the owner:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
public function isVisible(Model $customer): bool
{
    return $customer->deleted_at === null;
}
```

A hidden manager also refuses requests sent to it directly.

## Attaching existing records

In a many-to-many relationship, both records already exist and a join table links them. For example, a supplier sells many products, and a product may come from several suppliers:

```php title="app/Models/Supplier.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Database\Eloquent\Relations\MorphMany;

/**
 * A company that the shop buys stock from.
 *
 * @property string|null $website
 */
final class Supplier extends Model
{
    /** @return BelongsToMany<Product, $this, Supply> */
    public function products(): BelongsToMany
    {
        return $this->belongsToMany(Product::class)->using(Supply::class)->withPivot('preferred', 'lead_time_days');
    }
```

```php title="app/Models/Supply.php"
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

`AttachAction` adds a button above the table, so your team can choose a product to link. `DetachAction` removes one link, and `DetachBulkAction` removes the selected ones:

```php title="app/Admin/RelationManagers/SupplierProducts.php" preview="The Attach dialog over the products of a supplier, with a select to choose a product."
use App\Models\Product;
use App\Models\Supplier;
use Halogen\Action\AttachAction;
use Halogen\Action\DetachAction;
use Halogen\Action\DetachBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Supplier, Product> */
class SupplierProducts extends RelationManager
{
    public function relationship(Columns $supplier): Relation
    {
        return $supplier->products;
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextColumn::make($product->stock)->numeric(0),
        ])->recordActions([DetachAction::make()])->toolbarActions([DetachBulkAction::make()]);
    }

    public function headerActions(Columns $product): array
    {
        return [AttachAction::make()];
    }
}
```

The select shows each product by its `recordTitle`, so you need one to attach records. A manager without one uses the title of the related resource.

Detaching asks for confirmation. It removes the link and keeps the product. To attach or detach a product, the user needs permission to update it.

The same actions work with a polymorphic join table, where each link also holds the owner's type.

### Searching other columns

By default, the select searches the record's title and loads its options as the user types. You may choose other columns using `searchColumns`, and load the first options when the dialog opens using `preload`:

```php title="app/Admin/RelationManagers/SupplierProducts.php"
public function headerActions(Columns $product): array
{
    return [AttachAction::make()->preload()->searchColumns($product->sku, $product->name)];
}
```

### Limiting the choices

You may narrow the options using `queryUsing`. The server checks this too, so nobody can attach a record that the query doesn't find:

```php title="app/Admin/RelationManagers/SupplierProducts.php"
use App\Enums\ProductStatus;
use Illuminate\Database\Eloquent\Builder;

public function headerActions(Columns $product): array
{
    return [
        AttachAction::make()->queryUsing(
            fn (Builder $products): Builder => $products->where('status', ProductStatus::Active),
        ),
    ];
}
```

### Choosing from a table

If a name isn't enough to choose the right product, you may show the related resource's table in the dialog using `pickFromTable`. Your team can then search, sort and filter it. A table needs more room, so make the dialog wider using `modalWidth`:

```php title="app/Admin/RelationManagers/SupplierProducts.php"
use Halogen\Schema\Width;

public function headerActions(Columns $product): array
{
    return [AttachAction::make()->pickFromTable()->modalWidth(Width::FourXl)];
}
```

### Attaching a record twice

The select leaves out records that are already attached, so your team links a record once.

Sometimes two links to one record mean something of their own, such as two deliveries of one product. Give the join table an `id`, a model and a resource, and [create a relation manager](#creating-a-relation-manager) over the owner's one-to-many relationship to that model. Each link is then a record that your team creates, edits and deletes by itself.

### Storing details about the link

A join table may hold more than two keys. In this store, each link also has the supplier's lead time and whether the store orders from it first.

You may ask for those values when your team attaches a product, using `joinRowForm`. The relationship must name its pivot model with `using`. Take that model's columns from `new Columns`, in the form and in the table. The edit action lets your team change them later:

```php title="app/Admin/RelationManagers/SupplierProducts.php" preview="The Attach dialog with a product select, a Preferred toggle and a lead time in days."
use App\Models\Supply;
use Halogen\Action\EditAction;
use Halogen\Form\Toggle;
use Halogen\Table\IconColumn;

public function form(Columns $product): Form
{
    return Form::make([
        TextInput::make($product->name)->required()->maxLength(255),
    ]);
}

public function joinRowForm(): Form
{
    $supply = new Columns(Supply::class);

    return Form::make([
        Toggle::make($supply->preferred),
        TextInput::make($supply->lead_time_days)->nullable()->minValue(0)->suffix('days'),
    ]);
}

public function table(Columns $product): Table
{
    $supply = new Columns(Supply::class);

    return Table::make([
        TextColumn::make($product->name)->searchable(),
        IconColumn::boolean($supply->preferred),
        TextColumn::make($supply->lead_time_days)->suffix(' days'),
    ])->recordActions([EditAction::make(), DetachAction::make()])->toolbarActions([]);
}

public function headerActions(Columns $product): array
{
    return [AttachAction::make()];
}
```

The same fields appear in the edit form, below those of the product. Both parts are saved together, and the [check for stale saves](editing-records.md#stale-saves) covers both.

There are a few limits:

- The header needs the attach action, since that's where the values are first asked for.
- The product's own form can't have a field named `join_row`.
- Your team can't sort or search the table by a column of the link.
- The link's form can't have file uploads, rich text, repeaters or builders.

If each pair may exist only once, add a unique index to the join table.

## Associating existing records

In a one-to-many relationship, the related record holds the owner's key. `AssociateAction` lets your team give an existing record to this owner. In this example, an order moves to the teammate who took it by phone:

```php title="app/Admin/RelationManagers/TeammatePhoneOrders.php"
use App\Models\Order;
use App\Models\Teammate;
use Halogen\Action\AssociateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\DissociateBulkAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Teammate, Order> */
final class TeammatePhoneOrders extends RelationManager
{
    public function relationship(Columns $teammate): Relation
    {
        return $teammate->phoneOrders;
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
            TextColumn::make($order->total)->money('USD'),
        ])->recordActions([DissociateAction::make()])->toolbarActions([DissociateBulkAction::make()]);
    }

    public function headerActions(Columns $order): array
    {
        return [AssociateAction::make()];
    }
}
```

```php title="app/Models/Teammate.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\HasMany;

/** A member of the team, with the orders they took by phone. */
final class Teammate extends Model
{
    protected $table = 'users';

    /** @return HasMany<Order, $this> */
    public function phoneOrders(): HasMany
    {
        return $this->hasMany(Order::class, 'user_id');
    }
}
```

`DissociateAction` and `DissociateBulkAction` clear the key and keep the order, so the column must accept null. To keep some records with their owner, [show the action on the others only](../actions/built-in-actions.md#showing-it-on-some-records).

The dialog has the same options as the attach dialog.

Your team needs permission to update each record they associate or dissociate. If the form of the related resource has a field for the owner's key, they must be allowed to change that field too.

### Associating through a polymorphic relationship

A polymorphic relationship stores the owner's type beside its key. For example, a note may belong to a supplier or to another kind of record:

```php title="app/Models/Note.php"
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\MorphTo;

/** A note of the team's, on a supplier, or on nothing until someone files it. */
final class Note extends Model
{
    /** @return MorphTo<Model, $this> */
    public function notable(): MorphTo
    {
        return $this->morphTo();
    }
}
```

```php title="app/Models/Supplier.php"
use Illuminate\Database\Eloquent\Relations\MorphMany;

/** @return MorphMany<Note, $this> */
public function notes(): MorphMany
{
    return $this->morphMany(Note::class, 'notable');
}
```

The same actions write both columns, and dissociating clears both. Halogen reads the two columns from the relationship:

```php title="app/Admin/RelationManagers/SupplierNotes.php"
use App\Models\Note;
use App\Models\Supplier;
use Halogen\Action\AssociateAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DissociateAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Textarea;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Supplier, Note> */
final class SupplierNotes extends RelationManager
{
    public function relationship(Columns $supplier): Relation
    {
        return $supplier->notes;
    }

    public function form(Columns $note): Form
    {
        return Form::make([
            Textarea::make($note->body)->required()->maxLength(2000),
        ]);
    }

    public function table(Columns $note): Table
    {
        return Table::make([
            TextColumn::make($note->body)->limit(80)->searchable(),
            TextColumn::make($note->created_at)->dateTime()->sortable(),
        ])->recordActions([EditAction::make(), DissociateAction::make()])->toolbarActions([]);
    }

    public function headerActions(Columns $note): array
    {
        return [CreateAction::make(), AssociateAction::make()];
    }
}
```

## Listing records through another relationship

A customer has no direct link to the items they bought, because the items belong to orders. A `HasManyThrough` relationship reaches them, and a manager can list them:

```php title="app/Admin/RelationManagers/CustomerItems.php" preview="Everything a customer bought, with the product, the order, the quantity and the price."
use App\Models\Customer;
use App\Models\OrderItem;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Customer, OrderItem> */
class CustomerItems extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->items;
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
            TextColumn::relationship($item->product->name)->label('Product')->searchable(),
            TextColumn::relationship($item->order->number)->label('Order')->prefix('#'),
            TextColumn::make($item->quantity)->numeric(0),
            TextColumn::make($item->unit_price)->money('USD'),
        ])->recordActions([ViewAction::make()])->toolbarActions([]);
    }
}
```

This manager has no create button by default, because Halogen can't tell which order should receive the item.

To offer one, ask for the order in the form. Then add `CreateAction` and write the item yourself in `createRecord`:

```php title="app/Admin/RelationManagers/CustomerItems.php"
use Halogen\Action\CreateAction;
use Halogen\Form\Select;
use Illuminate\Database\Eloquent\Model;

public function form(Columns $item): Form
{
    return Form::make([
        Select::relationship($item->order->number)->required(),
        Select::relationship($item->product->name)->required(),
        TextInput::make($item->quantity)->required()->minValue(1),
        TextInput::make($item->unit_price)->required(),
    ]);
}

public function headerActions(Columns $item): array
{
    return [CreateAction::make()];
}

#[\Override]
public function createRecord(Model $item, array $inputs): OrderItem
{
    $item->saveOrFail();

    return $item;
}
```

You may also replace the write of one button using `createUsing` on the create action.

## Choosing the buttons

You may choose a manager's buttons in three places:

- `headerActions` sets the buttons above the table.
- `recordActions`, on the table, sets the buttons on each row.
- `toolbarActions`, on the table, sets the buttons for selected rows. By default, your team can delete them. Pass an empty list to remove the button.

Your list replaces the default buttons, so name each one you want to keep. This manager adds **Mark as shipped** before **Edit** and **Delete**:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use App\Admin\Actions\MarkAsShipped;
use App\Models\Customer;
use App\Models\Order;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends RelationManager<Customer, Order> */
final class CustomerOrders extends RelationManager
{
    public function relationship(Columns $customer): Relation
    {
        return $customer->orders;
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
        ])->recordActions([MarkAsShipped::class, EditAction::make(), DeleteAction::make()]);
    }
}
```

The action asks the policy of the related model, as it does on the order's own list. An action that [makes a file](../actions/results-and-undo.md#kept-files) works here too.

### Linking a row to its page

If the related records have pages of their own, you may send a click on a row there. Use `recordUrlUsing` on the manager's table, as [on a list](../tables/layout.md#choosing-what-a-click-does).

### Opening the form in a slide-over

The create, edit, attach and associate dialogs open in the middle of the page. You may open one from the side using `slideOver`, and set its width using `modalWidth`:

```php title="app/Admin/RelationManagers/CustomerOrders.php" preview="The form to create an order, in a panel at the side of the page."
use Halogen\Action\CreateAction;
use Halogen\Schema\Width;

public function headerActions(Columns $order): array
{
    return [CreateAction::make()->slideOver()->modalWidth(Width::Lg)];
}
```

### Exporting and importing

A manager has its own `export` and `import`. A file then only has this owner's records. See [exporting](exporting.md) and [importing](importing.md) for their options.

The default header includes the two buttons. If you set `headerActions`, they come after your own actions. List `ExportAction::make()` and `ImportAction::make()` to give them another place.

## Running code around a write

A manager has the same [lifecycle hooks](lifecycle-hooks.md) as a resource. They only run for writes made here. For example, you may record who added an order:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use Illuminate\Support\Facades\Auth;

#[\Override]
public function mutateBeforeCreate(array $attributes): array
{
    $attributes['user_id'] = Auth::id();

    return $attributes;
}
```

You may also replace a write. The update goes through `saveRecord`, and the delete through `deleteRecord`. To change the message after a write, use `createdNotification` and `savedNotification`.

The hooks around a write run in its transaction. If one throws an exception, Halogen saves nothing.

### Adding validation rules

Rules on a field work as usual. If a rule depends on the user or the record, pass a function to `rules`:

```php title="app/Admin/RelationManagers/CustomerOrders.php"
use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

public function form(Columns $order): Form
{
    return Form::make([
        TextInput::make($order->number)->required()->maxLength(20)->notOneOf('TEST'),
        TextInput::make($order->total)->prefix('$')->required()->rules([
            function (string $attribute, mixed $value, Closure $fail): void {
                if ($value > 1000 && Auth::user()?->isAdmin() !== true) {
                    $fail('Only an admin may add an order over $1,000.');
                }
            },
        ]),
    ]);
}
```

### Locking a record's form

You may stop your team from editing some records using `formLocked` on the related resource. Return the reason, which appears above the form. A locked record can't be associated or dissociated either:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use Illuminate\Database\Eloquent\Model;

public function formLocked(Model $order): ?string
{
    return $order->status === OrderStatus::Delivered
        ? "This order was delivered, so it can't change."
        : null;
}
```

## Available methods

These methods build a relation manager and place it on its owner's pages.

| Option | Method | Does |
|---|---|---|
| Relationship | `relationship` | Choose the related records. |
| Registration | `relationManagers` | Add managers in the order of their tabs. |
| Fields and columns | `form`, `table` | Build the manager's form and table. |
| Tab | `title`, `icon` | Change the title and icon. |
| Count | `badge` | Show a badge beside the title. |
| Visibility | `isVisible`, `hiddenOn` | Hide the manager for some owners or on one page. |
| View page | `isReadOnly`, `withoutReadOnly` | Let your team create, edit and delete from the owner's View page. |
| Loading | `isEager` | Send the table with the page. |
| Group | `RelationGroup` | Place several managers in one tab. |
| Form tab | `hasCombinedRelationManagers` | Make the form the first tab. |
| Record title | `recordTitle` | Name a related record in selects and messages. |
| Buttons | `headerActions`, `recordActions`, `toolbarActions` | Choose the buttons in each place. |
| Attach | `AttachAction`, `DetachAction`, `DetachBulkAction` | Add and remove many-to-many links. |
| Associate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | Set and clear the owner's key. |
| Owner's key | Read from the relationship | Name the columns that associating writes. |
| Choices | `preload`, `searchColumns`, `queryUsing`, `pickFromTable` | Change how your team finds a record. |
| Dialog | `slideOver`, `modalWidth` | Change the dialog's position and width. |
| Link form | `joinRowForm` | Edit the columns of the join table. |
| Link columns | `new Columns` | Show the columns of the join table. |
| Create | `createUsing`, `createRecord` | Replace the write that creates a record. |
| Save and delete | `saveRecord`, `deleteRecord` | Replace the write that updates or deletes a record. |
| Messages | `createdNotification`, `savedNotification` | Change the message after a write. |
| Files | `export`, `import` | Export and import this owner's records. |
| Rules | `rules` | Add validation that depends on the user or the record. |
| Lock | `formLocked` | Make a record read-only with a reason. |
