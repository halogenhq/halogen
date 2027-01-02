# Key-Value

Let your team edit a list of names and their values.

## Introduction

A key-value field lets your team edit pairs of text in two columns. It suits data whose names differ from one record to the next, such as a product's specifications:

```php title="app/Admin/ProductResource.php" preview="A Specifications field with rows for Battery, Bluetooth and Weight."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\KeyValue;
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
            KeyValue::make($product->specifications),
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

The pairs are saved as a JSON object, such as `{"Weight": "250 g"}`. In your model, cast the column to `array`.

A row without a key isn't saved. If two rows have the same key, the last one is saved. The form says so on the row.

If a record already holds a number, such as `{"weight": 250}`, it stays a number until someone types another value. If it holds a list or an object, your team can read the pairs but not change them.

If the column has another type, the panel doesn't start.

If each row needs more than two inputs, or a number or a date, use a [repeater](repeater.md). Like every field, a key-value field has methods for its [label, help and required mark](fields.md).

## Naming the columns

By default, the two columns are named "Key" and "Value". You may choose clearer words using `keyLabel` and `valueLabel`.

To show an example in empty inputs, use `keyPlaceholder` and `valuePlaceholder`:

```php title="app/Admin/ProductResource.php" preview="Columns headed Specification and Detail, with an empty row suggesting Weight and 250 g."
use Halogen\Form\KeyValue;

KeyValue::make($product->specifications)
    ->keyLabel('Specification')
    ->valueLabel('Detail')
    ->keyPlaceholder('Weight')
    ->valuePlaceholder('250 g'),
```

## Limiting what your team may change

### Keeping the same keys

Sometimes your application decides the keys and your team only fills in the values. Three methods help with this:

- `withoutAdding` removes the button that adds a row.
- `withoutDeleting` removes the buttons that delete one.
- `withoutEditingKeys` locks the keys.

You may use them together, as here, or each one on its own:

```php title="app/Admin/ProductResource.php" preview="Rows whose keys are locked, without buttons to add or delete a row."
use Halogen\Form\KeyValue;

KeyValue::make($product->specifications)->withoutAdding()->withoutDeleting()->withoutEditingKeys(),
```

If your team can still add rows, they may type a key in the rows they add.

### Keeping the same values

To lock the values instead, use `withoutEditingValues`:

```php title="app/Admin/ProductResource.php" preview="Rows whose values are locked, with keys that can be edited."
KeyValue::make($product->specifications)->withoutEditingValues(),
```

:::warning
These four methods only change the form. The server still accepts other keys and values. To check the pairs, add a [validation rule](validation.md). To decide who may change the field at all, use `editableFor` as on [any field](fields.md#deciding-who-may-see-or-change-a-field).
:::

## Keeping the rows in order

A JSON object doesn't keep the order of its keys. If the order matters, save the pairs as a list. Call the `reorderable` method, and the column holds a list such as `[["Monday", "9 to 5"]]`.

Your team may then drag the rows by their handles, press the buttons that move a row up or down, or move it from the keyboard with Space and the arrow keys. On a narrow screen, the buttons of a row are in its menu:

```php title="app/Admin/SettingResource.php" preview="Support hours in order, with a handle and two arrow buttons on each row."
use Halogen\Form\KeyValue;

KeyValue::make($setting->support_hours)->keyLabel('Days')->valueLabel('Hours')->reorderable(),
```

You may leave out the buttons using `withoutReorderingButtons`. Some people can't drag, so only do this if the order hardly matters.

## Available methods

A key-value field also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Pairs | `KeyValue::make` | Edit pairs of text. |
| Headings | `keyLabel`, `valueLabel` | Name the two columns. |
| Examples | `keyPlaceholder`, `valuePlaceholder` | Fill empty inputs with an example. |
| Rows | `withoutAdding`, `withoutDeleting` | Remove the buttons that add or delete rows. |
| Inputs | `withoutEditingKeys`, `withoutEditingValues` | Lock the keys or the values in the form. |
| Order | `reorderable`, `withoutReorderingButtons` | Keep the rows in order, or move them by their handles alone. |
