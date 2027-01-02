# Drafts & Publishing

Keep a record as a draft and publish it with a button that sets its status.

## Introduction

Sometimes a record isn't ready for your customers yet. Your team starts a product today, adds its description tomorrow and puts it on sale next week. Until then, the product is a draft.

A draft is a normal record with a column that says so, such as a status. You may add a **Publish** button that saves the form and changes this status in one step. Pass it to the `saveButtons` method of the form:

```php title="app/Admin/ProductResource.php" preview="A draft product with a name, a description and the Draft status selected, above a Save button and a Publish button."
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\Textarea;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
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
            TextInput::make($product->name)->required()->maxLength(255),
            Textarea::make($product->description)
                ->nullable()
                ->requiredIf($product->status, ProductStatus::Active),
            ToggleButtons::enum($product->status)->default(ProductStatus::Draft)->grouped(),
        ])->saveButtons([
            SaveButton::make('publish')->set($product->status, ProductStatus::Active),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
            TextColumn::make($product->status)->badge(),
        ]);
    }
}
```

**Save** keeps the product as a draft. **Publish** saves everything in the form too, and the status becomes "Active".

:::warning
Halogen doesn't hide a draft from your customers. Your website reads the same table, so its own queries must leave the drafts out.
:::

If you want to keep what someone types before they save it, see [drafts and autosave](../forms/drafts-and-autosave.md) instead. Those drafts stay in the browser.

## Starting with a draft

In the example above, the `default` method selects "Draft" on the Create page. Someone who only clicks **Create** gets a draft. If they click **Publish** there, the product is created and published at once.

The status is also a field of the form, so your team sees it and may change it back. If they shouldn't see it, use a [hidden field](../forms/hidden.md) for the status. The button can only set a field that is in the form.

## Adding a publish button

Create a button using `SaveButton::make` and give it a name. Then pass a field and its value to the `set` method. You may call it once for each field that the button changes:

```php title="app/Admin/ProductResource.php" preview="A draft product with Featured off, above Save, Publish and Publish on the home page buttons."
use App\Enums\ProductStatus;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;
use Halogen\Form\ToggleButtons;

$featured = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped(),
    Toggle::make($product->featured),
])->saveButtons([
    SaveButton::make('publish')->set($product->status, ProductStatus::Active),
    SaveButton::make('feature')
        ->label('Publish on the home page')
        ->set($product->status, ProductStatus::Active)
        ->set($product->featured, true),
]);
```

By default, the text on the button comes from its name. For example, `take-off-sale` becomes "Take off sale". You may write your own using `label`.

The buttons appear beside the form's own button, in the order you list them. They also work in a [modal](listing-records.md#simple-resources) and in the form of a [relation manager](managing-relationships.md). Pressing Enter or Cmd+S still saves the form without them.

A button does nothing after the save that **Save** wouldn't do. To send an email or call another service, use a [lifecycle hook](lifecycle-hooks.md) or an [action](../actions/index.md).

### Which fields a button may set

A button may set most fields, such as a select, a toggle, a text or a date. It can't set a password, a file, a list of items, a related record or a translated text. If you try, the panel doesn't start and the message names the button.

