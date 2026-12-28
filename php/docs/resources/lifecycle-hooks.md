# Lifecycle Hooks

Change form values, stop a write or replace the way a resource creates, saves and deletes records.

## Introduction

A lifecycle hook runs your code before or after Halogen changes a record. For example, your team may delete customers, but not while a customer still has orders to ship.

The `beforeDelete` hook can check this. If you throw an exception, Halogen stops before it deletes the customer:

```php title="app/Admin/CustomerResource.php"
use App\Enums\OrderStatus;
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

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
            TextInput::make($customer->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
        ]);
    }

    #[\Override]
    public function beforeDelete(Model $customer): void
    {
        $open = $customer->orders()->whereIn('status', [OrderStatus::Pending, OrderStatus::Processing])->count();
        if ($open > 0) {
            throw new ConflictHttpException("{$customer->name} has {$open} orders to ship. Ship or cancel them first.");
        }
    }
}
```

The [policy](../users/policies.md) decides who may delete a customer at all. The hook then decides whether this customer can go. It runs whether a delete [moves the customer to the trash](deleting-records.md) or removes them for good. A `409` keeps the user on the page and shows them your message.

Put `#[\Override]` above each hook, as the examples here do. If you misspell its name, PHP stops with an error. Without it, Halogen never runs the method and nothing tells you.

## Changing the values a form shows

You may change the values that a form starts with using the `mutateBeforeFill` hook. For example, if an order has shipped but has no shipping time, you may suggest the time the customer placed it:

```php title="app/Admin/OrderResource.php" preview="Order 10263 with the time it was placed filled in under Shipped at."
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextInput::make($order->number)->required()->maxLength(20),
            DateTimePicker::make($order->shipped_at),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    #[\Override]
    public function mutateBeforeFill(Model $order, array $attributes): array
    {
        if (in_array($order->status, [OrderStatus::Shipped, OrderStatus::Delivered], true)) {
            $attributes['shipped_at'] ??= $order->placed_at;
        }

        return $attributes;
    }
}
```

The user can correct the suggestion before saving. Nothing is written until they save.

## Changing validated values

To change what Halogen writes, use `mutateBeforeCreate` when creating a record and `mutateBeforeSave` when editing one. Both run after validation.

For example, someone marks an order as shipped but leaves the shipping time blank. You may fill in the current time for them. Your method receives the values by column, and returns those to write:

```php title="app/Admin/OrderResource.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextInput::make($order->number)->required()->maxLength(20),
            Select::relationship($order->customer->name)->searchable()->required(),
            TextInput::make($order->total)->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
            ToggleButtons::enum($order->status),
            DateTimePicker::make($order->shipped_at),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    #[\Override]
    public function mutateBeforeCreate(array $attributes): array
    {
        return $this->stampShipment($attributes);
    }

    #[\Override]
    public function mutateBeforeSave(Model $order, array $attributes): array
    {
        return $this->stampShipment($attributes);
    }

    /**
     * @param  array<string, mixed>  $attributes
     * @return array<string, mixed>
     */
    private function stampShipment(array $attributes): array
    {
        $isShipped = ($attributes['status'] ?? null) === OrderStatus::Shipped->value;
        if ($isShipped && array_key_exists('shipped_at', $attributes)) {
            $attributes['shipped_at'] ??= now();
        }

        return $attributes;
    }
}
```

An empty value is `null`. If the form has no value for a field, the array has no key for it, and the example leaves the order alone.

### Reading extra input

Sometimes a form asks for something that you don't store, such as whether to email the customer a confirmation. This is called [extra input](../forms/fields.md).

