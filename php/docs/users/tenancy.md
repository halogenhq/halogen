# Tenancy

Keep the records of each store, team or company apart in one panel, and let users switch between them.

## Introduction

One panel may serve several groups that must not see each other's records. Our shop may have several stores, for example, each with its own team and its own coupons. In Halogen, each of these groups is a tenant.

You tell the panel which model is the tenant using the `tenant` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\Store;

->tenant(Store::class);
```

Every page then belongs to one store, and has the store in its address, such as `/admin/audio/orders`. A menu lets the user switch to another store.

All stores share one database. Halogen tells their records apart by the [store that owns each one](#ownership), and doesn't give a store a database of its own.

## Setting up the models

Implement `Tenant` on the store, which gives it a name, and `HasTenantAvatar`, which gives it a logo. Then implement `HasTenants` on the user, which says which stores they may open. This example keeps the members of each store in a `store_user` table:

```php title="app/Models/Store.php"
use Halogen\Tenancy\HasTenantAvatar;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Foundation\Auth\User;

/**
 * @property int $id
 * @property string $name
 * @property string $slug
 * @property string|null $logo
 */
final class Store extends Model implements HasTenantAvatar, Tenant
{
    public function getRouteKeyName(): string
    {
        return 'slug';
    }

    public function tenantName(): string
    {
        return $this->name;
    }

    public function tenantAvatarUrl(): ?string
    {
        return $this->logo;
    }

    /** @return BelongsToMany<User, $this> */
    public function users(): BelongsToMany
    {
        return $this->belongsToMany(User::class);
    }
}
```

```php title="app/Models/User.php"
use App\Enums\Role;
use App\Models\Store;
use Halogen\Tenancy\HasTenants;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Database\Eloquent\Relations\BelongsToMany;
use Illuminate\Foundation\Auth\User as Authenticatable;
use Illuminate\Support\Collection;

/** @implements HasTenants<Store> */
class User extends Authenticatable implements HasTenants
{
    /** @return BelongsToMany<Store, $this> */
    public function stores(): BelongsToMany
    {
        return $this->belongsToMany(Store::class);
    }

    public function panelTenants(): Collection
    {
        return $this->openStores()->orderBy('name')->get();
    }

    public function canAccessTenant(Model $tenant): bool
    {
        return $this->openStores()->whereKey($tenant->getKey())->exists();
    }

    /** @return Builder<Store> */
    protected function openStores(): Builder
    {
        return $this->role === Role::Admin ? Store::query() : $this->stores()->getQuery();
    }

    protected function casts(): array
    {
        return ['role' => Role::class];
    }
}
```

- `tenantName` and `tenantAvatarUrl` are what the menu shows. The logo is optional.
- `panelTenants` lists the user's stores, in the order of the menu.
- `canAccessTenant` says whether the user may open one store. Halogen asks on every request, so a bookmark stops working once a user leaves the store.

In this example, an admin may open every store without being a member.

The store's address comes from the model's route key, which is its slug here. Give the slug a unique index.

### Choosing the first store

After login, the panel opens the first store of the list. To open another one, implement `HasDefaultTenant` on the user too. This example opens the oldest store:

```php title="app/Models/User.php"
public function defaultTenant(): ?Store
{
    return $this->openStores()->oldest()->oldest('id')->first();
}
```

If you return `null`, the panel opens the first store of the list.

A user without any store goes to the page that [opens a store](tenant-domains-and-billing.md#register-a-store), if your panel has it and they may use it. Otherwise they get a `403`.

### Choosing the first page

Inside a store, the user first sees the [dashboard](../widgets/dashboards.md). To send them to another page, such as the orders of that store, pass a function to the panel's `homeUrlUsing` method. [Panels](../panels/index.md) shows an example.

### Changing the address

If your model's route key is its ID, the address shows the ID. You may choose another column, such as the slug, with the second argument of `tenant`.

To put a word in front of the store, use `tenantRoutePrefix`. With this example, the address becomes `/admin/store/audio`:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Eloquent\Columns;

->tenant(Store::class, fn (Columns $store) => $store->slug)
->tenantRoutePrefix('store');
```

The prefix is a single word of letters, digits, dashes and underscores.