To save when a product was published, set the date in a [lifecycle hook](lifecycle-hooks.md#change-the-forms-values-before-theyre-written). The form then needs no field for it.

## Showing a button at the right time

If the form already holds the values of a button, the button is hidden. In the first example, **Publish** disappears once the product is active, so you don't need a condition for that.

You may show a button only while a [condition](../forms/conditional-fields.md) holds using `visibleWhen`, or hide it using `hiddenWhen`. To leave it out of the Create or the Edit page, use `hiddenOn`. In this example, only a draft can be published, and only a product that isn't a draft can be taken off sale:

```php title="app/Admin/ProductResource.php" preview="An active product above a Save button and a Take off sale button."
use App\Enums\ProductStatus;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;
use Halogen\Schema\Operation;

use function Halogen\Form\field;

$sold = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped(),
])->saveButtons([
    SaveButton::make('publish')
        ->set($product->status, ProductStatus::Active)
        ->visibleWhen(field($product->status)->eq(ProductStatus::Draft)),
    SaveButton::make('take-off-sale')
        ->set($product->status, ProductStatus::Archived)
        ->hiddenWhen(field($product->status)->eq(ProductStatus::Draft))
        ->hiddenOn(Operation::Create),
]);
```

A condition reads the form as it stands, before the button sets its values. The server checks it again when someone clicks the button.

## Asking for more before publishing

A draft may miss things that a published product needs. In the first example, the description has the `requiredIf` rule, so only an active product needs one.

The server sets the values of the button first and then checks the form. If the description is empty, **Publish** shows an error on it and saves nothing. **Save** still keeps the draft without a description. You may use any other [rule that depends on a field](../forms/validation.md#validation-rules) in the same way.

## Deciding who may publish

Often everyone may write a draft, but only some people may publish it. Add an ability to the policy:

```php title="app/Policies/ProductPolicy.php"
use App\Models\User;

public function publish(User $user): bool
{
    return $user->isAdmin();
}
```

Then pass it to the `editableFor` method of the status:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use Halogen\Form\Form;
use Halogen\Form\SaveButton;
use Halogen\Form\TextInput;
use Halogen\Form\ToggleButtons;

$reviewed = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped()->editableFor('publish'),
])->saveButtons([
    SaveButton::make('publish')->set($product->status, ProductStatus::Active),
]);
```

The others still see the status, but they can't change it. They don't get the **Publish** button either, because a button never sets a field that the user can't change. If they send the request by hand, the server refuses it.

### Hiding only the button

You may also pass an ability to the `visibleFor` method of the button:

```php title="app/Admin/ProductResource.php"
$shortcut = Form::make([
    TextInput::make($product->name)->required()->maxLength(255),
    ToggleButtons::enum($product->status)->grouped(),
])->saveButtons([
    SaveButton::make('publish')
        ->set($product->status, ProductStatus::Active)
        ->visibleFor('publish'),
]);
```

:::warning
This only takes away the button. Anyone who may change the status can still select "Active" and click **Save**. To decide who may publish, protect the field.
:::

## Finding the drafts

Your team needs to find what isn't published yet. You may give the drafts a [tab](../tables/tabs-and-saved-views.md) with a count, or add a [filter](../tables/filters.md) on the status.

To publish several drafts at once, write a [bulk action](../actions/bulk-actions.md). A save button only works in a form.

## Publishing with autosave

If the edit page [saves itself](../forms/drafts-and-autosave.md#saving-automatically), it saves the status like any other field. An automatic save never clicks a button for your team, so a draft stays a draft until someone publishes it.

After the product is published, each pause in typing changes the live product. If that's a problem, leave autosave off for this resource.

## Testing a publish button

The browser sends the name of the button in the address of the save, as `?_button=publish`. Your test may do the same. This one checks that a product needs its description before it's published:

```php title="tests/Feature/ProductsTest.php"
use App\Admin\ProductResource;
use App\Enums\ProductStatus;
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;

use function Pest\Laravel\actingAs;
use function Pest\Laravel\patchJson;

it('needs a description to publish a draft', function () {
    actingAs(User::query()->where('role', Role::Admin)->firstOrFail());
    $product = Product::query()->firstOrFail();
    $product->forceFill(['status' => ProductStatus::Draft])->save();
    $publish = fn (string $description) => patchJson("/admin/products/{$product->slug}?_button=publish", [
        'name' => $product->name,
        'description' => $description,
        'status' => ProductStatus::Draft,
    ], ['If-Match' => '*']);

    $publish('')->assertUnprocessable()->assertJsonValidationErrors('description');
    $publish('Closed-back, 40 hours a charge.')->assertRedirect("/admin/products/{$product->slug}/edit");

    expect($product->refresh()->status)->toBe(ProductStatus::Active);
});
```

A button that the user may not use answers with a 403 error, and one that the form doesn't have with a 404.

## Available methods

| Option | Method | Does |
|---|---|---|
| Buttons | `saveButtons` on a form | Add buttons beside the form's own. |
| Button | `SaveButton::make` | Create a button with a name. |
| Value | `set` | Set a field when the button saves the form. |
| Text | `label` | Write the text of the button. |
| Condition | `visibleWhen`, `hiddenWhen` | Show or hide the button while a condition holds. |
| Page | `hiddenOn` | Leave the button out of a page. |
| Access | `visibleFor` | Show the button to those with an ability. |
