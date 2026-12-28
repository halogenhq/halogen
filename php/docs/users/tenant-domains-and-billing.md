# Tenant Domains & Billing

Let users open and edit their stores, give each store its own domain, and ask it to subscribe.

## Introduction

Once your panel has [tenants](tenancy.md), such as the stores of our shop, a menu shows the current store and lets users switch to another. You may add your own links to it using the `tenantMenuItems` method. Create each link with `MenuItem::make`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\Store;
use Halogen\Navigation\MenuItem;
use Halogen\Schema\Icon;

->tenant(Store::class)
->tenantMenuItems([
    MenuItem::make('Storefront')
        ->url('https://shop.example.com')
        ->openUrlInNewTab()
        ->icon(Icon::Store),
]);
```

You may also add a page to open a store, a page to edit it, a domain for each store, and a subscription.

## The tenant menu

When a user switches to another store, they stay on the same page. If they were looking at a single record, they go to its list instead, because the record belongs to the first store.

### Running an action from the menu

An item may also run a [panel action](../actions/index.md), such as one that refreshes the storefront. Create it with `MenuItem::action`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Actions\RefreshStorefront;
use App\Models\Store;
use Halogen\Navigation\MenuItem;

->tenant(Store::class)
->tenantMenuItems([MenuItem::action(RefreshStorefront::class)]);
```

Users who may not run the action don't see it. Two actions in this menu can't have the same name, and a link always needs an address.

To show your own component around the menu, use the [render hooks](../customization/render-hooks.md) `RenderHook::TenantMenuBefore` and `RenderHook::TenantMenuAfter`. To show it inside, use `RenderHook::TenantMenuItemsBefore` and `RenderHook::TenantMenuItemsAfter`.

### Labelling the current store

You may show a short line above the store's name by adding a `currentTenantLabel` method to your store, which implements `HasCurrentTenantLabel`:

```php title="app/Models/Store.php"
use Halogen\Tenancy\HasCurrentTenantLabel;
use Halogen\Tenancy\Tenant;
use Illuminate\Database\Eloquent\Model;

final class Store extends Model implements HasCurrentTenantLabel, Tenant
{
    public function tenantName(): string
    {
        return $this->name;
    }

    public function currentTenantLabel(): string
    {
        return 'Current store';
    }
}
```

### Hiding the other stores

If your users shouldn't switch from this menu, use `withoutTenantSwitcher`. The menu keeps the current store and your own items:

```php title="app/Providers/AdminPanelProvider.php"
->tenant(Store::class)
->withoutTenantSwitcher();
```

To remove the whole menu, use `withoutTenantMenu`:

```php title="app/Providers/AdminPanelProvider.php"
->tenant(Store::class)
->withoutTenantMenu();
```

Neither method takes access away. A user may still open their other stores by address.

## Opening a new store

You may let users open a store themselves. Create the page with this command:

```sh
php artisan make:halogen-page RegisterStore --tenant-registration
```

If your panel has no tenant yet, add `--model=Store`. Then write the form, and save the store:

```php title="app/Admin/Pages/RegisterStorePage.php"
use App\Models\Store;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Tenancy\CurrentTenant;
use Halogen\Tenancy\ReservedSlug;
use Illuminate\Support\Facades\Auth;
use Illuminate\Support\Facades\DB;

/** @extends FormPage<RegisterStoreData> */
#[Slug('new')]
final class RegisterStorePage extends FormPage
{
    protected string $data = RegisterStoreData::class;

    public function __construct(private readonly CurrentTenant $current) {}

    public function title(): string
    {
        return 'Open a store';
    }

    public function ability(): string
    {
        return 'create-store';
    }

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
            TextInput::make($data->slug)
                ->required()
                ->regex('^[a-z0-9]+(?:-[a-z0-9]+)*$')
                ->maxLength(255)
                ->uniqueIn((new Columns(Store::class))->slug)
                ->rules([new ReservedSlug]),
        ]);
    }

    public function submit(RegisterStoreData $data): void
    {
        DB::transaction(function () use ($data): void {
            $store = Store::query()->forceCreate(['name' => $data->name, 'slug' => $data->slug]);
            $store->users()->attach(Auth::user());
        });
    }

    public function redirectUrl(RegisterStoreData $data): string
    {
        return $this->current->url(Store::query()->where('slug', $data->slug)->sole());
    }
}
```