Declare it with the `input` method of the columns. Once the record is saved, the `onInputs` hook receives the values by name. It runs after `afterCreate` and `afterSave`, so ask the order whether it was just created. The methods that [replace a write](#replacing-writes) receive the same values:

```php title="app/Admin/OrderResource.php"
use App\Mail\OrderConfirmation;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Resource;
use Halogen\Schema\Operation;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Mail;
use SensitiveParameter;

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
            TextInput::make($order->number)->prefix('#')->required()->maxLength(20),
            Select::relationship($order->customer->name)->searchable()->required(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
            Toggle::make($order->input('send_confirmation'))
                ->label('Email the customer a confirmation')
                ->default(true)
                ->visibleOn(Operation::Create),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    #[\Override]
    public function onInputs(Model $order, #[SensitiveParameter] array $inputs): void
    {
        if ($order->wasRecentlyCreated && ($inputs['send_confirmation'] ?? false)) {
            Mail::to($order->customer)->queue((new OrderConfirmation($order))->afterCommit());
        }
    }
}
```

If you only need to supply a value when creating the record, add it in `mutateBeforeCreate`. Here Halogen records the ID of the user entering the order:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

#[\Override]
public function mutateBeforeCreate(array $attributes): array
{
    return [...$attributes, 'user_id' => Auth::id()];
}
```

## Running checks before a write

Suppose the store publishes its category menu in the background. While it does, your team shouldn't change the categories. You may write the check once and share it across several hooks:

```php title="app/Admin/CategoryResource.php"
use Illuminate\Support\Facades\Cache;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

private function checkMenu(): void
{
    if (Cache::has('storefront.publishing')) {
        throw new ConflictHttpException('Wait for the menu to finish publishing.');
    }
}
```

`beforeCreate` runs before a record is created, and `beforeSave` before it's updated. `beforeSave` receives the record with its changes, before Halogen saves them. Its `getOriginal` method returns the stored values.

For a [reorderable table](../tables/reordering.md), `beforeReorder` receives the categories in the requested order, before Halogen writes their positions. Here the two hooks wait for the menu:

```php title="app/Admin/CategoryResource.php"
use Illuminate\Database\Eloquent\Model;

#[\Override]
public function beforeCreate(Model $category): void
{
    $this->checkMenu();
}

#[\Override]
public function beforeSave(Model $category): void
{
    $this->checkMenu();
}
```

## Working with the saved record

`afterCreate` and `afterSave` receive the saved record. Its related records, such as the items of a [repeater](../forms/repeater.md), are stored by then, so you may add them up here. After a reorder, `afterReorder` receives the categories with their saved positions.

An after hook runs before the transaction commits. If you send mail, dispatch a job or call another service, use `DB::afterCommit` to wait until the change is certain. For example, you may clear the cached menu:

```php title="app/Admin/CategoryResource.php"
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;

private function refreshMenu(): void
{
    DB::afterCommit(fn () => Cache::forget('storefront.menu'));
}
```

Then call this function from each hook:

```php title="app/Admin/CategoryResource.php"
use Illuminate\Database\Eloquent\Model;

#[\Override]
public function afterCreate(Model $category): void
{
    $this->refreshMenu();
}

#[\Override]
public function afterSave(Model $category): void
{
    $this->refreshMenu();
}
```

### After deletion

The `afterDelete` hook receives the deleted record. For example, you may clear the cached catalog when an admin removes a product:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Support\Facades\Cache;
use Illuminate\Support\Facades\DB;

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
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->sortable()->searchable(),
        ]);
    }

    #[\Override]
    public function afterDelete(Model $product): void
    {
        DB::afterCommit(fn () => Cache::forget('storefront.catalog'));
    }
}
```

## Rolling back a failed write

When the user submits a form, Halogen works in this order:

1. It checks permission. For an update, it also checks the [form lock](editing-records.md#locking-the-form).
2. It validates the fields. For an update, it then checks the [submitted version](#stale-saves).
3. It calls the hook that changes the validated values.
4. It runs the before hook, writes the record and saves its related values. A record that this one belongs to is saved first.
5. It runs the after hook, then `onInputs` if the form has extra input.

After the transaction, Halogen dispatches [`RecordCreated`, `RecordUpdated` or `RecordDeleted`](../reference/events.md). An edit that changes nothing dispatches no event.

An exception stops the operation. The hooks and the write share a transaction, so even an exception in an after hook undoes the write.

## Replacing a write

If changing a few values isn't enough, you may write to the database yourself. Halogen still checks permission, validates the form, runs the hooks around your write and records the change.

### Creating a record

The `createRecord` method replaces the insert. It receives the order with the form's values, before it's saved, and the form's [extra input](#reading-extra-input) by name. Return the record you created so Halogen can open its page. In this example, the store assigns the next order number on the server:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\DateTimePicker;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            Select::relationship($order->customer->name)->required(),
            TextInput::make($order->total)->prefix('$')->required()->minValue(0),
            TextInput::make($order->shipping_country)->required()->maxLength(100),
            DateTimePicker::make($order->placed_at)->required(),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number)->searchable(),
        ]);
    }

    /** An order entered by the team takes the next number, as the store's own orders do. */
    #[\Override]
    public function createRecord(Model $order, array $inputs): Model
    {
        $last = Order::query()->latest('id')->first();
        $order->number = (string) ((int) ($last->number ?? 10_000) + 1);
        $order->saveOrFail();

        return $order;
    }
}
```

:::warning
Two people who place orders at the same time can read the same last number. If this can happen in your store, take the number from a database sequence or a locked counter, and add a unique index.
:::

### Updating a record

The `saveRecord` method replaces the update. Here the form only edits a tag's name, and the store updates the slug when the name changes:

```php title="app/Admin/TagResource.php"
use Illuminate\Support\Str;

