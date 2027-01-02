# Custom Pages

Build a settings page from fields, tables and widgets, or draw a page of your own.

## Introduction

Not every page is a list of records. A page may hold a form, a table or a report, such as the settings of a store. You build it from the same fields, tables and widgets as a resource, so you don't write any frontend code.

This command creates a page with a form:

```bash
php artisan make:halogen-page Settings --form
```

If the page only shows values, use `--read-only` instead of `--form`. To create it in another panel, add `--panel=warehouse`.

In our store, everyone on the team may read the settings, and admins may change them:

```php title="app/Admin/Pages/SettingsPage.php"
use App\Models\Setting;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Section;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Schema\Icon;

/** @extends FormPage<StoreSettings> */
#[Navigation(icon: Icon::Settings)]
final class SettingsPage extends FormPage
{
    protected string $data = StoreSettings::class;

    public function ability(): string
    {
        return 'open-admin';
    }

    public function submitAbility(): string
    {
        return 'change-settings';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            Section::make('Store')->aside()->schema([
                TextInput::make($settings->store_name)->required()->maxLength(100),
                TextInput::make($settings->support_email)->email()->required(),
            ]),
            Section::make('Shipping')->aside()->schema([
                TextInput::make($settings->free_shipping_threshold)
                    ->label('Free shipping from')
                    ->numeric()
                    ->nullable()
                    ->prefix('$')
                    ->minValue(0)
                    ->helperText('Leave it empty when shipping is never free.'),
            ]),
        ]);
    }

    public function mount(): StoreSettings
    {
        $setting = Setting::current();

        return new StoreSettings($setting->store_name, $setting->support_email, $setting->free_shipping_threshold);
    }

    public function submit(StoreSettings $data): void
    {
        Setting::current()->forceFill([
            'store_name' => $data->store_name,
            'support_email' => $data->support_email,
            'free_shipping_threshold' => $data->free_shipping_threshold,
        ])->save();
    }
}
```

```php title="app/Admin/Pages/StoreSettings.php"
use Halogen\Action\Input;

final readonly class StoreSettings implements Input
{
    public function __construct(
        public string $store_name,
        public string $support_email,
        public ?string $free_shipping_threshold,
    ) {}
}
```

The abilities belong to your [policies and gates](../users/policies.md). The page asks for `open-admin`, which opens the panel, and a save asks for `change-settings`. Define the second one in your own provider:

```php title="app/Providers/AppServiceProvider.php" preview="A settings form with a Store section holding a store name and a support email, and a Shipping section holding a dollar amount."
use App\Models\User;
use Illuminate\Auth\Access\Response;
use Illuminate\Support\Facades\Gate;
use Illuminate\Support\ServiceProvider;

final class AppServiceProvider extends ServiceProvider
{
    public function boot(): void
    {
        Gate::define('change-settings', fn (User $user): Response => $user->isAdmin()
            ? Response::allow()
            : Response::deny("Only an admin changes the store's settings."));
    }
}
```

