# Checkbox

Let your team answer yes or no with a checkbox, or confirm a statement.

## Introduction

A checkbox lets your team answer yes or no. You may add one by passing a boolean column to `Checkbox::make`:

```php title="app/Admin/OrderResource.php" preview="A checked Gift wrap checkbox with a line about the packing slip under its label."
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Checkbox;
use Halogen\Form\Form;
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
            Checkbox::make($order->gift_wrap)->helperText('Ships without its prices on the packing slip.'),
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

A checked box saves `true`, and an unchecked box saves `false`.

A checkbox suits a form that your team saves with a button. If the change is saved at once, use a [toggle](toggle.md). To offer several options, use a [checkbox list](checkbox-list.md). For a boolean column, `make:halogen-resource` writes a checkbox.

Like every field, a checkbox also has methods such as `label` and `helperText`. You may read about them on the [fields page](fields.md).

## Checking the box in advance

By default, the box starts unchecked on the create page. You may start with it checked using the `default` method:

```php title="app/Admin/OrderResource.php" preview="A checked Gift wrap checkbox."
use Halogen\Form\Checkbox;

Checkbox::make($order->gift_wrap)->default(true),
```

If the answer depends on who is creating the record, pass a function to `defaultUsing`. In this example, the box starts checked for an admin:

```php title="app/Admin/OrderResource.php"
use Illuminate\Support\Facades\Auth;

// The owner enters the gift orders that come by phone.
Checkbox::make($order->gift_wrap)->defaultUsing(fn (): bool => Auth::user()?->isAdmin() ?? false),
```

A default never changes a record that already exists.

## Requiring the box to be checked

Sometimes nobody should submit a form without agreeing to a statement. You may require this using the `accepted` method. In this example, an action asks about the refund before it cancels an order:

```php title="app/Admin/Actions/CancelOrder.php"
use Halogen\Form\Checkbox;

Checkbox::make($order->input('refunded'))->label("The customer's payment is refunded")->accepted(),
```

The server checks the answer when someone submits the form. If the box isn't checked, an error appears below it.

:::warning
The `required` method doesn't do this. An unchecked box still sends `false`, which counts as a value.
:::

### Requiring the box to be unchecked

You may ask for the opposite using the `declined` method. Here, the person who cancels an order must confirm that its parcel hasn't left:

```php title="app/Admin/Actions/CancelOrder.php"
Checkbox::make($order->input('dispatched'))->label('The parcel has left the warehouse')->declined(),
```

This only checks the answer. If the action should look at the parcel itself, check that in the action.

If you call both methods on one checkbox, the panel doesn't start.

## Available methods

A checkbox also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Starting state | `default`, `defaultUsing` | Check the box in advance on the create page. |
| Agreement | `accepted` | Require the box to be checked. |
| Refusal | `declined` | Require the box to be unchecked. |