```php title="app/Admin/Pages/RegisterStoreData.php" preview="A form with a Name field and a Slug field, both required."
use Halogen\Action\Input;

final readonly class RegisterStoreData implements Input
{
    public function __construct(public string $name = '', public string $slug = '') {}
}
```

This page is outside any store, at `/admin/new` in this example. When you write yours, take care of these:

- The slug becomes part of the address, so it must be unique. This form only accepts small letters, digits and dashes.
- The panel uses some words for addresses of its own, such as `new` and `login`. The `ReservedSlug` rule refuses them, whatever their capitals. You may pass it a message of your own. It doesn't know the routes that you add yourself.
- The ability, `create-store` here, decides who may open a store. Define it with [Laravel's gate](index.md#panel-access). Until you do, nobody may.
- Add the user to the store before you send them there with `CurrentTenant::url`. Otherwise they get a `404`.

## Editing the current store

The page that edits a store works the same way. Create it with `--tenant-profile`, and load the store that the user is working in:

```php title="app/Admin/Pages/EditStoreProfilePage.php"
use App\Models\Store;
use Halogen\Attributes\Slug;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Tenancy\CurrentTenant;
use LogicException;

/** @extends FormPage<EditStoreProfileData> */
#[Slug('store')]
final class EditStoreProfilePage extends FormPage
{
    protected string $data = EditStoreProfileData::class;

    public function __construct(private readonly CurrentTenant $current) {}

    public function title(): string
    {
        return 'Store profile';
    }

    public function ability(): string
    {
        return 'update-store';
    }

    public function form(Columns $data): Form
    {
        return Form::make([
            TextInput::make($data->name)->required()->maxLength(255),
        ]);
    }

    public function mount(): EditStoreProfileData
    {
        return new EditStoreProfileData(name: $this->store()->name);
    }

    public function submit(EditStoreProfileData $data): void
    {
        $this->store()->forceFill(['name' => $data->name])->save();
    }

    private function store(): Store
    {
        $store = $this->current->get();

        return $store instanceof Store ? $store : throw new LogicException('The page belongs to a store.');
    }
}
```

### Adding both pages to the panel

Register the pages using `tenantRegistration` and `tenantProfile`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\EditStoreProfilePage;
use App\Admin\Pages\RegisterStorePage;

->tenant(Store::class)
->tenantRegistration(RegisterStorePage::class)
->tenantProfile(EditStoreProfilePage::class);
```

The tenant menu links to each page for the users who may open it. The pages don't appear in the sidebar. Give the store's page another slug than the user's [profile](profile.md).

## Giving each store a domain

You may give each store its own address, such as `audio.shop.example.com`, instead of putting it in the path. Pass the pattern to `tenantDomain`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Models\Store;

->tenant(Store::class)
->tenantDomain('{tenant}.shop.example.com');
```

The pattern is a host with at least two parts, without `https://` or a port. One whole part must be `{tenant}`, so `shop-{tenant}.example.com` doesn't work. Halogen replaces it with the store's route key, so you can't also use `tenantRoutePrefix` or choose another column for the address.

Write each store's route key in lowercase letters, digits and hyphens, since it becomes part of a host. A store with another key, such as `Audio`, has no address, so nobody can open it in the panel.

You then need to prepare your server:

- Point the DNS of every store to your application, and serve them over TLS.
- Set `APP_URL` to the main address, such as `https://shop.example.com`. The login page and the page that opens a store stay there, unless the panel has a `domain` of its own.
- Set `SESSION_DOMAIN` to `.shop.example.com`, so a user stays logged in on every store.

Your application should also refuse hosts that it doesn't know. Write a pattern that matches the main host and the stores:

```php title="bootstrap/app.php"
use Illuminate\Foundation\Application;
use Illuminate\Foundation\Configuration\Middleware;

return Application::configure(basePath: dirname(__DIR__))
    ->withRouting(health: '/up')
    ->withMiddleware(function (Middleware $middleware): void {
        $middleware->trustHosts(at: ['^(.+\.)?shop\.example\.com$'], subdomains: false);
    })
    ->withExceptions()
    ->create();
```



:::warning
Only share the session cookie between hosts that you control.
:::

## Asking for a subscription

### Adding a billing page

If your stores pay to use the panel, write a billing provider. It sends users to your payment service, and says whether their store has an active subscription:

```php title="app/Billing/Subscriptions.php"
use App\Models\Store;
use App\Models\Subscription;
use Halogen\Tenancy\BillingProvider;
use Illuminate\Database\Eloquent\Model;
use Illuminate\Http\RedirectResponse;
use Illuminate\Http\Request;

/** @implements BillingProvider<Store> */
final class Subscriptions implements BillingProvider
{
    public function billing(Request $request, Model $store): RedirectResponse
    {
        return redirect()->away("https://billing.example.com/portal/{$store->slug}");
    }

    public function isSubscribed(Model $store): bool
    {
        return Subscription::query()->whereBelongsTo($store)->where('ends_at', '>', now())->exists();
    }
}
```

Halogen calls the `billing` method when a user opens the billing page. It calls `isSubscribed` before it opens a page that needs a subscription.

Pass the provider to the panel using `tenantBillingProvider`:

```php title="app/Providers/AdminPanelProvider.php"
use App\Billing\Subscriptions;

->tenant(Store::class)
->tenantBillingProvider(Subscriptions::class);
```

The tenant menu then has a **Billing** item. The page is at `billing` under the store's address, and you may change that using `tenantBillingRouteSlug`:

```php title="app/Providers/AdminPanelProvider.php"
->tenant(Store::class)
->tenantBillingProvider(Subscriptions::class)
->tenantBillingRouteSlug('subscription');
```

Use a single word of letters, digits, dashes and underscores that no page or resource uses yet.

### Closing the panel until a store pays

By default, a store may use the panel without a subscription. To change that, use `requiresTenantSubscription`:

```php title="app/Providers/AdminPanelProvider.php"
->tenant(Store::class)
->tenantBillingProvider(Subscriptions::class)
->requiresTenantSubscription();
```

If a store hasn't paid, its users can't open a page, save or run an action. Halogen sends them to the billing page with a `303` redirect and a message that says why. A JSON request gets a `402`. So does a request to the [HTTP API](../ai-and-api/http-api.md). A tool of the [MCP server](../ai-and-api/mcp-server.md) or the assistant gives the error `subscription_required`.

The billing page, logout, both profiles and the actions of the tenant menu stay open.

### Choosing which pages need it

A resource or a page may decide for itself. In this example, returning `false` from `requiresTenantSubscription` keeps the categories open to every store:

```php title="app/Admin/CategoryResource.php"
public function requiresTenantSubscription(): bool
{
    return false;
}
```

To sell only some pages, leave the panel open and return `true` on those. A page has the same method. If it returns `null`, the panel decides.

As soon as one of them says yes or no, the panel needs a billing provider.

## Available methods

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Menu items | `tenantMenuItems` | Add links and actions to the tenant menu. |
| Menu | `withoutTenantSwitcher`, `withoutTenantMenu` | Hide the other tenants, or the whole menu. |
| Pages | `tenantRegistration`, `tenantProfile` | Let users open a tenant and edit it. |
| Domain | `tenantDomain` | Give each tenant its own host. |
| Billing page | `tenantBillingProvider`, `tenantBillingRouteSlug` | Add the page and choose its address. |
| Subscription | `requiresTenantSubscription` | Close the panel until a tenant pays. |

These belong to your own code:

| Option | Method | Does |
|---|---|---|
| Label | `currentTenantLabel` | Show a line above the tenant's name. |
| Billing | `billing`, `isSubscribed` | Answer the billing page, and say who has paid. |
| Reserved words | `ReservedSlug` | Check a slug against the words that the panel uses. |
| One page | `requiresTenantSubscription` | Decide for one resource or page. |