The login page, the page that [opens a store](tenant-domains-and-billing.md#register-a-store) and the [routes you add yourself](../panels/index.md) stay outside the store's address. The user's [profile](profile.md) is inside it, like the other pages.

You may also give each store [its own domain](tenant-domains-and-billing.md#domains).

## Reading the current store

Your own code often needs the store that the user is working in. The `CurrentTenant` class holds it:

```php title="app/Reports/StoreReport.php"
use App\Models\Coupon;
use Halogen\Tenancy\CurrentTenant;

final readonly class StoreReport
{
    public function __construct(private CurrentTenant $current) {}

    public function coupons(): int
    {
        return Coupon::query()->where('store_id', $this->current->get()?->getKey())->count();
    }
}
```

The `get` method returns the current store, or `null` outside a store's page. The `url` method of the same class returns the address of a store in the panel.

A store that doesn't exist and a store that the user may not open both answer with a `404`.

### Running code on each request

You may run a middleware once the store is known, using the `tenantMiddleware` method. This one adds the store to every line of the log:

```php title="app/Http/Middleware/LogStore.php"
use Closure;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Log;
use Symfony\Component\HttpFoundation\Response;

final readonly class LogStore
{
    public function __construct(private CurrentTenant $current) {}

    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        Log::withContext(['store' => $this->current->get()?->getRouteKey()]);

        return $next($request);
    }
}
```

```php title="app/Providers/AdminPanelProvider.php"
use App\Http\Middleware\LogStore;
use App\Models\Store;

->tenant(Store::class)
->tenantMiddleware([LogStore::class]);
```

It runs after Halogen has checked that the user may open the store. The [HTTP API](../ai-and-api/http-api.md) and the [MCP server](../ai-and-api/mcp-server.md) don't run it, so don't use it to decide who may do what.

## Saying who owns the records

Each resource with a model must say how its records belong to a store. If one doesn't, its pages fail and so does the panel's test, so you can't forget it.

A user never reaches a record of another store. This is true for lists, searches, selects and saves. Your [own queries](#working-outside-a-request) are the exception. A list of records that the stores share shows, counts and totals the related records of the current store alone.

### By a column

The simplest way is a column with the store's key, such as `store_id`. Return its relation from the resource's `tenantOwnershipRelationship` method:

```php title="app/Admin/CouponResource.php"
use App\Models\Coupon;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Coupon> */
final class CouponResource extends Resource
{
    public function recordTitle(Columns $coupon): Column
    {
        return $coupon->code;
    }

    public function form(Columns $coupon): Form
    {
        return Form::make([
            TextInput::make($coupon->code)->required()->maxLength(32)->unique(),
            TextInput::make($coupon->percent_off)->integer()->required()->minValue(1)->maxValue(100),
        ]);
    }

    public function table(Columns $coupon): Table
    {
        return Table::make([
            TextColumn::make($coupon->code)->searchable(),
            TextColumn::make($coupon->percent_off)->suffix('%'),
        ]);
    }

    public function tenantOwnershipRelationship(Columns $coupon): Relation
    {
        return $coupon->store;
    }
}
```

Halogen fills the column when a user creates a coupon. The user can't choose it, so the panel's test fails if a form field writes it.

### Through a parent

Some records have no column of their own. When a customer uses a coupon, that use belongs to the coupon, and the coupon belongs to the store. In this case, return the relation to the parent:

```php title="app/Admin/RedemptionResource.php"
use App\Models\Redemption;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Redemption> */
final class RedemptionResource extends Resource
{
    public function recordTitle(Columns $redemption): Column
    {
        return $redemption->customer_email;
    }

    public function form(Columns $redemption): Form
    {
        return Form::make([
            Select::relationship($redemption->coupon->code)->required(),
            TextInput::make($redemption->customer_email)->email()->required(),
        ]);
    }

    public function table(Columns $redemption): Table
    {
        return Table::make([
            TextColumn::make($redemption->customer_email),
        ]);
    }

    public function tenantOwnershipRelationship(Columns $redemption): Relation
    {
        return $redemption->coupon;
    }
}
```

The parent needs a resource in the same panel, which says who owns it.

### By several stores

A supplier may deliver to two of your stores, but not to the third. If a pivot table links the records to the stores, return that relation:

```php title="app/Admin/SupplierResource.php"
use App\Models\Supplier;
use Halogen\Eloquent\Column;
use Halogen\Eloquent\Columns;
use Halogen\Eloquent\Relation;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Supplier> */
final class SupplierResource extends Resource
{
    public function recordTitle(Columns $supplier): Column
    {
        return $supplier->name;
    }

    public function form(Columns $supplier): Form
    {
        return Form::make([
            TextInput::make($supplier->name)->required()->maxLength(255),
            TextInput::make($supplier->email)->email()->required(),
        ]);
    }

    public function table(Columns $supplier): Table
    {
        return Table::make([
            TextColumn::make($supplier->name)->searchable(),
            TextColumn::make($supplier->email),
        ]);
    }

    public function tenantOwnershipRelationship(Columns $supplier): Relation
    {
        return $supplier->stores;
    }
}
```

Halogen links a supplier that a user creates to the current store. If a hook already linked it, Halogen doesn't do it again.

### By every store

If all stores share the same records, such as the categories, return `false` from `isScopedToTenant`:

```php title="app/Admin/CategoryResource.php"
public function isScopedToTenant(): bool
{
    return false;
}
```

:::warning
Every store then sees and changes the same records. The resource's policy and query still apply.
:::

### From another service

A resource that [reads from another service](../resources/custom-data-sources.md) has no query for Halogen to limit. Read the current store's key in your code, and only return its records.

## Checking unique values

Two stores may both have a coupon named `WELCOME10`. The `unique` rule of a field only looks at the current store, also in the form of a [relation manager](../resources/managing-relationships.md). Match it in your database, with a unique index on `store_id` and `code` together.

The rule also works for records that belong to several stores, or to a store through a parent. It then looks at the records of the current store.

## Working outside a request

A queued action, an import or an export remembers the store it was started from. So does a job that your own code dispatches from a page.

A command or a scheduled task has no store. Enter each store using the `run` method of `CurrentTenant`. It takes the panel's ID, the store and your code:

```php title="app/Console/Commands/CouponCounts.php"
use App\Admin\CouponResource;
use App\Models\Store;
use Halogen\Tenancy\CurrentTenant;
use Illuminate\Console\Command;

final class CouponCounts extends Command
{
    protected $signature = 'coupons:count';

    public function handle(CurrentTenant $current): void
    {
        foreach (Store::query()->get() as $store) {
            $count = $current->run('admin', $store, fn (): int => app(CouponResource::class)->scopedQuery()->count());
            $this->line("{$store->name}: {$count}");
        }
    }
}
```

:::warning
A query on your model isn't limited to the current store, also inside the panel. Start from the resource's [scoped query](authorization.md#reuse-the-scope-in-your-own-code) instead.
:::

[Testing Actions & Accounts](../testing/actions-and-accounts.md) shows how to check that one store can't reach the records of another.

A panel with tenants can't be [open to guests](authorization.md#guest-access), as a guest belongs to no store.

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Tenant | `tenant` | Choose the model that the panel is split by. |
| Address | `tenant`, `tenantRoutePrefix` | Choose the column and the word in the address. |

| Middleware | `tenantMiddleware` | Run code once the tenant is known. |
| Outside a request | `CurrentTenant::run` | Enter a tenant from a command. |

These belong to your models:

| Option | Method | Does |
|---|---|---|
| Name and logo | `tenantName`, `tenantAvatarUrl` | Show the tenant in the menu. |
| Membership | `panelTenants`, `canAccessTenant` | List a user's tenants, and check one. |
| First tenant | `defaultTenant` | Choose the tenant that opens after login. |

These belong to a resource:

| Option | Method | Does |
|---|---|---|
| Owner | `tenantOwnershipRelationship` | Say how a record belongs to a tenant. |
| Shared | `isScopedToTenant` | Share the records between all tenants. |

And these you may call in your own code:

| Option | Method | Does |
|---|---|---|
| Key | `CurrentTenant::get` | Read the current tenant's key. |

| Address | `CurrentTenant::url` | Get a tenant's address in the panel. |