A panel that [discovers `app/Admin`](index.md#adding-pages-to-a-panel) finds the page by itself. In any other panel, register it with `pages`. It gets an address and an item in the sidebar, both named after the page.

For settings that your code reads in one call, use the [Settings plugin](https://halogenhq.dev/plugins/settings). It saves them in one table, and your team edits each group on a page.

To scan a barcode into a field, or to open a record by its code, use the [Barcodes plugin](https://halogenhq.dev/plugins/barcodes). It also prints labels.

If you need something that fields can't do, such as shipping an order with one scan, you may [draw the page yourself](#custom-pages).

## Building the form

The form belongs to a class of your own, with one constructor parameter or public property for each field. The page works in three steps:

1. `form` lists the fields. You may use every [field and layout](../forms/index.md) that a resource has.
2. `mount` returns the values that the form starts with. Without it, the fields start with their defaults.
3. `submit` receives the values once they are valid, and saves them in a database transaction. Its parameter names your own class.

Without `submit`, the form is read-only and has no button. Such a page extends `Page` instead of `FormPage`.

After a save, the user sees "Saved" and stays on the page. You may show another message by returning a `Notification` from `submit`. If you throw an error that is meant for the user, such as a `409` with a message, they see that message and keep what they typed.

### Leading to another page after a save

You may send the user to another page once they have saved. Add a `redirectUrl` method, which receives the submitted values and returns the address. In this example, they go to the list of products:

```php title="app/Admin/Pages/ReceiveStockPage.php"
use App\Admin\ProductResource;

public function redirectUrl(Arrival $data): string
{
    return ProductResource::indexUrl();
}
```

### Choosing related records and checking unique values

A page isn't tied to a model, so Halogen can't tell which table a field belongs to. For a value that must be unique, name the column using `uniqueIn`. To let the user choose a [related record](../forms/relationship-select.md), pass its model and the column to show to `Select::records`:

```php title="app/Admin/Pages/Arrival.php"
use Halogen\Action\Input;

final readonly class Arrival implements Input
{
    public function __construct(
        public string $name,
        public string $sku,
        public int $category_id,
        public string $price,
    ) {}
}
```

```php title="app/Admin/Pages/ReceiveStockPage.php"
use App\Models\Category;
use App\Models\Product;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\Select;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Notification;
use Halogen\Schema\Icon;
use Halogen\Schema\Status;
use Illuminate\Support\Str;

/** @extends FormPage<Arrival> */
#[Navigation(icon: Icon::PackagePlus)]
final class ReceiveStockPage extends FormPage
{
    protected string $data = Arrival::class;

    public function ability(): string
    {
        return 'create';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function form(Columns $arrival): Form
    {
        $product = new Columns(Product::class);

        return Form::make([
            TextInput::make($arrival->name)->required()->maxLength(255),
            TextInput::make($arrival->sku)->label('SKU')->required()->maxLength(32)->uniqueIn($product->sku),
            Select::records($arrival->category_id, Category::class, fn (Columns $category) => $category->name)
                ->label('Category')
                ->required(),
            TextInput::make($arrival->price)->numeric()->prefix('$')->required()->minValue(0),
        ]);
    }

    public function submit(Arrival $data): Notification
    {
        (new Product)->forceFill([
            'category_id' => $data->category_id,
            'name' => $data->name,
            'slug' => Str::slug($data->name),
            'sku' => $data->sku,
            'price' => $data->price,
        ])->save();

        return Notification::make('Product received.')->status(Status::Success);
    }
}
```

The panel must have a resource for the related records, categories in this case. If only some rows count for the unique check, use `uniqueInWhere`.

You may search in such a select. You can't create or edit an option from it, or choose from a table, because `createOptionForm`, `editOptionForm` and `tableSelect` don't work on a page.

## Choosing who may open and save

The access rule that `ability` names decides who may open the page. Users it refuses don't see the item in the sidebar, and get a `403` response if they open the address.

By default, everyone who may open the page may also save it. To limit that, use `submitAbility`, as the settings page above does. Other users then see the values without being able to change them, with your message above the form. Halogen checks the rule again when the form is sent.

If a policy holds the ability, name its model in `abilityModel`. The page that receives stock does this: it asks the policy of `Product` for `create`.

## Saving safely

### Noticing changes by someone else

Two admins may have the settings open at the same time. By default, the last one to save wins. To avoid that, return a value that changes with every save from `version`, such as the time of the last update:

```php title="app/Admin/Pages/SettingsPage.php"
use App\Models\Setting;

public function version(): string
{
    return (string) Setting::query()->lockForUpdate()->firstOrFail()->updated_at;
}
```

If someone else saved in the meantime, Halogen writes nothing. The form takes over the other person's changes and asks the user to choose where both changed the same field.

Halogen reads the version again inside a database transaction. Lock the row there, as this example does, so that a second save waits for the first.

### Keeping loading and saving together

If a page has a lot of code for loading and saving, you may move that code into a store. The page then only says what users see.

Our store takes payments with a secret key, so the database keeps it encrypted:

```php title="app/Models/Setting.php"
use Illuminate\Database\Eloquent\Attributes\Hidden;
use Illuminate\Database\Eloquent\Model;

#[Hidden(['payment_gateway_key'])]
final class Setting extends Model
{
    public static function current(): self
    {
        return self::query()->firstOrFail();
    }

    protected function casts(): array
    {
        return [
            'free_shipping_threshold' => 'decimal:2',
            'payment_gateway_key' => 'encrypted',
        ];
    }
}
```

The store is a plain class. Laravel's container gives it to the page's constructor, so the page's `mount`, `version` and `submit` only call it:

```php title="app/Admin/Pages/StoreSettings.php"
use Halogen\Action\Input;

final readonly class StoreSettings implements Input
{
    public function __construct(
        public string $store_name,
        public string $support_email,
        public ?string $payment_gateway_key = null,
    ) {}
}
```

```php title="app/Admin/Pages/SettingsStore.php"
use App\Models\Setting;

final class SettingsStore
{
    public function load(): StoreSettings
    {
        $setting = Setting::current();

        return new StoreSettings($setting->store_name, $setting->support_email);
    }

    public function version(): string
    {
        return (string) Setting::query()->lockForUpdate()->firstOrFail()->updated_at;
    }

    public function save(StoreSettings $settings): void
    {
        $setting = Setting::current()->forceFill([
            'store_name' => $settings->store_name,
            'support_email' => $settings->support_email,
        ]);
        if ($settings->payment_gateway_key !== null) {
            $setting->forceFill(['payment_gateway_key' => $settings->payment_gateway_key]);
        }
        $setting->save();
    }
}
```

```php title="app/Admin/Pages/SettingsPage.php"
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\FormPage;
use Halogen\Schema\Icon;

/** @extends FormPage<StoreSettings> */
#[Navigation(icon: Icon::Settings)]
final class SettingsPage extends FormPage
{
    protected string $data = StoreSettings::class;

    public function __construct(private readonly SettingsStore $store) {}

    public function ability(): string
    {
        return 'open-admin';
    }

    public function submitAbility(): string
    {
        return 'change-settings';
    }

    public function form(Columns $settings): Form
    {
        return Form::make([
            TextInput::make($settings->store_name)->required()->maxLength(100),
            TextInput::make($settings->support_email)->email()->required(),
            TextInput::make($settings->payment_gateway_key)
                ->nullable()
                ->password()
                ->helperText('Leave it blank to keep the current key.'),
        ]);
    }

    public function mount(): StoreSettings
    {
        return $this->store->load();
    }

    public function version(): string
    {
        return $this->store->version();
    }

    public function submit(StoreSettings $data): void
    {
        $this->store->save($data);
    }
}
```

The page never loads the key, so the browser doesn't receive it. The field is empty when the form opens, and `save` keeps the current key when the field comes back empty.

## Adding a table

A page may show a list below its form. In this example, the page has no form at all, and lists the products that are running out:

```php title="app/Admin/Widgets/LowStock.php"
use App\Admin\ProductResource;
use App\Models\Product;
use Halogen\Eloquent\Columns;
use Halogen\Widgets\Context;
use Halogen\Widgets\TableWidget;
use Halogen\Widgets\WidgetTable;
use Illuminate\Database\Eloquent\Builder;

/** @extends TableWidget<Product> */
final class LowStock extends TableWidget
{
    protected string $resource = ProductResource::class;

    public function heading(Context $context): string
    {
        return 'Products to reorder';
    }

    public function content(Context $context, WidgetTable $table, Columns $product): WidgetTable
    {
        return $table
            ->columns(['name', 'stock'])
            ->queryUsing(fn (Builder $products): Builder => $products->where('stock', '<', 10))
            ->defaultSort($product->stock);
    }
}
```

```php title="app/Admin/Pages/LowStockPage.php"
use App\Admin\Widgets\LowStock;
use App\Models\Product;
use Halogen\Action\NoInput;
use Halogen\Attributes\Navigation;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Page;
use Halogen\Schema\Icon;

/** @extends Page<NoInput> */
#[Navigation(icon: Icon::PackageMinus)]
final class LowStockPage extends Page
{
    protected string $data = NoInput::class;

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Product::class;
    }

    public function form(Columns $input): Form
    {
        return Form::make([]);
    }

    public function footerWidgets(): array
    {
        return [LowStock::class];
    }
}
```

The page shows the table of the product resource as a [widget](../widgets/index.md) below the form. You may choose the `columns`, narrow the records with `queryUsing` and set a `defaultSort`. The rows have no actions unless you turn them on with `recordActions`. Users who may not list products don't see it.

If your rows come from another service, pass a [custom data source](../tables/custom-data.md) to the page, by returning its class from `table`.

## Adding widgets

You may show [widgets](../widgets/index.md) above and below the content using `headerWidgets` and `footerWidgets`:

```php title="app/Admin/Pages/SettingsPage.php"
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\ShopOverview;

public function headerWidgets(): array
{
    return [ShopOverview::class];
}

public function footerWidgets(): array
{
    return [OrdersByStatus::class];
}
```

## Adding buttons to the header

You may put [actions](../actions/index.md) beside the title using `headerActions`. An action has its own access rule. Here, only admins may clear the cache, and they confirm it first:

```php title="app/Admin/Pages/SettingsPage.php"
public function headerActions(): array
{
    return [ClearCache::class];
}
```

```php title="app/Admin/Pages/ClearCache.php"
use Halogen\Action\ActionResult;
use Halogen\Action\Definition;
use Halogen\Action\PageAction;
use Halogen\Schema\Icon;
use Illuminate\Support\Facades\Cache;

final class ClearCache extends PageAction
{
    public function ability(): string
    {
        return 'clear-cache';
    }

    public function definition(Definition $action): Definition
    {
        return $action->label('Clear the cache')->icon(Icon::RefreshCw)->requiresConfirmation();
    }

    public function handle(): ActionResult
    {
        Cache::flush();

        return ActionResult::success('The cache was cleared.');
    }
}
```

## Changing the texts

Three texts of the page may depend on the user and on the saved values:

- `title` sets the title, which is otherwise the page's name. The sidebar item shows it too, unless you set `navigationLabel`.
- `subheading` adds a line below it.
- `submitLabel` changes the button, which otherwise says "Save changes".

In this example, the title has the name of the store, and staff see whom to ask:

```php title="app/Admin/Pages/SettingsPage.php"
use App\Models\Setting;
use Illuminate\Support\Facades\Auth;

public function title(): string
{
    return Setting::current()->store_name.' settings';
}

public function navigationLabel(): string
{
    return 'Settings';
}

public function subheading(): ?string
{
    return Auth::user()?->isAdmin() ? null : 'Ask an admin to change these.';
}

public function submitLabel(): string
{
    return 'Save the settings';
}
```

## Changing the address, item and width

You may set the address of the page, how its sidebar item looks and how wide it is:

```php title="app/Admin/Pages/SettingsPage.php"
use Halogen\Schema\Icon;
use Halogen\Schema\Width;

public function slug(): string
{
    return 'store';
}

public function title(): string
{
    return 'Store settings';
}

public function maxContentWidth(): Width
{
    return Width::ThreeXl;
}

public function navigationLabel(): string
{
    return 'Store';
}

public function navigationIcon(): Icon
{
    return Icon::Store;
}

public function navigationGroup(): string
{
    return 'Catalog';
}

public function navigationSort(): int
{
    return 9;
}
```

These options work as they do for a resource. The [navigation page](navigation.md) explains groups, [clusters](navigation.md#clusters), counts and hiding an item. The [appearance page](appearance.md#layout) explains widths.

A count on the item comes from [`navigationBadge`](navigation.md#showing-a-count). A page may also have a `navigationParentItem` and a `navigationActiveIcon`.

If your panel keeps an [activity log](../resources/activity-log.md), it records each save that changes a field. To leave the page out, return `false` from `hasActivityLog`.

If your panel is for paying tenants, you may keep the page for those with a [subscription](../users/tenant-domains-and-billing.md). Return `true` from `requiresTenantSubscription`. Return `false` to open a page to everyone in a panel that requires one.

Your team may also [discuss a page](collaboration.md#discussions).

## Drawing the page yourself

If fields aren't enough, you may write the page as a component of your own, in the framework of [your panel's renderer](../getting-started/installation.md#choosing-a-renderer). The server still decides who may open it and what data it receives. This command creates both parts:

```bash
php artisan make:halogen-page ScanToShip --custom
```

With `--element`, you get a [custom element](../customization/custom-elements.md) instead of a component for the panel's renderer.

In this example, a packer scans a parcel and the page ships the order:

```php title="app/Admin/Pages/ScanToShipPage.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use App\Http\Controllers\ShipScanned;
use App\Models\Order;
use Halogen\Attributes\Navigation;
use Halogen\CustomPage;
use Halogen\Schema\Icon;
use Illuminate\Http\Request;

#[Navigation(icon: Icon::ScanBarcode, group: 'Sales')]
final class ScanToShipPage extends CustomPage
{
    public function __construct(private readonly OrderResource $orders) {}

    public function ability(): string
    {
        return 'viewAny';
    }

    public function abilityModel(): string
    {
        return Order::class;
    }

    public function title(): string
    {
        return 'Scan to ship';
    }

    public function component(): string
    {
        return 'ScanToShip';
    }

    public function props(Request $request): array
    {
        $shipped = $this->orders->scopedQuery()
            ->where('status', OrderStatus::Shipped)
            ->where('shipped_at', '>=', now()->subHours(12))
            ->latest('shipped_at')
            ->get();

        return [
            'shipped' => $shipped->map(fn (Order $order): array => [
                'number' => $order->number,
                'shippingCountry' => $order->shipping_country,
            ]),
            'shipUrl' => self::handlerUrl('ship'),
        ];
    }

    public function handlers(): array
    {
        return ['ship' => ShipScanned::class];
    }
}
```

```php title="app/Http/Controllers/ShipScanned.php"
use App\Admin\OrderResource;
use App\Enums\OrderStatus;
use Illuminate\Http\JsonResponse;
use Illuminate\Http\Request;
use Illuminate\Support\Facades\Gate;

final class ShipScanned
{
    public function __invoke(Request $request, OrderResource $orders): JsonResponse
    {
        $request->validate(['number' => ['required', 'string']]);
        $number = (string) $request->string('number');
        $order = $orders->scopedQuery()->where('number', $number)->first()
            ?? abort(404, "No order #{$number}.");
        Gate::authorize('ship', $order);

        $order->forceFill(['status' => OrderStatus::Shipped, 'shipped_at' => now()])->save();

        return response()->json(['message' => "Order #{$order->number} shipped."]);
    }
}
```

The page has a component, an access rule and `props`, the data that the component receives. Its address and title come from its name, like those of any page. If your panel doesn't [discover it](index.md#adding-pages-to-a-panel), register it with `pages`.

The sidebar options are the ones above.

A page you draw also has `maxContentWidth`, `navigationBadge` and `headerActions`. For a page that needs a paying tenant, return `true` from `requiresTenantSubscription`.

### Answering the component

A handler answers what the component sends. In the example above, `ShipScanned` is one.

It is a controller with an `__invoke` method, so it receives the request and returns a response like any other in your application. You add it to the page in `handlers`, under the name it has in the address.

This one is at `/admin/scan-to-ship/ship`. Write the name in lowercase, with hyphens between words. You can't use `actions`, because the header actions have that address.

Halogen checks that the user may open the page before the handler runs. Validate the input yourself, as this one does. If the input isn't valid, Laravel answers with a `422`.

:::warning
Halogen doesn't know which record your handler changes. Find the record within the user's scope and check the policy before you write, as this example does.
:::

Send the handler's address to the component as part of its data. You get it from the page's `handlerUrl` method.

### Reading the address

You may read values from the query string, such as a period to report on. Your `props` method receives the request, so read them there. Keep the values within limits, since anyone can edit an address:

```php title="app/Admin/Pages/ScanToShipPage.php"
public function props(Request $request): array
{
    $hours = min(max($request->integer('hours', 12), 1), 72);
    $shipped = $this->orders->scopedQuery()
        ->where('status', OrderStatus::Shipped)
        ->where('shipped_at', '>=', now()->subHours($hours))
        ->latest('shipped_at')
        ->get();

    return [
        'shipped' => $shipped->map(fn (Order $order): array => [
            'number' => $order->number,
            'shippingCountry' => $order->shipping_country,
        ]),
        'shipUrl' => self::handlerUrl('ship'),
    ];
}
```

### Writing the component

Register the component under the name that the page gives. Don't start the name with `Halogen/`, which is for Halogen's own pages. You write this in the [frontend module](../customization/custom-components.md) of your application:

```ts title="resources/js/halogen-extensions.ts" tab="React" tab-group="renderer"
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Svelte" tab-group="renderer"
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship.svelte'));
```

```ts title="resources/js/halogen-extensions.ts" tab="Vue" tab-group="renderer"
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship.vue'));
```

The panel also has to know which file holds the component. Name it once, using the `pages` method of an asset module:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Pages\ScanToShipPage;
use Halogen\AssetModule;

->pages([ScanToShipPage::class])
->assetModules([
    AssetModule::make('/build/halogen-extensions/extensions.js')->pages(['ScanToShip']),
]);
```

If no asset module names the component, the panel shows an error while `APP_DEBUG` is on.

The component finds your data under `props`, whose type comes from [the JSON Schema beside it](../customization/custom-components.md#draw). This one lists the orders that were shipped. To ship another, it would send the number to `props.shipUrl`:

```tsx title="resources/js/halogen/pages/scan-to-ship.tsx" tab="React" tab-group="renderer"
import type { CustomPage } from '@halogenhq/react';
import type { ScanToShipProps } from '../scan-to-ship.schema';

const ScanToShip: CustomPage<ScanToShipProps> = ({ props }) => (
    <ul>
        {props.shipped.map((order) => (
            <li key={order.number}>{order.number}</li>
        ))}
    </ul>
);

ScanToShip.layout = ({ title, maxContentWidth }) => ({
    title,
    maxContentWidth,
    breadcrumbs: [{ title }],
});

export default ScanToShip;
```

```svelte title="resources/js/halogen/pages/scan-to-ship.svelte" tab="Svelte" tab-group="renderer"
<script module lang="ts">
    import type { CustomPageProps } from '@halogenhq/core';
    import type { ScanToShipProps } from '../scan-to-ship.schema';

    export const layout = ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    });
</script>

<script lang="ts">
    let { props }: CustomPageProps<ScanToShipProps> = $props();
</script>

<ul>
    {#each props.shipped as order (order.number)}
        <li>{order.number}</li>
    {/each}
</ul>
```

```vue title="resources/js/halogen/pages/scan-to-ship.vue" tab="Vue" tab-group="renderer"
<script setup lang="ts">
import type { CustomPageProps } from '@halogenhq/core';
import type { ScanToShipProps } from '../scan-to-ship.schema';

defineOptions({
    layout: ({ title, maxContentWidth }: CustomPageProps<ScanToShipProps>) => ({
        title,
        maxContentWidth,
        breadcrumbs: [{ title }],
    }),
});

defineProps<CustomPageProps<ScanToShipProps>>();
</script>

<template>
    <ul>
        <li v-for="order in props.shipped" :key="order.number">{{ order.number }}</li>
    </ul>
</template>
```

Then build the module:

```bash
npm run build:halogen
```

The panel shows the sidebar, the title and the header actions around your component. To change this frame, you may give the page a `layout` function. It receives the props of the page and returns the title. It may also return the breadcrumbs, the heading, the description, or buttons that go before the server's actions.

Each framework has its own place for the function:

- In React, it is a property of the component.
- In Vue, you set it with `defineOptions`.
- In Svelte, you export it from the `<script module>` block.
- A custom element sends a `halogen-layout` event instead, to change its breadcrumbs.

## Opening a page of plain HTML

You may already have a page that needs nothing of the panel, such as a board for the screen in the warehouse. To show it inside the panel, write a [custom element](../customization/custom-elements.md), which needs no build. To keep it as it is, serve it from a route of your application:

```php title="routes/web.php"
use Illuminate\Support\Facades\Route;

Route::view('/packing-board', 'packing-board')->middleware(['auth', 'can:open-admin']);
```

Your panel shares its users and sessions with your application, so someone who logged in to the panel opens this page without another login. The route asks for a login and then for the rule that opens the panel.

Keep the address outside the panel's path, as in `/packing-board` and not `/admin/packing-board`. Unless a link opens in a new tab, the panel opens an address below its path as one of its own pages. Then [add a link](navigation.md#adding-your-own-links) to the sidebar.

A guest goes to the route named `login`. If only the panel has a login page, send them there in `bootstrap/app.php`, where `admin` is the ID of your panel:

```php title="bootstrap/app.php"
use Illuminate\Foundation\Configuration\Middleware;

->withMiddleware(function (Middleware $middleware): void {
    $middleware->redirectGuestsTo(fn () => route('halogen.admin.login'));
});
```

:::warning
This page has neither the panel's sidebar nor its [content security policy](../production/security.md#csp). A [second factor](../users/multi-factor-authentication.md) that the panel requires, a [verified email address](../users/registration.md#email-verification) and the [limit on idle users](../users/login.md#idle-timeout) don't protect it either.
:::

If the page needs them, add its route to [the panel's own routes](index.md#adding-your-own-routes) instead. Then its address is below the panel's path, so open its link with `openUrlInNewTab`. The panel's policy applies to this page too, so an inline script or a `<style>` element needs [the nonce](../production/security.md#adding-a-script-or-style-of-your-own).

A page of your own may also send its content bit by bit, for a long report for example. Laravel calls this a [streamed response](https://laravel.com/docs/responses#streamed-responses).

## Available methods

These belong to a page made of fields, tables and widgets:

| Option | Method | Does |
|---|---|---|
| Page | `FormPage`, `Page`, `ability`, `abilityModel` | Declare the page and who may open it. |
| Form | `form` | List the fields. |
| Loading | `mount` | Return the values to start with. |
| Saving | `submit`, `submitAbility` | Save the values, and decide who may. |
| After a save | `redirectUrl` | Lead to another page. |
| Conflicts | `version` | Notice a save by someone else. |
| Store | a class in the page's constructor | Load, check and save in one place. |
| Table | `table`, or a table widget in `footerWidgets` | Show rows below the form. |
| Widgets | `headerWidgets`, `footerWidgets` | Show widgets around the content. |
| Actions | `headerActions` | Add buttons beside the title. |
| Texts | `title`, `subheading`, `submitLabel` | Change the title, the line below it and the button. |
| Address | `#[Slug]`, `slug`, `title`, `cluster` | Set the path and the name. |
| Item | `#[Navigation]`, `navigationLabel`, `navigationIcon`, `navigationGroup`, `navigationSort`, `navigationBadge`, `navigationParentItem`, `navigationActiveIcon`, `hasNavigation` | Arrange the [sidebar item](navigation.md). |
| Width | `maxContentWidth` | Limit the width of the content. |
| Activity log | `hasActivityLog` | Leave the page out. |
| Subscription | `requiresTenantSubscription` | Require one, or make an exception. |
| Discussion | `hasDiscussions`, `moderateDiscussionAbility` | Let users [discuss the page](collaboration.md#discussions). |
| Links | `url` | Link to the page. |

These belong to a page you draw yourself:

| Option | Method | Does |
|---|---|---|
| Component | `component` | Name the component to draw. |
| Access | `ability`, `abilityModel` | Decide who may open the page. |
| Data | `props` | Return the component's data. |
| Handlers | `handlers` | Answer the component's requests. |
| Handler links | `handlerUrl` | Return a handler's address. |
| Header and width | `headerActions`, `maxContentWidth` | Add buttons beside the title and limit the width. |
| Subscription | `requiresTenantSubscription` | Require one, or make an exception. |
| Asset module | `pages` | Name the components that a file holds. |
