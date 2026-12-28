# Slider

Let your team set a number, or a low and a high number, by dragging.

## Introduction

A slider lets your team set a number by dragging a handle. It suits a number that doesn't need to be exact, such as a discount:

```php title="app/Admin/CustomerResource.php" preview="A Discount slider at 10 out of 100, with the number at the right of its label."
use App\Models\Customer;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Slider;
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
            Slider::make($customer->discount)->helperText('Percent off every order the customer places.'),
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

The column may hold whole numbers, floating-point numbers or decimals. The current number appears beside the label.

A slider may also set [two numbers at once](#choosing-a-range). If your team needs to type an exact amount, use a [text input](text-input.md#entering-numbers).

Like every field, a slider has methods for its [label and help](fields.md).

## Setting the minimum and maximum

By default, a slider goes from 0 to 100. You may change both ends using `minValue` and `maxValue`:

```php title="app/Admin/CustomerResource.php" preview="A Discount slider at 10 out of 30, a third of the way along."
use Halogen\Form\Slider;

Slider::make($customer->discount)->minValue(0)->maxValue(30),
```

Your team may choose both of these numbers, and the server refuses a number outside them.

The minimum must be lower than the maximum, or the panel doesn't start.

## Changing the step

By default, each move adds or takes away 1. You may change this using the `step` method. This discount goes up five percent at a time:

```php title="app/Admin/CustomerResource.php"
use Halogen\Form\Slider;

Slider::make($customer->discount)->maxValue(30)->step(5),
```

The steps count from the minimum. With a minimum of 2 and a step of 5, the slider stops at 2, 7, 12 and so on. If no step lands on the maximum, the slider ends at the last step below it.

The step only affects the browser. The server accepts any number between the minimum and the maximum.

## Choosing a range

The `Slider::range` method shows two handles and saves both numbers. In this example, a product keeps a low and a high stock level in one JSON column:

```php title="app/Admin/ProductResource.php" preview="A Stock levels slider with handles at 10 and 60."
use Halogen\Form\Slider;

// The warehouse reorders below the low end, up to the high end.
Slider::range($product->stock_levels)->nullable()->maxValue(200)->step(10),
```

The column holds a list of two numbers, such as `[20, 80]`, and your model casts it to `array`.

The server refuses a pair whose first number is higher than its second. It also checks both numbers against the minimum and the maximum.

## Leaving the slider empty

If you call the `nullable` method and the column has no value, the handle rests at the start. For a pair, the handles rest at both ends. The column stays `null` until someone moves a handle.

## Available methods

A slider also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Slider | `Slider::make`, `Slider::range` | Set a number or a pair by dragging. |
| Limits | `minValue`, `maxValue` | Change the range from 0 to 100. |
| Step | `step` | Choose how far each move goes. |
