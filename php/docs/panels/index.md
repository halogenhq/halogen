# Panels

Create a panel, choose who may open it, and add pages, middleware and routes to it.

## Introduction

A panel is the admin area of your application. It has an address, a login page and a sidebar, and it holds the pages your team works with. This is the smallest one you can write:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->renderer(React::class)
            ->accessFor('open-admin');
    }
}
```

A panel needs two things:

- The first is an ability that decides who may open it, which you [define with Laravel's gate](../users/index.md#panel-access).
- The second is a [renderer](../getting-started/installation.md#choosing-a-renderer), which draws the pages in the browser with React, Vue or Svelte. Your server delivers its files, so you don't need Node.

To make the panel available, register it with your application:

Add its provider to `bootstrap/providers.php`. The panel's address is its ID, so a panel called `admin` is at `/admin`.

If you run `php artisan halogen:install`, it does all of this for you. The [installation guide](../getting-started/installation.md) explains each step.

## Adding pages to a panel

A panel starts empty. You add what your team needs, one line at a time:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\OrderResource;

->resources([OrderResource::class]);
```

- A [resource](../resources/index.md) manages the records of a model, such as orders.
- A [page](custom-pages.md) holds anything else, such as settings.
- A [dashboard](../widgets/dashboards.md) shows numbers and charts.
- A [plugin](../plugins/index.md) adds features that someone else wrote. Pass it to `plugins`.

The installer's panel calls `discover(app_path('Admin'))`, which adds every resource, page and dashboard in that directory and the ones below it. They follow the names of their files. Abstract classes are left out.

You may also list classes yourself. Pass resources to `resources`, and pages and dashboards to `pages`. The classes that you list come first, in your order. With `discover`, a class that you list isn't added twice.

