# Authorization

Decide what each user may do, which records they may reach, and which fields they may see or change.

## Introduction

Once a user is in your panel, you decide what they may do there. Each resource has a policy, with one method for each operation. In this example, everyone may list the products, and only an admin may change them:

```php title="app/Policies/ProductPolicy.php"
use App\Models\Product;
use App\Models\User;
use Illuminate\Auth\Access\Response;

final class ProductPolicy
{
    public function viewAny(User $user): bool
    {
        return true;
    }

    public function create(User $user): Response
    {
        return $this->keepsCatalog($user);
    }

    public function update(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    public function delete(User $user, Product $product): Response
    {
        return $this->keepsCatalog($user);
    }

    private function keepsCatalog(User $user): Response
    {
        return $user->isAdmin() ? Response::allow() : Response::deny('Only an admin changes the catalog.');
    }
}
```

Laravel finds the policy by the name of the model, so you don't have to register it. Halogen then hides the buttons that a user may not press. It asks the policy again on the server, so sending the request by hand is refused too.

The answer may change while a user is working. If they lose the right to edit while a form is open, the save fails.

A policy is one of three tools, and you may use them together:

- A **policy** decides what a user may do with a record.
- A **scope** decides which records exist for them at all.
- A **field rule** decides which values they see, and which they may change.

To choose who may open the panel in the first place, read about [panel access](index.md). For every question that a policy may answer, read the [policies page](policies.md).

## Writing a policy

### Checking the record

Some answers depend on the record. For example, an order may only change while it is still open. The policy receives the order, so you may look at it:

```php title="app/Policies/OrderPolicy.php"
use App\Enums\Role;
use App\Models\Order;
use App\Models\User;
use Illuminate\Auth\Access\Response;

public function update(User $user, Order $order): Response
{
    return $order->status->isOpen()
        ? Response::allow()
        : Response::deny('Only a pending or processing order changes.');
}

public function delete(User $user, Order $order): Response
{
    return $user->role === Role::Admin
        ? Response::allow()
        : Response::deny('Only an admin deletes an order.');
}
```

When a user selects several records, such as ten orders to delete, Halogen checks each one. If your policy queries the database, it does so once for each record.

### Explaining a refusal

You may answer with a plain yes or no. To tell the user why, answer with `Response::deny` and a sentence, as in the examples above. The user reads it when they try.

How the answer looks depends on the request:

