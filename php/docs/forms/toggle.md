# Toggle

Let your team turn a setting on or off with a switch.

## Introduction

A toggle is a switch that your team turns on or off. You may add one by passing a boolean column to `Toggle::make`:

```php title="app/Admin/ProductResource.php" preview="A Featured switch that is on, with a line about the store’s home page under its label."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Toggle;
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
            Toggle::make($product->featured)->helperText("Shown on the store's home page."),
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

The field saves `true` while the switch is on and `false` while it is off.

People expect a switch to take effect as soon as they move it. Use one where that is true:

- in a form that [saves by itself](drafts-and-autosave.md)
- in a [toggle column](../tables/editable-columns.md#toggle-column)
- where it shows or hides other fields

In a form with a **Save** button, use a [checkbox](checkbox.md). To show both answers in words, use [toggle buttons](toggle-buttons.md#boolean-options).

Like every field, a toggle also has methods such as `label` and `helperText`. You may read about them on the [fields page](fields.md).

## Turning the switch on in advance

By default, the switch starts off on the create page. You may turn it on using the `default` method:

```php title="app/Admin/ProductResource.php" preview="A Featured switch that is on."
use Halogen\Form\Toggle;

Toggle::make($product->featured)->default(true),
```

If the answer depends on who is creating the record, pass a function to `defaultUsing`. In this example, the products that an admin creates start as featured:

```php title="app/Admin/ProductResource.php"
use Illuminate\Support\Facades\Auth;

// An admin's new product goes on the home page unless they say otherwise.
Toggle::make($product->featured)->defaultUsing(fn (): bool => Auth::user()?->isAdmin() ?? false),
```

A default never changes a record that already exists.

## Adding icons

You may show an icon inside the switch using the `onIcon` and `offIcon` methods. The icon changes when the switch moves:

```php title="app/Admin/ProductResource.php" preview="A Featured switch that is on, with a star inside it."
use Halogen\Form\Toggle;
use Halogen\Schema\Icon;

Toggle::make($product->featured)->onIcon(Icon::Star)->offIcon(Icon::StarOff),
```

## Changing the colors

By default, the switch has your panel's primary color while it is on and is gray while it is off. You may choose other colors using the `onColor` and `offColor` methods:

```php title="app/Admin/ProductResource.php" preview="A Featured switch that is on, in green."
use Halogen\Form\Toggle;
use Halogen\Schema\Color;

Toggle::make($product->featured)->onColor(Color::Success)->offColor(Color::Danger),
```

## Placing the label above the switch

By default, the label sits beside the switch. If the other fields in the row have their labels above, you may line them up using the `withoutInline` method:

```php title="app/Admin/ProductResource.php" preview="A Featured label above a switch that is on."
use Halogen\Form\Toggle;

Toggle::make($product->featured)->withoutInline(),
```

## Requiring the switch to be on

If nobody should save the form with the switch off, use the `accepted` method. In this example, the gift desk requires every order to be gift-wrapped:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Toggle;

// The gift desk wraps every order that it takes.
Toggle::make($order->gift_wrap)->accepted(),
```

The server checks the answer when someone submits the form. If the switch is off, an error appears below it.

:::warning
The `required` method doesn't do this. A switch that is off still sends `false`, which counts as a value.
:::

### Requiring the switch to be off

You may ask for the opposite using the `declined` method:

```php title="app/Admin/ProductResource.php"
// A product goes on the home page once its photos are in.
Toggle::make($product->featured)->declined(),
```

If you call both methods on one toggle, the panel doesn't start.

## Available methods

A toggle also has the [methods that all fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Starting state | `default`, `defaultUsing` | Turn the switch on in advance on the create page. |
| Icons | `onIcon`, `offIcon` | Show an icon for each state. |
| Colors | `onColor`, `offColor` | Color each state. |
| Label position | `withoutInline` | Put the label above the switch. |
| Agreement | `accepted` | Require the switch to be on. |
| Refusal | `declined` | Require the switch to be off. |