In production, `php artisan optimize` [stores the list of classes](../production/performance.md#caching-the-panels-files), so that no request reads the directory.

The test that the installer writes checks everything you registered. For example, if a field takes a column that its table doesn't have, the test fails with a message that tells you what to fix.

This is the panel of our example store, with its resources and its dashboard:

```php title="app/Providers/AdminPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\Dashboards\ShopDashboard;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\Plugins\StockAlerts;
use App\Admin\ProductResource;
use App\Admin\ProductTranslations;
use App\Admin\TagResource;
use Halogen\Mcp\Mcp;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class AdminPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('admin')
            ->brandName('Shop')
            ->renderer(React::class)
            ->accessFor('open-admin')
            ->accessTokens()
            ->mcp(Mcp::make())
            // The store sells in English and Vietnamese, whatever language the team reads.
            ->contentLocale('en', 'English')
            ->contentLocale('vi', 'Vietnamese')
            ->translationDriver(ProductTranslations::class)
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                ProductResource::class,
                CategoryResource::class,
                OrderItemResource::class,
                TagResource::class,
            ])
            ->pages([ShopDashboard::class])
            ->plugins([StockAlerts::make()]);
    }
}
```

## Changing the address

You may serve the panel at another path using the `path` method:

```php title="app/Providers/AdminPanelProvider.php"
->path('staff');
```

To serve it on a host of its own, use `domain`. The panel then answers on that host only, so its path may be `/`:

```php title="app/Providers/WarehousePanelProvider.php"
->domain('warehouse.example.com')
->path('/');
```

## Choosing who may open the panel

The rule you pass to `accessFor` runs for every logged-in user. If it refuses, the user sees a page that says they may not enter. If someone isn't logged in, they go to the login page first.

Each resource and page then has a rule of its own. You may read more about both on the [users page](../users/index.md).

## Choosing the first page

By default, the panel's address shows its home dashboard. If your team starts the day somewhere else, you may send them there instead.

For a page of the panel, pass a function to `homeUrlUsing`, as the [warehouse panel](#multiple-panels) below does to open on its orders. For any other address, use the `homeUrl` method:

```php title="app/Providers/AdminPanelProvider.php"
->homeUrl('https://shop.example.com');
```

The logo leads to the same address. A panel can't have both a home URL and a home dashboard, and the panel's test fails if you set them together.

## Having more than one panel

One panel is enough for most teams. If admins and staff share their work, let [policies](../users/policies.md) decide what each of them may do. A second panel makes sense if a group needs its own address, its own first page or its own rule for who may enter.

If each of your customers needs the same pages with their own records, you don't need more panels. Use [tenancy](../users/tenancy.md) instead.

To create a second panel, run this command:

```bash tab="React" tab-group="renderer"
php artisan halogen:install warehouse --renderer=react
```

```bash tab="Svelte" tab-group="renderer"
php artisan halogen:install warehouse --renderer=svelte
```

```bash tab="Vue" tab-group="renderer"
php artisan halogen:install warehouse --renderer=vue
```

In our store, the warehouse team packs orders in a panel of their own. It opens on the list of orders and has its menu at the top:

```php title="app/Providers/WarehousePanelProvider.php"
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use Halogen\Panel;
use Halogen\PanelProvider;
use Halogen\React\React;

final class WarehousePanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('warehouse')
            ->brandName('Warehouse')
            ->renderer(React::class)
            ->accessFor('open-warehouse')
            ->resources([OrderResource::class, ProductResource::class])
            ->homeUrlUsing(fn (): string => OrderResource::indexUrl())
            ->topNavigation();
    }
}
```

The argument of `Panel::make` is the panel's ID. It is also the address, unless you set another one with `path`. Name another ability with `accessFor`, so that each panel has its own rule for who may enter.

Two panels can't share the same host and path.

### Linking to another panel

To link to a page of another panel, use `indexUrl` with that panel's ID. The link stays correct when you change the panel's path or host:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\Navigation\NavigationItem;
use Halogen\Schema\Icon;

->resources([OrderResource::class])
->navigationItems([
    NavigationItem::make('Packing table')
        ->urlUsing(fn (): string => OrderResource::indexUrl(panel: 'warehouse'))
        ->icon(Icon::Package)
        ->group('Sales'),
]);
```

A resource also has `createUrl`, `editUrl` and `viewUrl`. Each takes the `panel` as its last argument, and stays within the open panel without it. Pages and dashboards have a `url` method that works the same way.

### Sharing a page between panels

You may register the same page in two panels and give it another address and name in each. The page keeps its form and its access rule. Extend the page, and return what differs:

```php title="app/Warehouse/RatesPage.php"
use App\Admin\Pages\SettingsPage;
use Halogen\Attributes\Slug;

#[Slug('rates')]
final class RatesPage extends SettingsPage
{
    public function navigationLabel(): string
    {
        return 'Rates';
    }
}
```

```php title="app/Providers/WarehousePanelProvider.php"
use App\Warehouse\RatesPage;

->pages([RatesPage::class]);
```

The class may also return another `title`, `cluster`, `navigationGroup` or `navigationSort`. The page that you extend can't be `final`.

### Knowing which panel is open

If your code runs in more than one panel, it may ask which one it is in using `CurrentPanel::is`. In this example, the packer reads where the parcel goes, and the office reads its number:

```php title="app/Admin/Actions/MarkAsShipped.php"
use App\Models\Order;
use Halogen\CurrentPanel;

public static function message(Order $order): string
{
    return CurrentPanel::is('warehouse')
        ? "Order #{$order->number} is on its way to {$order->shipping_country}."
        : "Order #{$order->number} shipped.";
}
```

This also works in a job that you dispatch from the panel.

`CurrentPanel::id()` returns the ID of the panel. Outside a panel, such as in a command, it returns `null`.

## Middleware

You may run your own code on every request to the panel. In this example, a middleware measures how long the server takes to answer:

```php title="app/Http/Middleware/ServerTiming.php"
use Closure;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

final class ServerTiming
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        $started = hrtime(true);
        $response = $next($request);
        $response->headers->set('Server-Timing', 'app;dur='.intdiv(hrtime(true) - $started, 1_000_000));

        return $response;
    }
}
```

Add it to the panel using the `middleware` method:

```php title="app/Providers/AdminPanelProvider.php"
use App\Http\Middleware\ServerTiming;

