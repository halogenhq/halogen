# Hidden

Carry a value through a form without showing a control, or let the server set it when creating the record.

## Introduction

A hidden field holds a value without showing an input. In this example, customers collect the orders that the shop takes at the counter. Each order starts with that shipping method, which you set using `default`:

```php title="app/Admin/OrderResource.php"
use App\Enums\ShippingMethod;
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Hidden;
use Halogen\Resource;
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
            Hidden::make($order->shipping_method)->default(ShippingMethod::Pickup),
        ]);
    }

    public function table(Columns $order): Table
    {
        return Table::make([
            TextColumn::make($order->number),
        ]);
    }
}
```

If a request leaves out the field when it creates an order, Halogen uses the default. On the edit page, the field holds the shipping method of the order.

:::warning
The browser sends a hidden field like any other, so the user may change its value. If only some users may change it, use [field authorization](../users/authorization.md). If nobody may, [set the value on the server](#setting-a-value-on-the-server).
:::

## Keeping a value for another field

Sometimes another field fills in the value. For example, a [file upload](file-upload.md#keeping-file-names) may keep the original name of a file in a second column. That column needs a field in the form, and your team doesn't need to see it:

```php title="app/Admin/ProductResource.php"
use Halogen\Form\FileUpload;
use Halogen\Form\Hidden;

FileUpload::make($product->manual)
    ->acceptedFileTypes('application/pdf')
    ->storeFileNamesIn($product->manual_name),
Hidden::make($product->manual_name),
```

## Setting a value on the server

Suppose you want to record who took an order by phone. You don't need a field for this. Set the value in your resource's `mutateBeforeCreate` method:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

#[\Override]
public function mutateBeforeCreate(array $attributes): array
{
    return [...$attributes, 'user_id' => Auth::id()];
}
```

The value isn't part of the page, so nobody can change it. An edit doesn't change it either. You may read more about [preparing a new record](../resources/lifecycle-hooks.md).

## Calculating a default

If you only need a starting value, you may calculate a [default](fields.md#setting-a-default) using `defaultUsing`. In this example, the notes of a phone order start with the name of the person who takes the call:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Hidden;
use Illuminate\Support\Facades\Auth;

Hidden::make($order->notes)->defaultUsing(fn (): string => 'Taken by '.Auth::user()?->name),
```

## Available methods

A hidden field also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Field | `Hidden::make` | Carry a column's value without showing an input. |
| Suggested value | `default`, `defaultUsing` | Start with a fixed or calculated value on creation. |