| The user | Gets |
|---|---|
| Opens a page | An error page with your sentence and the status `403`. |
| Saves a create or an edit form | A redirect back to the form, with your sentence in a toast. They keep what they typed. |
| Runs an action, such as **Delete** | An error page with your sentence and the status `403`. If the action [changes the row right away](../actions/results-and-undo.md#optimistic), the page stays open, the row goes back and a toast shows your sentence. |
| Sends a request to the [HTTP API](../ai-and-api/http-api.md) | A `403` with your sentence in `detail`. |

So a test of a refused save checks for a redirect, and that nothing changed in the database. To get the error page for a save too, [turn the toasts off](../panels/index.md#errors).

If the user shouldn't know that the record exists, use `Response::denyAsNotFound`. A `404` then takes the place of the `403`, and a refused save says that the record is gone. Nobody reads your sentence.

While `APP_DEBUG` is on, the error page of a resource also names the method to check, such as `OrderPolicy::viewAny()`. A rule of the whole panel may have refused before the method ran. With `APP_DEBUG=false`, the browser gets no name.

A policy method returns a `bool` or a `Response`, as in the rest of your application. A guest is refused, and so is every operation that the policy has no method for.

## Limiting the records a user reaches

### Changing the query

Sometimes a user shouldn't see a record at all. You may narrow the resource's query using the `query` method. In this example, archived products only exist for the admins:

```php title="app/Admin/ProductResource.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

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

    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return $user instanceof User && $user->isAdmin()
            ? $query
            : $query->whereNot('status', ProductStatus::Archived);
    }
}
```

The list, the search, every page of a record and every save start from this query. If a user opens the address of a record outside it, they get a `404`.

A filter or a tab isn't a scope. It only helps a user find records, and they may remove it.

The scope also applies to selects. If another form picks a product, it only offers the products that the user may reach. Halogen checks this again on save, so sending the ID of another product is refused. For this to work, register the product resource in the same panel.

### Using the scope in your own code

If you count or report on records yourself, start from the resource's `scopedQuery` method. A query on the model would also count the records that the user can't see:

```php title="app/Reports/Stock.php"
use App\Admin\ProductResource;

final readonly class Stock
{
    public function __construct(private ProductResource $products) {}

    public function runningOut(): int
    {
        return $this->products->scopedQuery()->where('stock', '<', 10)->count();
    }
}
```

If the resource belongs to a [tenant](tenancy.md), call this method inside the tenant's pages. It then only returns that tenant's records.

This query ignores what the user searched or filtered on the list. In a widget, you may use `Context::scope` for the scope and `tableQuery` for the list's filters, as the [widgets page](../widgets/index.md) shows.

## Limiting the fields

### Hiding a field

A user may read a customer without seeing their phone number. You may hide a field from some users by passing one of the policy's abilities to `visibleFor`:

```php title="app/Admin/CustomerResource.php"
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;

public function form(Columns $customer): Form
{
    return Form::make([
        TextInput::make($customer->name)->required()->maxLength(255),
        TextInput::make($customer->phone)->tel()->nullable()->maxLength(32)->visibleFor('viewPhone'),
    ]);
}
```

```php title="app/Policies/CustomerPolicy.php"
use App\Enums\Role;
use App\Models\User;

public function viewPhone(User $user): bool
{
    return $user->role === Role::Admin;
}
```

The value never leaves the server, so the user can't find it in the page's source either. If the phone number is also a column of the table or an entry of the View page, call the same method there.

:::warning
Other ways of hiding a field only change how the page looks. A column that disappears on a phone, or a field that depends on [another field](../forms/conditional-fields.md), still sends its value.
:::

### Making a field read-only

If a user may see a value but not change it, use the `editableFor` method. In this example, the staff see the status, and don't see the shipping date:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\DateTimePicker;
use Halogen\Form\Select;

public function form(Columns $order): Form
{
    return Form::make([
        TextInput::make($order->number)->required()->maxLength(20),
        Select::enum($order->status)->editableFor('setStatus'),
        DateTimePicker::make($order->shipped_at)->visibleFor('setStatus'),
    ]);
}
```

```php title="app/Policies/OrderPolicy.php" preview="An order form as the staff see it: a Number field, a locked Status field, and no shipping date."
public function setStatus(User $user): bool
{
    return $user->role === Role::Admin;
}
```

If a request changes a field that the user may not change, Halogen ignores that value. It isn't validated or saved, and on the Create page the field's default isn't saved either. This stays so if you call `dehydratedWhenHidden` on the field.

### Hiding several fields

You may put the fields in a section, and call `visibleFor` once on the section:

```php title="app/Admin/OrderResource.php"
use Halogen\Form\Section;

public function form(Columns $order): Form
{
    return Form::make([
        Section::make('Shipment')->visibleFor('setStatus')->schema([
            Select::enum($order->status),
            DateTimePicker::make($order->shipped_at),
        ]),
    ]);
}
```

### Setting a value on the server

Some values shouldn't come from the browser, such as the time an order was placed. The resource's `mutateBeforeCreate` [hook](../resources/lifecycle-hooks.md) sets the value as the record is created:

```php title="app/Admin/OrderResource.php"
#[\Override]
public function mutateBeforeCreate(array $attributes): array
{
    return [...$attributes, 'placed_at' => now()];
}
```

### Locking a whole form or table

To stop edits to some records, such as delivered orders, use the resource's `formLocked` method. It returns the reason, or `null` to leave the form open. The page on [conditional fields](../forms/conditional-fields.md#locking-the-whole-form) shows an example. Saving a locked record gets a `409`. Your policy still decides who may delete it or run its actions.

To let some users read a table without its actions, use the table's `readOnlyFor` method. The rows then have no checkboxes or buttons, and running one of the actions gets a `403`. An action that the View or Edit page also offers still runs. The [table layout page](../tables/layout.md) shows an example.

## Validating by user

A user may be allowed to edit an order, but not to choose every status. Pass a closure that looks at the user to the field's `rules` method. In this example, only an admin may cancel an order:

```php title="app/Admin/OrderResource.php" preview="A Status select with Cancelled chosen, and an error below it saying that the selected status is invalid."
use App\Enums\OrderStatus;
use Closure;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Illuminate\Support\Facades\Auth;

public function form(Columns $order): Form
{
    return Form::make([
        Select::enum($order->status)
            ->required()
            ->rules([function (string $attribute, mixed $value, Closure $fail): void {
                if ($value === OrderStatus::Cancelled->value && ! Auth::user()?->isAdmin()) {
                    $fail('The selected status is invalid.');
                }
            }]),
    ]);
}
```

This is a Laravel closure rule. To use the same rule in several forms, write a [rule](../forms/validation.md) object and pass that.

## Reading and granting abilities

You may let an admin choose what each role may do, instead of writing it in the code. For this, each check has a name, such as `ProductPolicy::update`. You save the names that a role has, and answer from them.

### Naming a check

The checks of a policy already have names. A check of your own has one too, as it is a method of the policy. In this example, only the users whom `ProductPolicy::view_cost` allows see the cost:

```php title="app/Admin/ProductResource.php"
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Product> */
final class ProductResource extends Resource
{
    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required(),
            TextInput::make($product->cost)
                ->prefix('$')
                ->minValue(0)
                ->visibleFor('viewCost'),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable(),
        ]);
    }
}
```

A name has two parts, `Owner::method`. The owner starts with a letter and has only letters, digits and underscores. The method is in snake case. If a name breaks these rules, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on.

The owner is the policy's class without its namespace, and `viewCost` becomes `view_cost`. An ability that you define with `Gate::define` has `Gate` as its owner, so `open-admin` is `Gate::open_admin`.

Some checks only have a name if the policy has the method. For example, the panel asks `viewAny` who may export, unless the policy has an `export` method. Add the method to let a role decide it.

Two different checks can't share a name. If they do, the panel's [test](../testing/index.md#starting-the-panel) fails, and the panel shows an error while `APP_DEBUG` is on. The message says which ones.

### Listing the names

To build the page where an admin edits a role, you need every name. The `PanelAbilities` class's `all` method lists them, and `allows` says what a user may do. This example writes one line for each:

```php title="app/Admin/AccessReport.php"
use App\Models\User;
use Halogen\Authorization\PanelAbilities;
use Halogen\Authorization\PanelAbility;