->middleware([ServerTiming::class]);
```

It runs on every page, including the login page. The session and the user's language are already loaded by then.

:::warning
Halogen brings its own session, CSRF and Inertia middleware. Don't put the panel inside your application's web middleware group. Inertia would run twice, and every visit could fail with a `409` response.
:::

### Running after login

If your middleware needs a user who may open the panel, add it with `authMiddleware` instead. Here, the browser never stores the pages that only the team may see:

```php title="app/Providers/AdminPanelProvider.php"
->middleware(['cache.headers:private;no_cache'])
->authMiddleware(['cache.headers:private;no_store']);
```

It runs before Halogen asks the user to verify their email or enter a second factor. If your panel lets [guests read some pages](../users/authorization.md), there may be no user on those requests, so check first.

In a panel with [tenants](../users/tenancy.md), use `tenantMiddleware` for code that needs the tenant. It runs once Halogen has checked that the user belongs to it.

:::warning
None of these run for the [HTTP API](../ai-and-api/http-api.md) or the [MCP server](../ai-and-api/mcp-server.md). Put a rule that they share in a [policy](../users/authorization.md).
:::

### Writing to the session

The page itself sends some requests, such as the ones that refresh a list. They only read the session, and anything you write there is lost. Ask `SessionUse::isReadOnly` before you write:

```php title="app/Http/Middleware/RememberLastPage.php"
use Closure;
use Halogen\Http\SessionUse;
use Illuminate\Http\Request;
use Symfony\Component\HttpFoundation\Response;

final class RememberLastPage
{
    /** @param Closure(Request): Response $next */
    public function handle(Request $request, Closure $next): Response
    {
        if (! SessionUse::isReadOnly($request)) {
            $request->session()->put('last_page', $request->fullUrl());
        }

        return $next($request);
    }
}
```

## Adding your own routes

You may add routes under the panel's address using `authenticatedRoutes`. Only users who may open the panel can reach them. Guests go to the login page, and other users get a `403` response:

```php title="app/Providers/AdminPanelProvider.php"
use App\Enums\OrderStatus;
use App\Models\Order;
use Illuminate\Routing\Router;

->authenticatedRoutes(fn (Router $router) => $router->get(
    'pending-orders',
    fn (): string => (string) Order::query()->where('status', OrderStatus::Pending)->count(),
));
```

:::warning
Halogen checks that the user may open the panel, and nothing else. If your route reads a record, check in the handler that the user may see it.
:::

For a route that anyone may call, such as a status page, use `routes` in the same way.

Your routes come before the resources, so avoid paths that a resource already uses. In a panel with tenants, they stay directly under the panel's address, without the tenant.

If a form validates against your route while the user types, add Laravel's `HandlePrecognitiveRequests` middleware to the route.

## Handling failed requests

If something fails during a save, the user sees a short message and keeps what they typed. You may change that message for a given status using the `errorNotification` method:

```php title="app/Providers/AdminPanelProvider.php"
->errorNotification(
    413,
    title: 'Too large to save',
    body: 'Each product photo must be under 8 MB. Resize it and try again.',
);
```

Pass a status that means an error. You can't change `422`, because validation errors appear on the fields themselves. If an error already carries a message for the user, such as a policy's refusal, they see that message instead.

If the session has expired, the message includes a **Log in** button. The user may log in and save again. If no answer comes, such as while your application restarts behind a proxy, a message says so and the user may try again.

If you prefer a full error page when a save fails, use `withoutErrorNotifications`:

```php title="app/Providers/AdminPanelProvider.php"
->withoutErrorNotifications();
```

### Finding a failure in your logs

If the server itself fails, with a status of `500` or more, the message and the error page end with the ID of the request. Every line that the request writes to your log has the same ID, so a user can send it to you and you can search for it:

```text
production.ERROR: the disk is full {"userId":3,"exception":"…"} {"request_id":"4bf92f3577b34da6a3ce929d0e0e4736"}
```

The response has the ID too, in its `X-Request-Id` header. If your load balancer sends that header with a request, the panel keeps its ID, as long as it has at most 128 letters, digits and `-`, `_`, `.` or `:`. The ID is in Laravel's context as `request_id`, so the jobs that the request dispatches log it as well.

An error that the user can solve, such as a missing record or a refusal, shows no ID.

### Changing the refusal page

A user who opens a page they may not see gets an error page. You may use it to tell them whom to ask. This text appears when the refusal has no message of its own, and `APP_DEBUG` is off:

```php title="app/Providers/AdminPanelProvider.php"
->translations('en', resource_path('messages/en.json'));
```

The file holds the text by its key:

```json {title="resources/messages/en.json"}
{
    "errors.descriptions.forbidden": "Ask an admin for access to this page."
}
```

The [languages page](languages.md) explains how to change any other text of the panel.

## Running code when the panel starts

To run something when your application starts, use the `onBoot` method. It runs after every service provider has booted. This example sends people who are logged in already from your own login page to the panel:

```php title="app/Providers/AdminPanelProvider.php"
use Halogen\PanelInfo;
use Illuminate\Auth\Middleware\RedirectIfAuthenticated;

