# How It Works

Follow a page from its address to the browser, and a save from the form to the database.

## Introduction

Your PHP code describes each page: its fields, its columns and who may see them. Your application sends that description to the browser with the values, and a renderer draws it.

This page follows one order from the moment someone opens it until they save it. You can build a panel without knowing this. Read it when you wonder where a rule belongs.

## Opening a page

Sam opens `/admin/orders/10263/edit`. Halogen asks these questions in order, and each one can end the request:

1. **Is someone signed in?** A guest goes to the login page, and comes back to this address after signing in.
2. **May they use the panel?** The rule you gave the [panel](../users/index.md) decides. If it says no, the answer is `403`.
3. **Is anything still missing?** A panel may ask for a verified email, a [second factor](../users/multi-factor-authentication.md) or the password once more.
4. **Which tenant is this?** Only a panel with [tenants](../users/tenancy.md) asks. If Sam doesn't belong to the tenant, the answer is `404`.
5. **Can this order be found?** Halogen looks for it with the resource's `query`. If the query leaves the order out, the answer is `404`.
6. **May they edit it?** Halogen asks the [policy](../users/policies.md) about this one order. If it says no, the answer is `403`. A policy that hides the order with `Response::denyAsNotFound` makes it a `404`.

Then Halogen sends the form, the order's values and the actions that Sam may run. The menu lists only the resources whose `viewAny` lets him in.