final readonly class AccessReport
{
    public function __construct(private PanelAbilities $abilities) {}

    /** @return list<string> One line for each check of the panel, with what it allows the member. */
    public function of(User $member): array
    {
        return array_map(function (PanelAbility $listed) use ($member): string {
            $answer = match ($this->abilities->allows($member, $listed)) {
                true => 'allowed',
                false => 'denied',
                null => 'depends on the record',
            };

            return "{$listed->label}: {$listed->ability->name} {$answer}";
        }, $this->abilities->all());
    }
}
```

If a check needs a record, `allows` can't answer it and returns `null`. It does the same for a check that this panel doesn't know.

Each item also says where it belongs: the panel, a resource or a page. Use `subject` and `slug` to find what it protects, and `label` to show its translated label. Its `ability` is the check itself, with its `name`, `owner` and `method`. Its `takesRecord` says whether the check needs a record.

Save the name, not the label. A label changes with the user's language.

### Answering before the policies

To answer from the roles that you saved, use the panel's `authorizeUsing` method. Your function runs before the policy. In this example, a user with an unverified email address may not change the products:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\ProductResource;
use App\Models\User;
use Halogen\Authorization\PolicyAbility;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->authorizeUsing(fn (User $user, PolicyAbility $ability): ?bool => $this->isRefused($user, $ability) ? false : null)
            ->resources([ProductResource::class]);
    }

    private function isRefused(User $user, PolicyAbility $ability): bool
    {
        return $user->email_verified_at === null
            && in_array($ability->name, ['ProductPolicy::create', 'ProductPolicy::update', 'ProductPolicy::delete'], true);
    }
}
```

Return `true` to allow, `false` to refuse, and `null` to leave the answer to the policy. You may add several functions. They run in order, and the first one that answers wins.

Laravel's `Gate::before` still works. It runs for your whole application, while this function only runs for the checks of one panel.

:::warning
Your function doesn't receive the record. If you allow an operation here, the policy can't refuse it for one record. Leave the answer to the policy when the record matters.
:::

Your function doesn't run everywhere:

- It doesn't change which records a user reaches.
- It doesn't run for guests, for a table's `readOnlyFor`, or for [required second factors](multi-factor-authentication.md).
- In a panel with tenants, it may run before a tenant is chosen, so check the `CurrentTenant` class's `get` first.

If you write this as a plugin, you may add a button that edits a user's role to the application's users resource, using `resourcesUsing`. It runs for every resource, so find the right one by comparing its `model()` with your `User` class. The [plugins page](../plugins/build-a-plugin.md) shows how.

## Using Spatie's roles and permissions