->onBoot(function (PanelInfo $panel): void {
    RedirectIfAuthenticated::redirectUsing(fn (): string => url($panel->path));
});
```

PHP starts your application for each request, so keep the function quick. Don't run queries in it.

## Serving a panel without pages

If only scripts and AI clients use the panel, you may turn off its pages using `withoutUi`. Turn on its [HTTP API](../ai-and-api/http-api.md), its [MCP server](../ai-and-api/mcp-server.md) or both:

```php title="app/Providers/IntegrationsPanelProvider.php"
use App\Admin\CategoryResource;
use App\Admin\CustomerResource;
use App\Admin\OrderItemResource;
use App\Admin\OrderResource;
use App\Admin\ProductResource;
use App\Admin\TagResource;
use Halogen\Api\Api;
use Halogen\Panel;
use Halogen\PanelProvider;

final class IntegrationsPanelProvider extends PanelProvider
{
    public function panel(): Panel
    {
        return Panel::make('integrations')
            ->withoutUi()
            ->accessFor('open-admin')
            ->accessTokens()
            ->api(Api::make())
            ->resources([
                OrderResource::class,
                CustomerResource::class,
                OrderItemResource::class,
                ProductResource::class,
                CategoryResource::class,
                TagResource::class,
            ]);
    }
}
```

Such a panel can't have a renderer, pages, widgets or navigation. The panel shows an error if you add any.

## Where to go next

- Arrange the sidebar on the [navigation page](navigation.md), and set your logo and colors on the [appearance page](appearance.md).
- Build a [settings page or a page of your own](custom-pages.md).
- Send [notifications](notifications.md), and let your team search from the [command palette](command-palette.md).
- Show the panel in [another language or time zone](languages.md).
- Let open pages [follow each other's changes](realtime.md), or [write and discuss together](collaboration.md).

## Available methods

These are the methods on this page. The [panel methods page](../reference/panel-methods.md) lists every method of a panel.

| Option | Method | Does |
|---|---|---|
| Panel | `Panel::make`, `accessFor` | Create a panel with its access rule and ID. |
| Renderer | `renderer` | Draw the pages, or serve only the API and MCP. |
| Address | `path`, `domain` | Set the path and the host. |
| Contents | `discover`, `resources`, `pages`, `plugins` | Register what the panel holds. |
| Options per panel | a class that extends the page | Change a page or plugin in one panel. |
| First page | `homeUrl`, `homeUrlUsing` | Replace the home dashboard with an address. |
| Links | `indexUrl`, `createUrl`, `editUrl`, `viewUrl`, `url` | Link to a page of this panel or another. |
| Current panel | `CurrentPanel::is`, `CurrentPanel::id` | Tell which panel is open. |
| Middleware | `middleware`, `authMiddleware`, `tenantMiddleware` | Run code on every request, after login or under a tenant. |
| Session | `SessionUse::isReadOnly` | Tell whether a session write would be lost. |
| Routes | `routes`, `authenticatedRoutes` | Add routes for everyone or for the panel's users. |
| Errors | `errorNotification`, `withoutErrorNotifications` | Change the messages of failed requests or turn them off. |
| Start | `onBoot` | Run code when the application starts. |