#[\Override]
public function saveRecord(Model $tag, array $inputs): void
{
    if ($tag->isDirty('name')) {
        $tag->slug = Str::slug($tag->name);
    }

    $tag->saveOrFail();
}
```

The method receives the tag with the form's values, before they're saved, and the extra input. Save the tag, or throw an exception if you can't.

### Deleting a record

The `deleteRecord` method replaces the delete. For example, your orders may have to keep pointing to the customer's row. Instead of deleting it, the store may erase the customer's personal data:

```php title="app/Admin/CustomerResource.php"
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;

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
            TextInput::make($customer->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
        ]);
    }

    #[\Override]
    public function deleteRecord(Model $customer): bool
    {
        return $customer->forceFill([
            'name' => 'Erased customer',
            'email' => "erased-{$customer->id}@shop.invalid",
            'phone' => null,
        ])->save();
    }
}
```

Return `false` to refuse the deletion. Even on a resource with soft deletes, the customer stays out of the trash unless your code sets the deletion time.

### Changing one action

You may also replace the write of a single button. In a [relation manager](managing-relationships.md), use `CreateAction::createUsing` for the create button and `EditAction::saveUsing` for the Edit modal. The function takes what `createRecord` or `saveRecord` takes, the extra input included.

Here the manager makes a slug when your team adds a tag to a product. Renaming the tag from the product keeps its slug:

```php title="app/Admin/RelationManagers/ProductTags.php"
use App\Models\Product;
use App\Models\Tag;
use Halogen\Action\AttachAction;
use Halogen\Action\CreateAction;
use Halogen\Action\DetachAction;
use Halogen\Action\EditAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\RelationManager;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Support\Str;

/** @extends RelationManager<Product, Tag> */
class ProductTags extends RelationManager
{
    public function relationship(Columns $product): Relation
    {
        return $product->tags;
    }

    public function recordTitle(Columns $tag): Column
    {
        return $tag->name;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([TextInput::make($tag->name)->required()]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)])
            ->recordActions([
                EditAction::make()->saveUsing(fn (Tag $tag) => $tag->saveOrFail()),
                DetachAction::make(),
            ])
            ->toolbarActions([]);
    }

    public function headerActions(Columns $tag): array
    {
        return [
            CreateAction::make()->createUsing(function (Tag $tag): Tag {
                $tag->slug = Str::slug($tag->name);
                $tag->saveOrFail();

                return $tag;
            }),
            AttachAction::make(),
        ];
    }
}
```

Replacing the Edit button's save also works on a [simple resource](listing-records.md#simple-resources). If Edit opens a separate page, use `saveRecord` on the resource instead.

For the Delete button of a record, use `DeleteAction::deleteUsing`. A record may have this button on its row and in the header of its pages. Here both erase the customer's contact details. Deleting a selection still removes the customers:

```php title="app/Admin/CustomerResource.php"
use App\Models\Customer;
use Halogen\Action\ActionGroup;
use Halogen\Action\DeleteAction;
use Halogen\Action\EditAction;
use Halogen\Action\ViewAction;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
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
            TextInput::make($customer->name)->required()->maxLength(255),
        ]);
    }

    public function table(Columns $customer): Table
    {
        return Table::make([
            TextColumn::make($customer->name)->sortable()->searchable(),
        ])->recordActions([
            ActionGroup::make([
                EditAction::make(),
                DeleteAction::make()->deleteUsing($this->erase(...)),
            ]),
        ]);
    }

    public function editHeaderActions(Columns $customer): array
    {
        return [
            ViewAction::make(),
            DeleteAction::make()->deleteUsing($this->erase(...)),
        ];
    }

    private function erase(Customer $customer): bool
    {
        return $customer->forceFill([
            'name' => 'Erased customer',
            'email' => "erased-{$customer->id}@shop.invalid",
            'phone' => null,
        ])->save();
    }
}
```

All of a record's Delete buttons send the same request, so they must all delete in the same way. Otherwise, the panel shows an error while `APP_DEBUG` is on, and its test fails. Remember the Edit page: its header has a Delete button until you declare `editHeaderActions`.

Give each button the same method, as in `$this->erase(...)`. Two closures that you write out are never the same, even with the same code. If no button should delete the usual way, use `deleteRecord` on the resource.

## Checking for concurrent edits

If two people edit the same record, Halogen notices before it runs the save hooks. See [handling conflicting edits](editing-records.md#stale-saves) to use a save counter, check an action's version and test what happens to the second save.

## Available methods

Choose the hook for the operation and the values you need.

| Option | Method | Does |
|---|---|---|
| Fill | `mutateBeforeFill` | Change the starting values without saving them. |
| Validated input | `mutateBeforeCreate`, `mutateBeforeSave` | Change the values before a write. |
| Values | The array of values | Read and change submitted fields. |
| Extra input | `input`, `onInputs` | Read form values outside the model. |
| Hidden value | `mutateBeforeCreate` | Supply a value on creation. |
| Create | `beforeCreate`, `afterCreate` | Check creation or use the created record. |
| Save | `beforeSave`, `afterSave` | Work with the stored or saved record. |
| Delete | `beforeDelete`, `afterDelete` | Run before or after deletion. |
| Order | `beforeReorder`, `afterReorder` | Check the requested order or read saved positions. |

| Commit | `DB::afterCommit` | Wait for a successful commit. |
| Resource | `createRecord`, `saveRecord`, `deleteRecord` | Replace a model operation. |
| One action | `createUsing`, `saveUsing`, `deleteUsing` | Replace a manager's creation, a modal save or what the Delete buttons do. |