The [Permissions plugin](https://halogenhq.dev/plugins/permissions) saves roles in the tables of Spatie's laravel-permission. It adds a page where an admin chooses the abilities of each role, and gives a user their roles on your users resource.

You may also use [Spatie's package](https://spatie.be/docs/laravel-permission) without the plugin. Your policies then ask for a permission, as in `return $user->can('edit products');`. The panel asks the policy, so it follows the roles that you already have. The rule that opens the panel may do the same, as in `$user->can('open the admin panel')`.

Don't give a permission the name of a policy's method, such as `update`. The package answers before your policies, so a user with that permission could update every kind of record.

## Opening pages to guests

By default, a visitor has to log in. You may let anyone read some resources using the panel's `guestAccess` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CatalogResource;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->guestAccess()
            ->resources([CatalogResource::class]);
    }
}
```

This opens nothing yet. Each resource stays closed until its policy accepts a user who may be missing:

```php title="app/Policies/ProductPolicy.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;

final class ProductPolicy
{
    public function viewAny(?User $user): bool
    {
        return true;
    }

    public function view(?User $user, Product $product): bool
    {
        return $user?->isAdmin() === true || $product->status === ProductStatus::Active;
    }

    public function create(User $user): bool
    {
        return $user->isAdmin();
    }

    public function update(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }

    public function delete(User $user, Product $product): bool
    {
        return $user->isAdmin();
    }
}
```

```php title="app/Admin/CatalogResource.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use App\Models\User;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Entries\Infolist;
use Halogen\Entries\TextEntry;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Support\Facades\Auth;

/** @extends \Halogen\Resource<Product> */
#[Slug('catalog')]
final class CatalogResource extends Resource
{
    protected string $model = Product::class;

    public function recordTitle(Columns $product): Column
    {
        return $product->name;
    }

    public function query(Builder $query): Builder
    {
        $user = Auth::user();

        return $user instanceof User && $user->isAdmin()
            ? $query
            : $query->where('status', ProductStatus::Active);
    }

    public function form(Columns $product): Form
    {
        return Form::make([
            TextInput::make($product->name)->required()->maxLength(255),
        ]);
    }

    public function infolist(Columns $product): Infolist
    {
        return Infolist::make([
            TextEntry::make($product->name),
            TextEntry::relationship($product->category->name)->label('Category'),
            TextEntry::make($product->price)->money('USD'),
            TextEntry::make($product->description)->html(),
        ]);
    }

    public function table(Columns $product): Table
    {
        return Table::make([
            TextColumn::make($product->name)->searchable()->sortable(),
            TextColumn::relationship($product->category->name)->label('Category'),
            TextColumn::make($product->price)->money('USD')->sortable(),
        ]);
    }
}
```

Take a `?User` in `viewAny` and `view`. A method that takes a `User` refuses a guest, as in the rest of Laravel. In `query`, `Auth::user()` is `null` for a guest, so choose the records that anyone may read.

A guest may only open the list and the View page. If the resource has no infolist, the View page shows its form, so check every field in it. Guests don't get actions, saved views, widgets, or filters on a relationship. The dashboard and every change still need a login.

A panel with [tenants](tenancy.md) can't have guests, as a guest belongs to no tenant.

Test what a guest may open, and that the other pages stay closed:

```php title="tests/Feature/CatalogTest.php"
use App\Models\Product;

use function Pest\Laravel\get;

it('opens the catalog alone to a guest', function () {
    $product = Product::query()->where('sku', 'KIT-2001')->firstOrFail();

    get('/admin/catalog')->assertOk()->assertSee('Cast Iron Skillet');
    get("/admin/catalog/{$product->slug}")->assertOk();
    get("/admin/catalog/{$product->slug}/edit")->assertRedirect('/admin/login');
    get('/admin/orders')->assertRedirect('/admin/login');
});
```

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Answer first | `authorizeUsing` | Answer before the policies, such as from roles. |
| Names | The policy's method | Name a check of your own. |
| List | `PanelAbilities` | List the checks, and ask one for a user. |
| Guests | `guestAccess` | Let resources open to people without an account. |

These belong to a resource:

| Option | Method | Does |
|---|---|---|
| Policy | The model's policy | Decide what each user may do. |
| Records | `query` | Choose the records that a user reaches. |
| Your own query | `scopedQuery` | Start a query from the records that a user reaches. |
| Rules | A field's `rules` | Add validation that depends on the user. |
| Lock | `formLocked` | Stop changes to some records. |

These belong to fields, columns, entries and tables:

| Option | Method | Does |
|---|---|---|
| Hidden | `visibleFor` | Leave the value out for some users. |
| Read-only | `editableFor` | Show a field that some users can't change. |
| Set on the server | `mutateBeforeCreate` | Set a value as the record is created. |
| Read-only table | `readOnlyFor` | Remove a table's actions for some users. |