The first page arrives as HTML. After that, [Inertia](https://inertiajs.com) asks for data only. Every one of these requests goes through the same checks.

### Adding your own middleware

A panel has its own middleware for sessions, cookies and CSRF protection. It doesn't use the middleware of your website, so a change to one doesn't affect the other.

To run something on every panel request, use `middleware`. To run it once the panel has let the user in, use `authMiddleware`. This happens before the email and second factor are checked. If your panel lets guests read some pages, it runs for them too. [Panels](../panels/index.md) shows both.

## Drawing the page

Here is a small form with a text field and a select:

```php title="app/Admin/ProductResource.php" preview="A form with an SKU field and an open Category select, where Headphones is chosen."
use App\Models\Product;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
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
            TextInput::make($product->sku)->label('SKU')->required()->maxLength(32),
            Select::relationship($product->category->name)->label('Category')->searchable()->required(),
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

Halogen turns this into a **schema**, a description in JSON. It says that there is a text field with a limit of 32 characters, and a select with a search box.

The **renderer** draws the schema. There is one for React, one for Vue and one for Svelte, and you [choose it](installation.md#choosing-a-renderer) when you install Halogen. The package contains its files, so your server needs no Node. If you want to read the schema, see its [reference](../shared/schema.md).

When the built-in fields aren't enough, you may add [your own component](../customization/custom-components.md). You may also change the [colors](../customization/themes.md) or the [words](../panels/languages.md). The panel comes in English and Vietnamese.

## Finding mistakes early

A field belongs to a column, a resource to a policy and a link to a page. Halogen checks these connections as early as it can.

### When you write the code

A field knows the type of its column. In this form, the SKU is text, the stock is a number and the featured flag is a switch:

```php title="app/Admin/ProductResource.php" preview="A form with an SKU, a stock number with a units suffix and a Featured switch that is on."
use Halogen\Form\TextInput;
use Halogen\Form\Toggle;

TextInput::make($product->sku)->required()->maxLength(32),
TextInput::make($product->stock)->required()->minValue(0)->suffix('units'),
Toggle::make($product->featured),
```

[PHPStan](https://phpstan.org) knows the columns of your model, so it points out `$product->skuu` before you run anything. This needs Larastan, which `halogen:install` offers to install and sets up.

If you put a toggle on the product's name, PHPStan points that out too, since a toggle needs a boolean. PHP itself checks neither, so the [test of your panel](#when-the-application-starts) looks for both again.

### When the panel starts

Some mistakes only show when the whole panel is put together, such as two resources with the same address. Halogen looks for these when the panel starts. It also checks that every link between resources leads somewhere.

While `APP_DEBUG` is on, a panel with a problem shows an error that says what to change. In production, the check is off. The test that the installer writes runs it, so you find out before you deploy:

```php title="tests/Feature/AdminPanelTest.php"
use Halogen\Testing\InteractsWithPanels;
use Illuminate\Foundation\Testing\RefreshDatabase;
use Tests\TestCase;

class AdminPanelTest extends TestCase
{
    use InteractsWithPanels, RefreshDatabase;

    // Each field and column against its model, its policy and the migrated tables.
    public function test_the_panel_boots(): void
    {
        $this->assertPanelBoots('admin');
    }
}
```

The test also compares each resource with its table. It finds a required column that the create form may leave empty, for example.

While `APP_DEBUG` is on, each page of a resource looks for misspelled columns in its tables too. If you open the products with `$product->skuu` in the list, you see:

```text
App\Admin\ProductResource::table(): TextColumn [skuu]: the table [products] has no column [skuu]. Did you mean [sku]?
```

The page only stops for a name that is close to a column's. If an accessor or your resource's query gives the value, it doesn't stop either.

### When a request arrives

The rest depends on who is asking and what they send. A list only accepts the filters, tabs, sorts and page sizes that you declared, whatever the address says. If you hide a page from the menu, remember that its address still exists. The policy is what protects it, so [test](../testing/resources.md) each role.

## Saving a record

Sam changes the order and saves. The form is sent to `PATCH /admin/orders/10263`, and all the checks above run again. Then:

1. **The version is checked.** If someone else saved the order in the meantime, Sam sees a [conflict](../resources/editing-records.md) and nothing is overwritten. A resource may [turn this check off](../resources/editing-records.md#allowing-one-save-to-overwrite-another).
2. **The fields are checked.** Halogen ignores any field that Sam may not change, and validates the others. If something is wrong, the form shows the error and nothing is saved.
3. **Your hooks run and the order is saved.** One hook runs before the write and may stop it. Another runs after it.
4. **An event is sent.** Other parts of your application may react to it.

If Sam's session ended while he was typing, the form asks him to sign in and keeps what he wrote. If only the page's security token expired, he sees a message and saves again.

### Stopping a write

This hook refuses to delete an order unless it is pending or processing. The user stays on the page and sees the message:

```php title="app/Admin/OrderResource.php"
use App\Models\Order;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Model;
use Symfony\Component\HttpKernel\Exception\ConflictHttpException;

/** @extends \Halogen\Resource<Order> */
final class OrderResource extends Resource
{
    public function recordTitle(Columns $order): Column
    {
        return $order->number;
    }

    // An order that left the warehouse stays on the books.
    #[\Override]
    public function beforeDelete(Model $order): void
    {
        if (! $order->status->isOpen()) {
            throw new ConflictHttpException("Order #{$order->number} has shipped. Cancel it instead.");
        }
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
        ]);
    }
}
```

The sample shows a short form. To use the hook, copy only `beforeDelete` into your own resource.

There are hooks for creating, saving and deleting, and you may replace the write itself. [Lifecycle Hooks](../resources/lifecycle-hooks.md) explains them all.

### Reacting to a write

Use an [event](../reference/events.md) for work that belongs to another part of your application. Halogen sends one when a record is created, updated or deleted, and when an action runs. This listener puts the items of a cancelled order back in stock:

```php title="app/Listeners/RestockCancelledOrder.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Halogen\Events\RecordUpdated;

final class RestockCancelledOrder
{
    public function handle(RecordUpdated $event): void
    {
        $order = $event->record;
        if (! $order instanceof Order || ! isset($event->changes['status']) || $order->status !== OrderStatus::Cancelled) {
            return;
        }

        foreach ($order->items as $item) {
            $item->product?->increment('stock', $item->quantity);
        }
    }
}
```

Laravel finds the listener in `app/Listeners` by the type of its `handle` method. It runs once the save is complete, which is also what you want for an email. If it fails, the order stays cancelled. For work that must succeed or fail with the save, use a hook.

### Using a transaction

A transaction makes several writes succeed or fail together. Halogen runs every write of a record in one, with its hooks. If a hook throws an exception, nothing is saved.
