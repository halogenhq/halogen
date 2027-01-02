# Building a Plugin

Put pages, buttons, widgets and settings in one plugin, and let each panel decide where they appear.

## Introduction

A plugin collects parts of a panel that belong together. Write one when more than one panel needs the same feature, or when you want to share it with other people.

A plugin receives the panel and calls the same methods on it as you do. If you know how to add something to your panel, you know how to add it in a plugin. A few settings, mostly about safety, are [left to the application](#changing-the-settings-of-the-panel).

This page builds Stock alerts. It counts the products that are running low, shows the number in the sidebar, and lets an admin download the list.

## Creating the plugin

This command writes a plugin into your application:

```shell
php artisan make:halogen-plugin StockAlerts --element
```

With `--element`, its component is a [custom element](../customization/custom-elements.md). Leave the option out to write a component for the panel's renderer, in React, Vue or Svelte.

Then add the plugin to the panel yourself, with the line that the command prints:

```text
->plugins([StockAlerts::make()])
```

The plugin shows its element at the end of the sidebar. It names its JavaScript file and lists the element in it:

```php title="app/Admin/Plugins/StockAlerts.php"
use Halogen\AssetModule;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;

/** The Stock Alerts plugin. Its setters hold what an application decides for one panel. */
class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    // The version that the module's files were built for too.
    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->renderHooks([HookComponent::make(RenderHook::SidebarNavEnd, 'StockAlertsNotice')])
            ->assetModules([
                AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
                    ->schema(1)
                    ->components(['StockAlertsNotice']),
            ]);
    }
}
```

Every plugin has these parts:

- `id` is a name that no other plugin on the panel has. Use lowercase words with hyphens.
- `schema` is the version of Halogen's data format that your JavaScript was built for. The command fills it in. If Halogen moves to another version, the application doesn't start until you update the plugin. A plugin without JavaScript may return `Panel::SCHEMA`.
- `register` receives the panel and adds your content to it.

## Adding the content

The finished plugin adds a notice, a page to download the list and its own JavaScript. It already counts with `lowOnStock` and lists a second component. Both need a table that you [add below](#keep-a-products-reorder-point), so write that part too before you start the application.

```php title="app/Admin/Plugins/StockAlerts.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Halogen\AssetModule;
use Halogen\CurrentPanel;
use Halogen\HookComponent;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\RenderHook;
use Illuminate\Database\Eloquent\Builder;
use Illuminate\Routing\Router;
use InvalidArgumentException;

final class StockAlerts implements Plugin
{
    private RenderHook $place = RenderHook::SidebarNavEnd;

    public static function make(): self
    {
        return new self;
    }

    /** Shows the notice at another place than the end of the sidebar. */
    public function renderHook(RenderHook $place): self
    {
        $this->place = $place;

        return $this;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->renderHooks([
                HookComponent::make($this->place, 'StockAlertsNotice')
                    ->propsUsing(fn (): array => [
                        'count' => self::lowOnStock()->count(),
                        'threshold' => config()->integer('stock-alerts.threshold'),
                        'url' => route('halogen.'.CurrentPanel::id().'.stock-alerts.low-stock'),
                    ])
                    ->visibleFor('create', Product::class),
            ])
            ->authenticatedRoutes(fn (Router $router) => $router
                ->get('stock-alerts/low-stock', DownloadLowStock::class)
                ->name('stock-alerts.low-stock'))
            ->assetModules([
                AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
                    ->schema(1)
                    ->components(['StockAlertsNotice', 'StockAlertsReorderPoint'])
                    ->stylesheets(['stock-alerts.css']),
            ])
            ->onBoot(function (): void {
                if (config()->integer('stock-alerts.threshold') < 1) {
                    throw new InvalidArgumentException('STOCK_ALERTS_THRESHOLD must be at least 1.');
                }
            });
    }

    /** @return Builder<Product> The active products with fewer units than their reorder point, or than the setting. */
    public static function lowOnStock(): Builder
    {
        return Product::query()
            ->where('status', ProductStatus::Active)
            ->whereRaw(
                'stock < coalesce((select reorder_below from stock_alert_reorder_points where product_id = products.id), ?)',
                [config()->integer('stock-alerts.threshold')],
            );
    }
}
```

```php title="app/Admin/Plugins/DownloadLowStock.php"
use App\Models\Product;
use Illuminate\Support\Facades\Gate;
use RuntimeException;
use Symfony\Component\HttpFoundation\StreamedResponse;

final class DownloadLowStock
{
    public function __invoke(): StreamedResponse
    {
        Gate::authorize('create', Product::class);
        $products = StockAlerts::lowOnStock()->orderBy('stock')->get();

        return response()->streamDownload(function () use ($products): void {
            $csv = fopen('php://output', 'w') ?: throw new RuntimeException('The download could not start.');
            fputcsv($csv, ['sku', 'name', 'stock'], escape: '');
            foreach ($products as $product) {
                fputcsv($csv, [$product->sku, $product->name, $product->stock], escape: '');
            }
        }, 'low-stock.csv', ['Content-Type' => 'text/csv; charset=utf-8']);
    }
}
```

The number of units comes from a [setting](#adding-settings), so create that file too.

The name of every route in a panel starts with `halogen.` and the ID of the panel. `CurrentPanel::id()` returns the ID of the open panel, so the plugin works in any of your panels.

The [render hook](../customization/render-hooks.md) checks the policy before it shows the notice, and the download checks it again. A user can open the address of the download directly, so hiding the notice isn't enough.

### Drawing the notice

The element that the command wrote only shows a fixed text. Change `resources/halogen/stock-alerts/stock-alerts-notice.js` to draw the values that the server sends:

```js {title="stock-alerts-notice.js"}
class StockAlertsNotice extends HTMLElement {
    #props;

    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        this.replaceChildren();
        const { count, threshold, url } = this.#props;
        if (count === 0) return;

        const notice = this.appendChild(document.createElement('p'));
        notice.className = 'stock-alerts-notice';
        notice.append(`${count} products have fewer than ${threshold} units. `);
        const link = notice.appendChild(document.createElement('a'));
        link.href = url;
        link.textContent = 'Download the list';
    }
}

customElements.define('stock-alerts-notice', StockAlertsNotice);
```

Describe the same values in the JSON Schema, which your tests check them against:

```json {title="resources/js/halogen/stock-alerts-notice.schema.json"}
{
  "title": "StockAlertsNoticeProps",
  "type": "object",
  "properties": {
    "count": { "type": "integer" },
    "threshold": { "type": "integer" },
    "url": { "type": "string" }
  },
  "required": ["count", "threshold", "url"],
  "additionalProperties": false
}
```

The command doesn't write a stylesheet. Create the one that the plugin lists in the same directory. If it is missing, `php artisan optimize` fails, and the panel shows an error while `APP_DEBUG` is on:

```css {title="stock-alerts.css"}
.stock-alerts-notice {
    padding: 0.5rem 1rem;
    color: var(--muted-foreground);
}
```

### Finding the right method

These are the methods that plugins use most:

| To add | In code |
|---|---|
| [Resources](../resources/index.md) and [pages](../panels/custom-pages.md) | `resources`, `pages` |
| [Links and groups](../panels/navigation.md) in the sidebar | `navigationItems`, `navigationGroups` |
| [Content on existing pages](../customization/render-hooks.md) | `renderHooks` |
| [JavaScript and CSS](../customization/custom-components.md#registering-the-component) | `assetModules`, `stylesheet` |
| [Widgets](#adding-a-widget) on the dashboard | `widgets` |
| [Columns, filters and actions](../resources/listing-records.md#extend-several-lists) on many lists | `resourcesUsing` |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticatedRoutes` |
| [Permissions](../users/authorization.md#answering-before-the-policies) | `authorizeUsing` |

The panel calls `register` as soon as you pass the plugin to `plugins`, in the order that you list them. This happens on each request, so don't run queries or send requests in it. Use a function such as `propsUsing`, which only runs on the pages that show the component.

A plugin can't turn on a second factor. Put the factor's class in your package, and let the application add it.

### Adding to the lists of the panel

A plugin may add a column, a filter or an action to resources that it didn't write. Use `resourcesUsing`, and choose the resources by their slug. This one marks the products that sold out:

```php title="app/Admin/Plugins/StockAlerts.php"
use App\Models\Product;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Resource;
use Halogen\ResourceAdditions;
use Halogen\Table\TextColumn;
use Illuminate\Database\Eloquent\Collection;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->resourcesUsing(function (Resource $resource, ResourceAdditions $additions): void {
            if ($resource->slug() === 'products') {
                $additions->addColumns([
                    TextColumn::loaded('sold_out', self::soldOut(...))->label('Sold out'),
                ]);
            }
        });
    }

    /**
     * A mark for each listed product without a unit in stock.
     *
     * @param  Collection<int, Product>  $products
     * @return array<string>
     */
    private static function soldOut(Collection $products): array
    {
        return Product::query()
            ->whereKey($products->modelKeys())
            ->where('stock', 0)
            ->get()
            ->mapWithKeys(fn (Product $product): array => [$product->id => 'Sold out'])
            ->all();
    }
}
```

Halogen calls the function for each resource whenever a page needs its columns or actions, so don't run queries in it. The user must still be allowed to open the list.

The second argument has these methods for a plugin. [Extending several resources](../resources/listing-records.md#extend-several-lists) shows each of them:

| To add | In code |
|---|---|
| A column or a filter | `addColumns`, `addFilters` |
| A button on each row or above a record | `addRecordActions`, `addRecordHeaderActions` |
| A button above the list or for the selection | `addHeaderActions`, `addBulkActions` |

Names must be unique on each list. If another plugin may use the same word, start yours with the name of your plugin.

### Offering a resource to AI

The [assistant and AI apps](../ai-and-api/resource-access.md) can't use the resources of your plugin until the application opens them. In the resource's `ai` method, name everything that may be useful to AI, including writes and actions. The application then opens [all of it at once](../ai-and-api/resource-access.md#opening-the-resource-of-a-plugin), so list it in your README. Without the method, the application opens reading.

The application doesn't start if your plugin calls `openToAi` itself.

## Letting the panel choose

A plugin may have methods of its own, so that each panel can use it differently. Stock alerts has one for the place of the notice:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Plugins\StockAlerts;
use Halogen\Schema\RenderHook;

->plugins([StockAlerts::make()->renderHook(RenderHook::SidebarNavStart)]);
```

Give such a setting a default, so that the plugin also works without it. The Catalog links plugin lets each panel choose a sidebar group for its Storefront link:

```php title="app/Admin/Plugins/CatalogLinks.php"
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;

final class CatalogLinks implements Plugin
{
    private ?string $group = null;

    public static function make(): self
    {
        return new self;
    }

    public function navigationGroup(string $label): self
    {
        $this->group = $label;

        return $this;
    }

    public function id(): string
    {
        return 'catalog-links';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $storefront = NavigationItem::make('Storefront')
            ->url('https://shop.example')
            ->icon(Icon::Store)
            ->openUrlInNewTab();

        $panel->navigationItems([$this->group === null ? $storefront : $storefront->group($this->group)]);
    }
}
```

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\Plugins\CatalogLinks;

->plugins([CatalogLinks::make()->navigationGroup('Catalog')]);
```

### Placing pages in the sidebar

If your plugin has resources or pages, let the panel put them in a [group or a cluster](../panels/navigation.md#clusters). Keep that choice on the plugin, and take the plugin in the constructor of your resource:

```php title="app/Admin/Plugins/TagManager.php"
use Halogen\Cluster;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;

final class TagManager implements Plugin
{
    /** @var class-string<Cluster>|null */
    public private(set) ?string $cluster = null;

    public private(set) ?string $navigationGroup = null;

    public static function make(): self
    {
        return new self;
    }

    /** @param class-string<Cluster> $cluster */
    public function cluster(string $cluster): self
    {
        $this->cluster = $cluster;

        return $this;
    }

    public function navigationGroup(string $label): self
    {
        $this->navigationGroup = $label;

        return $this;
    }

    public function id(): string
    {
        return 'tag-manager';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $guide = NavigationItem::make('Tag guide')->url('https://shop.example/tag-guide');
        $group = $this->cluster === null ? $this->navigationGroup : Cluster::of($this->cluster)->navigationGroup();

        $panel
            ->resources([TagResource::class])
            ->navigationItems([$group === null ? $guide : $guide->group($group)]);
    }
}
```

```php title="app/Admin/Plugins/TagResource.php"
use App\Models\Tag;
use Halogen\Eloquent\Columns;
use Halogen\Form\Form;
use Halogen\Form\TextInput;
use Halogen\Resource;
use Halogen\Table\Table;
use Halogen\Table\TextColumn;

/** @extends \Halogen\Resource<Tag> */
final class TagResource extends Resource
{
    public function __construct(private readonly TagManager $plugin) {}

    public function cluster(): ?string
    {
        return $this->plugin->cluster;
    }

    public function navigationGroup(): ?string
    {
        return $this->plugin->navigationGroup;
    }

    public function form(Columns $tag): Form
    {
        return Form::make([
            TextInput::make($tag->name)->required(),
            TextInput::make($tag->slug)->required(),
        ]);
    }

    public function table(Columns $tag): Table
    {
        return Table::make([TextColumn::make($tag->name)]);
    }
}
```

A page or a dashboard of your plugin may take the plugin in its constructor in the same way.

If the panel sets both, the cluster wins. Your other links can't be in the cluster, so put them in the group that the cluster is in. `Cluster::of` returns the cluster, and its `navigationGroup` method returns that group.

If your plugin builds on another one, `$panel->hasPlugin('stock-alerts')` tells you in `register` whether the panel already added it.

### Reading the plugin during a request

Your routes and pages may need the settings of the open panel. Name the plugin as a parameter, and Laravel gives you the one of the open panel:

```php title="app/Admin/Plugins/CatalogLinks.php"
use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Routing\Router;

final class CatalogLinks implements Plugin
{
    public private(set) ?string $group = null;

    public static function make(): self
    {
        return new self;
    }

    public function navigationGroup(string $label): self
    {
        $this->group = $label;

        return $this;
    }

    public function id(): string
    {
        return 'catalog-links';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $panel->authenticatedRoutes(fn (Router $router) => $router->get('catalog-links/group', ShowGroup::class));
    }
}
```

```php title="app/Admin/Plugins/ShowGroup.php"
final class ShowGroup
{
    public function __invoke(CatalogLinks $links): string
    {
        return $links->group ?? '';
    }
}
```

These functions tell you more about the request:

- `CurrentPanel::id()` returns the ID of the open panel, and `CurrentPanel::is('admin')` compares it.
- The `of` method of `UserNames` returns the name of a user, as the panel shows it.
- `app()->getLocale()` returns the language of the page.
- The `of` method of `RecordLinks` returns the title and the page of records that the user may see, from the type and the keys of a polymorphic relation. Show the record that a file or a comment belongs to with it.
- The `get` method of `CurrentTenant` returns the open [tenant](../users/tenancy.md), or `null` if there is none. Name `CurrentTenant` as a parameter to receive it.

### Reading records as the user

If your plugin shows records of a resource that it didn't write, don't query the table yourself. Ask the panel for the records that the user may see:

```php title="app/Admin/PendingOrders.php"
use App\Admin\OrderResource;
use App\Models\User;
use Halogen\Records\RecordValues;
use Halogen\Records\UserRecords;
use Illuminate\Container\Attributes\CurrentUser;

final class PendingOrders
{
    /** @return list<string> The keys of the pending orders that the user may see. */
    public function __invoke(#[CurrentUser] User $user): array
    {
        $page = UserRecords::of(OrderResource::class, $user)->list(tab: 'pending');

        return array_map(fn (RecordValues $order): string => $order->key, $page->records);
    }
}
```

`UserRecords::of` takes the class of a resource and a user. It follows the policy of the resource, and only returns records of the open tenant.

### Changing records as the user

To change a record for the user, read it first and pass its version to `update`:

```php title="app/Admin/ArchiveProduct.php"
use App\Admin\ProductResource;
use App\Models\Product;
use App\Models\User;
use Halogen\Records\UserRecords;

final class ArchiveProduct
{
    /** Archives a product that its supplier stopped making. */
    public function __invoke(User $user, Product $product): void
    {
        $products = UserRecords::of(ProductResource::class, $user);

        $products->update($product, ['status' => 'archived'], $products->read($product)->version);
    }
}
```

This does what a save on the edit page does. The policy decides, the form's rules check the values, the [hooks](../resources/lifecycle-hooks.md) run and the [activity log](../resources/activity-log.md) names the user. Give only the fields that you change, by their names in the form. The others stay as they are.

If somebody saved the record after you read it, the update is refused with a `ConflictHttpException`. Without a version, it replaces what they wrote.

`create` and `delete` work the same way, and `run` runs one of the resource's actions. To find out whether a call would be allowed without changing anything, use `checkCreate`, `checkUpdate`, `checkDelete` or `checkRun`. Show your button only if the answer is yes. These calls can't upload a file, and can't run an action that asks for a password.

## Adding settings

Some settings belong to the application and not to one panel, such as the number of units at which stock is low. Read those from the environment:

```php title="config/stock-alerts.php"
return [
    // An active product with fewer units runs low.
    'threshold' => (int) env('STOCK_ALERTS_THRESHOLD', 10),
];
```

Read it with `config()->integer('stock-alerts.threshold')`. Don't call `env` in the plugin itself, because it returns nothing once you [cache the configuration](https://laravel.com/docs/configuration#configuration-caching).

### Registering migrations and services

A plugin in a package of its own may also bring migrations, listeners and commands. Register them in a service provider:

```php title="php/src/MaintenanceBannerServiceProvider.php"
use Illuminate\Support\ServiceProvider;

final class MaintenanceBannerServiceProvider extends ServiceProvider
{
    public function register(): void
    {
        $this->mergeConfigFrom(__DIR__.'/../config/maintenance-banner.php', 'maintenance-banner');
    }

    public function boot(): void
    {
        $this->loadMigrationsFrom(__DIR__.'/../database/migrations');
        $this->loadJsonTranslationsFrom(__DIR__.'/../lang');
    }
}
```

This is an ordinary [Laravel package](https://laravel.com/docs/packages). `mergeConfigFrom` gives the application your settings, and the application may change them in a file of the same name. Laravel finds the provider by itself if `composer.json` names it. The [command that writes a package](publish-a-plugin.md#creating-the-package) does this for you.

### Deleting old rows

If your plugin writes a row each time something happens, its table grows until somebody deletes the old ones. Delete them in the panel's [cleanup](../production/queues-and-files.md#schedule-halogenprune) using the `onPrune` method. Say that Stock alerts keeps a row for each email that it sent:

```php title="app/Admin/Plugins/StockAlerts.php"
use Halogen\Panel;
use Halogen\Plugin;
use Illuminate\Support\Facades\DB;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->onPrune('stock alert emails', fn (): int => DB::table('stock_alert_emails')
            ->where('sent_at', '<', now()->subDays(30))
            ->delete());
    }
}
```

The function returns how many rows it deleted, and `halogen:prune` prints that number with your name for them, such as "Deleted 12 stock alert emails". If the function fails, the command reports the error and goes on with the rest.

The function runs once for each panel that has the plugin. If two panels keep the rows for a different time, the shorter one decides.

### Calling an address that a user typed

If an admin may type the address of another service in your settings, such as where to send a notice, check that it is on the public internet. Otherwise a typed address could reach a server inside your own network. Check it when the admin saves it, and again before each request:

```php title="app/Admin/Plugins/LowStockNotice.php"
use Halogen\Network\PublicNetwork;
use Illuminate\Support\Facades\Http;

final readonly class LowStockNotice
{
    public function __construct(private PublicNetwork $network) {}

    /** Tells the address in the settings that a product runs low. */
    public function send(string $url, string $sku): void
    {
        $this->network->check($url);

        Http::withOptions($this->network->options($url))
            ->post($url, ['low_stock' => $sku])
            ->throw();
    }
}
```

`PublicNetwork::check` throws an `AddressRefused` that tells you what is wrong, so that you can show it below the field:

| Its `problem` | The address |
|---|---|
| `AddressProblem::NotUrl` | Isn't a URL with a host. |
| `AddressProblem::NotHttps` | Doesn't start with `https`. |
| `AddressProblem::NotPublic` | Is a private, local or reserved IP address, or writes its host as a number. |
| `AddressProblem::UserInfo` | Holds a user name or a password. |

`PublicNetwork::options` prepares Laravel's HTTP client for the request. It looks up the host, refuses it if one of its addresses isn't public, and connects to the address that it looked up. It uses no proxy, and the answer to a redirect is the redirect itself.

For a service inside your network, let the application name its host. Both methods take the list of allowed hosts as their last argument. An allowed host may be private and may use `http`.

### Checking the settings at startup

A function that you pass to `onBoot` runs when the application starts. Throw an exception to stop it, for example when a setting makes no sense or the plugin can't work with the panel:

```php title="app/Admin/Plugins/StockAlerts.php"
use Halogen\Panel;
use Halogen\PanelInfo;
use Halogen\Plugin;
use LogicException;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->onBoot(function (PanelInfo $panel): void {
            if ($panel->tenant !== null) {
                throw new LogicException("The panel [{$panel->id}] has tenants, and Stock alerts counts the products of every store.");
            }
            if (config()->integer('stock-alerts.threshold') < 1) {
                throw new LogicException('STOCK_ALERTS_THRESHOLD must be at least 1.');
            }
        });
    }
}
```

The function runs on each request and for each `artisan` command, so keep it quick and don't run queries in it.

The `PanelInfo` value describes the finished panel. You may use it to check that the panel has a resource which yours needs. It holds these values:

| To read | In code |
|---|---|
| Its name and address | `id`, `path`, `domain` |

| Who logs in | `guard` |
| Its languages | `locale`, `locales` |
| The languages of its records | `contentLocales` |
| Its tenants | `tenant` |
| Its resources | `resources` |
| Its pages | `pages` |

`domain` is `null` for a panel that answers on every host. `tenant` is the class of the tenant's model, or `null`. `resources` and `pages` are lists of classes.

The application may check its own panel in the same way, using [`onBoot`](../panels/index.md#running-code-when-the-panel-starts). These functions run in the order that you add them.

## Adding JavaScript to the plugin

Many plugins need none. If yours stores a value for each record, first try a field of the panel, such as a [tags input](../forms/tags-input.md#store-related-values) or a [checkbox list](../forms/checkbox-list.md#store-related-values), with a [related value](../customization/custom-components.md#storing-a-value-in-another-table) that loads and saves it. The field looks and works like every other one, in every renderer. If no field fits, write a [custom element](../customization/custom-elements.md).

A plugin carries its built files with its code, so the application has nothing to copy to `public`. Name the directory that they are in, and name the file that registers your components:

```php title="app/Admin/Plugins/StockAlerts.php"
use Halogen\AssetModule;

return AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
    ->schema(1)
    ->components(['StockAlertsNotice'])
    ->stylesheets(['stock-alerts.css']);
```

The first value is the directory in the address, so these files are at `/vendor/stock-alerts/`. Use your plugin's ID, so that no other module has the same name. The directory can't be `halogen` or start with `halogen-`.

In a package, name the directory with `__DIR__.'/../dist'`. Anyone may read the files in it, so keep only what the browser needs there.

In a plugin, `schema` is required. Give it the same number as the plugin. The panel loads the file on the pages that use one of its components. If the module lists none, the panel loads it on every page.

### Bundling a library

An element in plain JavaScript needs no build. If yours imports a library, such as [Lit](../customization/custom-elements.md#using-a-library) or one that draws maps, build it into your module. Install the library and Vite in the directory of your sources:

```shell
npm install --save-dev lit vite
```

Then name the file that registers your elements, and leave out the two packages that the panel shares:

```ts {title="ui/vite.config.ts"}
import { defineConfig, esmExternalRequirePlugin } from 'vite';

export default defineConfig({
    plugins: [esmExternalRequirePlugin({ external: ['@halogenhq/core', '@halogenhq/core/registry'] })],
    define: { 'process.env.NODE_ENV': '"production"' },
    build: {
        manifest: 'manifest.json',
        license: { fileName: 'licenses.md' },
        lib: {
            entry: 'src/stock-alerts.js',
            formats: ['es'],
            fileName: () => 'stock-alerts.js',
            cssFileName: 'style',
        },
    },
});
```

`define` is for libraries that read `process.env.NODE_ENV`, which a browser doesn't have. If you import CSS, it goes to `style.css`, which you [load with the JavaScript](#styling-the-plugin). The build needs Vite 8 or later.

`npx vite build` writes the module to `dist`, with a file of its own for each element that you import when a page needs it. Ship the whole directory. `licenses.md` holds the licenses of the packages in it, which most of them ask you to include. The [element contract](../shared/element-contract.md#building-with-vite) explains the other settings.

### Styling the plugin

To load CSS files together with the JavaScript, list them with `stylesheets`. If you use Tailwind classes, import this file, which has the panel's colors and sizes but none of its styles:

```css {title="ui/plugin.css"}
@import '@halogenhq/core/plugin.css';
@source './src';
```

Compile it and put the result beside your JavaScript. If a file that you list is missing, `php artisan optimize` fails, and the panel shows an error while `APP_DEBUG` is on.

### Supporting more than one renderer

A custom element works in every panel. If you also have a component for one renderer, such as one that uses its [panel controls](../customization/panel-controls.md), add both. Give each module the ID of its renderer, which is `react`, `vue` or `svelte`, and the panel loads the ones that are made for it. Here, the notice has a component for React and a custom element:

```php title="app/Admin/Plugins/StockAlerts.php"
use Halogen\AssetModule;
use Halogen\Panel;
use Halogen\Plugin;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $files = resource_path('halogen/stock-alerts');

        $panel->assetModules([
            AssetModule::embedded('stock-alerts', $files, 'react/stock-alerts.js')
                ->renderer('react')
                ->schema(1)
                ->components(['StockAlertsNotice']),
            AssetModule::embedded('stock-alerts', $files, 'stock-alerts.js')
                ->schema(1)
                ->components(['StockAlertsNotice'])
                ->stylesheets(['stock-alerts.css']),
        ]);
    }
}
```

A panel that uses Vue or Svelte loads the custom element. To give it a component too, write one in that framework, build it into a file of its own and add a module with its ID.

If the plugin has a module for the panel's renderer, the panel skips all of the plugin's custom elements. The modules for that renderer must then list every component that the plugin shows.

## Storing data for a record

Your team may want a different limit for some products. The products table belongs to the application, so the plugin keeps the number in a table of its own:

```php title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.php"
use Illuminate\Database\Migrations\Migration;
use Illuminate\Database\Schema\Blueprint;
use Illuminate\Support\Facades\Schema;

return new class extends Migration
{
    public function up(): void
    {
        Schema::create('stock_alert_reorder_points', function (Blueprint $table) {
            $table->foreignId('product_id')->primary()->constrained()->cascadeOnDelete();
            $table->integer('reorder_below');
        });
    }
};
```

Then create the table:

```shell
php artisan migrate
```

A related value loads and saves that number with the product. [Custom Components](../customization/custom-components.md#storing-a-value-in-another-table) shows its code and the form field. The field has a component of its own, `StockAlertsReorderPoint`. Register it in the JavaScript file, and list it in the plugin's asset module:

```php title="app/Admin/Plugins/StockAlerts.php"
use Halogen\AssetModule;

->assetModules([
    AssetModule::embedded('stock-alerts', resource_path('halogen/stock-alerts'), 'stock-alerts.js')
        ->schema(1)
        ->components(['StockAlertsNotice', 'StockAlertsReorderPoint'])
        ->stylesheets(['stock-alerts.css']),
])
```

The test of a plugin needs a JSON Schema for every component that it shows, also for one without settings:

```json {title="resources/js/halogen/stock-alerts-reorder-point.schema.json"}
{
  "title": "StockAlertsReorderPointProps",
  "type": "object",
  "additionalProperties": false
}
```

The count then uses the limit of the product, or the setting if the product has none:

```php title="app/Admin/Plugins/StockAlerts.php"
use App\Enums\ProductStatus;
use App\Models\Product;
use Illuminate\Database\Eloquent\Builder;

/** @return Builder<Product> The active products with fewer units than their reorder point, or than the setting. */
public static function lowOnStock(): Builder
{
    return Product::query()
        ->where('status', ProductStatus::Active)
        ->whereRaw(
            'stock < coalesce((select reorder_below from stock_alert_reorder_points where product_id = products.id), ?)',
            [config()->integer('stock-alerts.threshold')],
        );
}
```

## Adding a widget

A widget that you add in `register` appears on the [home page](../widgets/dashboards.md) of the panel, after its own widgets:

```php title="app/Admin/Plugins/OutOfStock.php"
use App\Models\Product;
use Halogen\Widgets\Context;
use Halogen\Widgets\Stat;
use Halogen\Widgets\StatsOverview;
use Halogen\Widgets\StatsOverviewWidget;

final class OutOfStock extends StatsOverviewWidget
{
    public function content(Context $context): StatsOverview
    {
        $soldOut = $context->scope(Product::query())->where('stock', 0);

        return StatsOverview::make([Stat::count('Out of stock', $soldOut)]);
    }
}
```

```php title="app/Admin/Plugins/StockAlerts.php" preview="A stat card labelled Out of stock showing 3."
use Halogen\Panel;
use Halogen\Plugin;

final class StockAlerts implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'stock-alerts';
    }

    public function schema(): int
    {
        return 1;
    }

    public function register(Panel $panel): void
    {
        $panel->widgets([OutOfStock::class]);
    }
}
```

Pass the widget itself to set its options, such as who may see it: `OutOfStock::make()->visibleFor('create', Product::class)`.

If the panel has no dashboard as its home page, the widget doesn't appear anywhere. Say in your README that the plugin needs one.

If a dashboard already shows the same figures, it may leave your widget out using `withoutPanelWidgets`:

```php title="app/Admin/Dashboards/ShopDashboard.php"
use App\Admin\Plugins\OutOfStock;
use App\Admin\Widgets\OrdersByStatus;
use App\Admin\Widgets\RevenuePerWeek;
use App\Admin\Widgets\ShopOverview;
use Halogen\Attributes\Slug;
use Halogen\Dashboard;

#[Slug('')]
final class ShopDashboard extends Dashboard
{
    public function ability(): string
    {
        return 'open-admin';
    }

    public function widgets(): array
    {
        return [ShopOverview::make()->eager(), RevenuePerWeek::class, OrdersByStatus::class];
    }

    public function withoutPanelWidgets(): array
    {
        return [OutOfStock::class];
    }
}
```

## Adding a public page

Use `authenticatedRoutes` for a route that needs a user. For a route that anyone may open, use `routes`:

```php title="app/Providers/AdminPanelProvider.php"
use Illuminate\Routing\Router;

->routes(fn (Router $router) => $router->get('stock-alerts/status', fn (): string => 'ok'));
```

Guests can read everything that such a route returns, so it must not depend on who is logged in.

## Supporting any user model

Another application may have a user model of its own. If your plugin names no class of your application, it works in all of them:

```php title="php/src/StatusLink.php"
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;

final class StatusLink implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'status-link';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $panel->navigationItems([
            NavigationItem::make('Status')
                ->url('https://status.shop.example')
                ->icon(Icon::Activity)
                ->openUrlInNewTab(),
        ]);
    }
}
```

[Publishing a Plugin](publish-a-plugin.md#make-it-generic-over-the-applications-user) shows what to do when you need to ask the user something.

## Changing the settings of the panel

Some settings of a panel add up. Every plugin may add links, groups and addresses for the [content security policy](../production/security.md#csp):

```php title="app/Admin/Plugins/SupplierCatalog.php"
use Halogen\Navigation\NavigationGroup;
use Halogen\Navigation\NavigationItem;
use Halogen\Panel;
use Halogen\Plugin;
use Halogen\Schema\Icon;
use Halogen\Security\Directive;

final class SupplierCatalog implements Plugin
{
    public static function make(): self
    {
        return new self;
    }

    public function id(): string
    {
        return 'supplier-catalog';
    }

    public function schema(): int
    {
        return Panel::SCHEMA;
    }

    public function register(Panel $panel): void
    {
        $panel
            ->navigationGroups([NavigationGroup::make('Catalog')->icon(Icon::Package)])
            ->navigationItems([
                NavigationItem::make('Supplier catalog')
                    ->url('https://supplier.example/catalog')
                    ->icon(Icon::Truck)
                    ->group('Catalog')
                    ->openUrlInNewTab(),
            ])
            ->contentSecurityPolicy(Directive::ImgSrc, ['https://images.supplier.example']);
    }
}
```

If your plugin shows text, write it in English and ship its translations as [language files](../panels/languages.md#translating-your-own-texts) in a `lang` directory. The application may add a language that you don't have, and change your wording. Users see the English text where theirs is missing.

Register the directory with `loadJsonTranslationsFrom` in your service provider, as the [example above](#registering-migrations-and-services) does.

Halogen translates a label as it shows the page, so pass the English text. For a text with a number or a name, use `__` or `trans_choice` in a function that runs during the request, such as `propsUsing`. In `register`, the language of the user isn't known yet.

Other settings have one value. A plugin may set one if nobody else does, such as these:

- the look: `density`, `colors`, `themeColor` and `withoutThemeSwitcher`
- the menu: `navigationUsing`, `sidebar`, `topNavigation` and `withoutNavigation`
- the language and the time: `locale`, `localeUsing`, `translationDriver`, `timezone` and `timezoneUsing`
- the user's name and picture: `userNameUsing` and `userAvatarUsing`
- forms and logins: `formDefaults` and `timebox`

If the panel or another plugin also sets it, the application doesn't start, and the error names both of them. The order doesn't matter. For example, a plugin can't choose a `density` if the panel has one, so let the panel choose with a method of the plugin.

`timebox` is the [least time that a login takes](../users/login.md#make-every-attempt-take-as-long). Set it only if your plugin makes checking a password slower. `formDefaults` changes [every form of the panel](../forms/fields.md#setting-panel-defaults), and not only the forms of your plugin.

Decisions about safety belong to the application. The application doesn't start if a plugin sets one of these:

- where the panel is and what draws it: `path`, `domain`, `renderer`, `ssr`, `homeUrl` and `withoutUi`
- who gets in, and how: `accessFor`, `guard`, `login`, `registration`, `socialLogin`, `multiFactorAuthentication`, `impersonation`, `tenant` and the other methods for accounts
- what programs and AI may do: `accessTokens`, `api`, `mcp`, `oauth`, `assistant`, and `openToAi` on a resource
- how data is kept safe: `filesDisk`, `allowPublicFilesDisk`, `maxPendingUploadBytes`, `activityLog`, `sessionLock`, `withoutSessionLock`, `withoutHistoryEncryption`, `contentSecurityPolicyReportOnly`, and `contentSecurityPolicy` with `Directive::FrameAncestors`
- the languages of the application: `locales`, `contentLocale` and `onLocaleChanged`

If your plugin needs one of them, ask for it in your README.

## Reacting to changes

A plugin may listen for the [events](../reference/events.md) that the panel sends when a record changes. Register the listener with `Event::listen` in your service provider. It runs once the change is saved.

If an action of your plugin changes your own tables, the activity log can't see it. Report the change with `$this->changed(ActionChange::make(..))`, which takes a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.

To follow the actions that run in the background, listen for `QueuedActionStarted` and `QueuedActionEnded`. Both hold the [run's ID, its tenant and its user](../reference/events.md#queued-action-events). The jobs themselves are classes of the `Halogen\Runs` namespace, so a list of the application's jobs can leave them out.

If an action calls another service, use `withoutDatabaseTransactions` on its definition. The database then doesn't stay locked while you wait for an answer. [Actions](../actions/index.md#call-a-service) shows how.

## Testing the plugin

`assertPluginConforms` checks what the application checks at startup. It also compares the fixed data of each component with its JSON Schema.

Data that you load in a function is only known during a request, so check it with `assertRenderHookProps`, which also returns the data. Then test your own code, such as who may download the list:

```php title="tests/Feature/StockAlertsPluginTest.php"
use App\Enums\Role;
use App\Models\Product;
use App\Models\User;
use Tests\TestCase;

it('conforms to the panel', function () {
    /** @var TestCase $this */
    $this->assertPluginConforms('stock-alerts', resource_path('js/halogen'));
});

it('keeps the list from the rest of the team', function () {
    /** @var TestCase $this */
    $this->get('/admin/stock-alerts/low-stock')->assertRedirect('/admin/login');

    $staff = User::query()->where('role', Role::Staff)->firstOrFail();
    $this->actingAs($staff)->get('/admin/stock-alerts/low-stock')->assertForbidden();
});

it('lets an admin download the list', function () {
    /** @var TestCase $this */
    Product::query()->update(['stock' => 40]);
    Product::query()->where('sku', 'AUD-1003')->update(['stock' => 8]);

    $admin = User::query()->where('role', Role::Admin)->firstOrFail();
    $download = $this->actingAs($admin)->get('/admin/stock-alerts/low-stock');
    $download->assertOk()->assertDownload('low-stock.csv');
    expect($download->streamedContent())->toBe("sku,name,stock\nAUD-1003,\"Studio Monitor Headphones\",8\n");
});

it('counts the products in the notice', function () {
    /** @var TestCase $this */
    Product::query()->update(['stock' => 40]);
    Product::query()->where('sku', 'AUD-1003')->update(['stock' => 8]);
    $this->actingAs(User::query()->where('role', Role::Admin)->firstOrFail());

    $props = $this->panel()->assertRenderHookProps('StockAlertsNotice', resource_path('js/halogen/stock-alerts-notice.schema.json'));

    expect($props)->toBe(['count' => 1, 'threshold' => 10, 'url' => url('/admin/stock-alerts/low-stock')]);
});
```

The first value is the ID of the plugin, and the second is the directory with the JSON Schemas. The test fails if a component with fixed data has no schema there. It checks your `admin` panel, so name another one with `panel: 'suppliers'`. To read the schemas, install `opis/json-schema` as a development dependency.

[Testing Plugins & APIs](../testing/plugins-and-apis.md) shows how to test a plugin on a panel of its own.

## Available methods

These belong to the plugin:

| Option | Method | Does |
|---|---|---|
| Name | `id` | Name the plugin. |
| Format | `schema` | Say which version of Halogen's data format it was built for. |
| Content | `register` | Add the content to the panel. |
| Settings | A file in `config` | Read settings of the application. |
| Services | A service provider | Register migrations, listeners and commands. |
| Startup | `Panel::onBoot` | Stop the application if something is wrong. |
| Own settings | `Panel::onBoot` | Check the values that the panel set. |
| Old rows | `Panel::onPrune` | Delete them when the panel cleans up. |

| Schemas | An argument of the test | Say where the JSON Schemas are, for the test. |

These help you write one:

| Option | Method | Does |
|---|---|---|
| Place | Methods of your own | Let the panel place your pages. |
| Group | `Cluster::of`, with `navigationGroup` | Put other links in the same group. |
| Other plugins | `Panel::hasPlugin` | Check for a plugin that yours builds on. |
| Lists | `resourcesUsing` | Add columns, filters and actions to other resources. |
| Configured resource | The plugin in its constructor | Add a resource with a setting. |
| Panel | `PanelInfo`, in `onBoot` | Read what the panel has. |
| Records | `UserRecords::of` | Read and change records as the user, with the resource's policy. |
| Typed address | `PublicNetwork` | Call an address that a user typed, on the public internet alone. |
| Current plugin | A parameter of its class | Read the settings of the open panel. |
| Current panel | `CurrentPanel::id`, `CurrentPanel::is` | Know which panel is open. |
| Files | `AssetModule::embedded` | Load JavaScript from the plugin. |
| Styles | `stylesheets` | Load CSS with the JavaScript. |
| File format | `schema` | Say which version the JavaScript was built for. |
| Renderer | `renderer` | Load a file only in the panels of one renderer. |
| Test | `assertPluginConforms` | Check the plugin. |
