---
title: Panels
description: Create a panel, choose who may open it, and add pages, middleware and routes to it.
---

## Introduction

A panel is the admin area of your application. It has an address, a login page and a sidebar, and it holds the pages your team works with. This is the smallest one you can write:

::include[../../rust/examples/shop/docs/panels/src/configuration.rs#panels/configuration/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/configuration/admin/panel.go#panels/configuration/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Smallest/AdminPanelProvider.php#panels/configuration/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

A panel needs two things:

- :rust[The first is a rule that decides who may open it, which is usually a method of a [policy](../users/authorization.md).]:go[The first is a rule that decides who may open it, which is usually a method of a [policy](../users/authorization.md).]:php[The first is an ability that decides who may open it, which you [define with Laravel's gate](../users/index.md#panel-access).]
- The second is a [renderer](../getting-started/installation.md#choosing-a-renderer), which draws the pages in the browser with React, Vue or Svelte. Your server delivers its files, so you don't need Node.

To make the panel available, register it with your application:

:::rust
Add `providers.add(admin::panel())` to `src/app.rs`. The panel is then at `/admin`.
:::

:::go
List `admin.Panel()` in `laravel.Options.Packages` in `bootstrap/app.go`. The panel's address is its ID, so a panel called `admin` is at `/admin`.
:::

:::php
Add its provider to `bootstrap/providers.php`. The panel's address is its ID, so a panel called `admin` is at `/admin`.
:::

If you run :rust[`laravel halogen:install`]:go[`laravel halogen:install`]:php[`php artisan halogen:install`], it does all of this for you. The [installation guide](../getting-started/installation.md) explains each step.

## Adding pages to a panel

A panel starts empty. You add what your team needs, one line at a time:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/register]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/options/panel.go#panels/index/register]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Register/AdminPanelProvider.php#panels/index/register]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
- A [resource](../resources/index.md) manages the records of a model, such as orders. Register it with `resource`.
- A [page](custom-pages.md) holds anything else, such as settings. Register it with `page`, or with `custom_page` if you draw it yourself.
- A [dashboard](../widgets/dashboards.md) shows numbers and charts. Register it with `dashboard`.
- A [plugin](../plugins/index.md) adds features that someone else wrote. Register it with `plugin`.

If a page has options that differ between panels, register it with `page_with` or `custom_page_with`. If a plugin takes settings, register it with `plugin_with`.
:::

:::go
- A [resource](../resources/index.md) manages the records of a model, such as orders. Register it with `Resources`.
- A [page](custom-pages.md) holds anything else, such as settings. Register it with `Pages`, or with `CustomPages` if you draw it yourself.
- A [dashboard](../widgets/dashboards.md) shows numbers and charts. Register it with `Dashboards`.
- A [plugin](../plugins/index.md) adds features that someone else wrote. Register it with `Plugins`.
:::

:::php
- A [resource](../resources/index.md) manages the records of a model, such as orders.
- A [page](custom-pages.md) holds anything else, such as settings.
- A [dashboard](../widgets/dashboards.md) shows numbers and charts.
- A [plugin](../plugins/index.md) adds features that someone else wrote. Pass it to `plugins`.

The installer's panel calls `discover(app_path('Admin'))`, which adds every resource, page and dashboard in that directory and the ones below it. They follow the names of their files. Abstract classes are left out.

You may also list classes yourself. Pass resources to `resources`, and pages and dashboards to `pages`. The classes that you list come first, in your order. With `discover`, a class that you list isn't added twice.

In production, `php artisan optimize` [stores the list of classes](../production/performance.md#caching-the-panels-files), so that no request reads the directory.
:::

:::rust
When your application starts, Halogen checks everything you registered. For example, if a link points to a resource that the panel doesn't have, the application stops with a message that tells you what to fix.
:::

:::go
When your application starts, Halogen checks everything you registered. For example, if a link points to a resource that the panel doesn't have, the application stops with a message that tells you what to fix.
:::

:::php
The test that the installer writes checks everything you registered. For example, if a field takes a column that its table doesn't have, the test fails with a message that tells you what to fix.
:::

:::rust
If only some of your installations have a screen, such as the public demo, put it in a [plugin](../plugins/build-a-plugin.md#adding-settings). The plugin reads its settings from the environment, and its `register` adds the screen when they ask for it.
:::

:::go
If only some of your installations have a screen, such as the public demo, read the setting where you build the panel, and add the screen inside an `if`.
:::

:::php
If only some of your installations have a screen, such as the public demo, read the setting from your configuration in `panel`, and add the screen inside an `if`. Keep its class outside the directory that `discover` reads.
:::

This is the panel of our example store, :rust[with its logo, its sidebar groups and its resources:]:go[with its logo, its sidebar groups and its resources:]:php[with its resources and its dashboard:]

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/admin/panel.go#panels/index/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/app/Providers/AdminPanelProvider.php#panels/index/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Changing the address

You may serve the panel at another path using the :rust[`path`]:go[`Path`]:php[`path`] method:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/path]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/options/panel.go#panels/index/path]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Path/AdminPanelProvider.php#panels/index/path]{meta='title="app/Providers/AdminPanelProvider.php"'}

To serve it on a host of its own, use :rust[`domain`]:go[`Domain`]:php[`domain`]. The panel then answers on that host only, so its path may be `/`:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-5]{meta='title="src/warehouse/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/domain/panel.go#panels/index/multiple-panels-5]{meta='title="warehouse/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/multiple-panels-5]{meta='title="app/Providers/WarehousePanelProvider.php"'}

:::go
If the host is outside your `APP_URL`, add it to the application's `TrustHosts` middleware too.
:::

## Choosing who may open the panel

The rule you pass to :rust[`Panel::new`]:go[`NewPanel`]:php[`accessFor`] runs for every logged-in user. If it refuses, the user sees a page that says they may not enter. If someone isn't logged in, they go to the login page first.

Each resource and page then has a rule of its own. You may read more about both on the [users page](../users/index.md).

## Choosing the first page

By default, the panel's address shows its home dashboard. If your team starts the day somewhere else, you may send them there instead.

For a page of the panel, pass a function to :rust[`home_url_with`]:go[`HomeURLFunc`]:php[`homeUrlUsing`], as the [warehouse panel](#multiple-panels) below does to open on its orders. For any other address, use the :rust[`home_url`]:go[`HomeURL`]:php[`homeUrl`] method:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/home-url]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/options/panel.go#panels/index/home-url]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/home-url]{meta='title="app/Providers/AdminPanelProvider.php"'}

The logo leads to the same address. A panel can't have both a home URL and a home dashboard, and :rust[the application doesn't start]:go[the application doesn't start]:php[the panel's test fails] if you set them together.

## Having more than one panel [#multiple-panels]

One panel is enough for most teams. If admins and staff share their work, let [policies](../users/policies.md) decide what each of them may do. A second panel makes sense if a group needs its own address, its own first page or its own rule for who may enter.

If each of your customers needs the same pages with their own records, you don't need more panels. Use [tenancy](../users/tenancy.md) instead.

To create a second panel, run this command:

:::rust
```bash
laravel make:halogen-panel Warehouse
```
:::

:::go
```bash
laravel make:halogen-panel Warehouse --renderer {renderer}
```
:::

:::php
```bash
php artisan halogen:install warehouse --renderer={renderer}
```
:::

In our store, the warehouse team packs orders in a panel of their own. It opens on the list of orders and has its menu at the top:

::include[../../rust/examples/shop/src/warehouse/mod.rs#panels/index/multiple-panels-1]{meta='title="src/warehouse/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/warehouse/panel.go#panels/index/multiple-panels-1]{meta='title="warehouse/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/WarehousePanelProvider.php#panels/index/multiple-panels-1]{meta='title="app/Providers/WarehousePanelProvider.php"'}

:::rust
The first panel is called `Admin`. Any other panel needs an ID, which you set with the `id` method. Call it right after `Panel::new`, before you add pages, plugins or `on_boot`. If the ID comes later, the application doesn't start.

The ID doesn't change the address, so set `path` as well.
:::

:::go
The first argument of `NewPanel` is the panel's ID. It is also the address, unless you set another one with `Path`.
:::

:::php
The argument of `Panel::make` is the panel's ID. It is also the address, unless you set another one with `path`. Name another ability with `accessFor`, so that each panel has its own rule for who may enter.
:::

Two panels can't share the same host and path.

### Linking to another panel

To link to a page of another panel, use :rust[`url_in` with that panel's ID]:go[`IndexURLIn` with that panel]:php[`indexUrl` with that panel's ID]. The link stays correct when you change the panel's path or host:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-4]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/admin/panel.go#panels/index/multiple-panels-4]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/multiple-panels-4]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::rust
`ResourcePage` also has `Create`, `Edit` and `View`. Pages and dashboards have a `url_in` method of their own, and `url` links within the same panel.
:::

:::go
A resource also has `CreateURLIn`, `EditURLIn` and `ViewURLIn`. Pages and dashboards have `URLIn`, and `URL` links within the same panel. For a custom page, use `halogen.PageURLIn` or `halogen.PageURL`.
:::

:::php
A resource also has `createUrl`, `editUrl` and `viewUrl`. Each takes the `panel` as its last argument, and stays within the open panel without it. Pages and dashboards have a `url` method that works the same way.
:::

### Sharing a page between panels

You may register the same page in two panels and give it another address and name in each. The page keeps its form and its access rule:php[. Extend the page, and return what differs]:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-7]{meta='title="src/warehouse/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/rates/panel.go#panels/index/multiple-panels-7]{meta='title="warehouse/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/RatesPage.php#panels/index/multiple-panels-7]{meta='title="app/Warehouse/RatesPage.php"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/multiple-panels-7]{meta='title="app/Providers/WarehousePanelProvider.php"'}

:::rust
If the page belongs to a sidebar group that this panel doesn't have, `without_navigation_group` takes it out of the group. Inside `page_with` you may also set `cluster`, `title`, `navigation_group`, `navigation_sort` and `navigation_badge_with`.
:::

:::go
Each panel gets a page value of its own, so you may call any of the page's methods on it.
:::

:::php
The class may also return another `title`, `cluster`, `navigationGroup` or `navigationSort`. The page that you extend can't be `final`.
:::

### Knowing which panel is open

If your code runs in more than one panel, it may ask which one it is in using :rust[`is_panel`]:go[`CurrentPanel`]:php[`CurrentPanel::is`]. In this example, the packer reads where the parcel goes, and the office reads its number:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/multiple-panels-8]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

::include[../../go/examples/shop/docs/panels/index/multiple-panels/actions/shipped.go#panels/index/multiple-panels-8]{meta='title="admin/mark_as_shipped.go"'}

::include[../../php/examples/shop/docs/app/Panels/MarkAsShipped.php#panels/index/multiple-panels-8]{meta='title="app/Admin/Actions/MarkAsShipped.php"'}

This also works in a job that you dispatch from the panel.

:::rust
If you need the panel itself, such as to read its path, use `halogen::panel::<User>().await?`. Outside a panel, such as in a command, it returns the first panel of those users, while `is_panel` returns `false`.
:::

:::go
Outside a panel, such as in a command, `CurrentPanel` returns `nil`.
:::

:::php
`CurrentPanel::id()` returns the ID of the panel. Outside a panel, such as in a command, it returns `null`.
:::

## Middleware

You may run your own code on every request to the panel. In this example, a middleware measures how long the server takes to answer:

::include[../../rust/examples/shop/src/http/middleware/server_timing.rs#panels/index/middleware-1]{meta='title="src/http/middleware/server_timing.rs"'}

::include[../../go/examples/shop/docs/panels/index/middleware/metrics/timing.go#panels/index/middleware-1]{meta='title="metrics/timing.go"'}

::include[../../php/examples/shop/docs/app/Panels/ServerTiming.php#panels/index/middleware-1]{meta='title="app/Http/Middleware/ServerTiming.php"'}

Add it to the panel using the :rust[`middleware`]:go[`Middleware`]:php[`middleware`] method:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/middleware-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/middleware/admin/panel.go#panels/index/middleware-2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/middleware-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

It runs on every page, including the login page. The session and the user's language are already loaded by then.

:::warning
Halogen brings its own session, CSRF and Inertia middleware. Don't put the panel inside your application's web middleware group. Inertia would run twice, and every visit could fail with a `409` response.
:::

### Running after login

If your middleware needs a user who may open the panel, add it with :rust[`auth_middleware`]:go[`AuthMiddleware`]:php[`authMiddleware`] instead. Here, the browser never stores the pages that only the team may see:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/middleware-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/middleware/cache/panel.go#panels/index/middleware-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/middleware-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

It runs before Halogen asks the user to verify their email or enter a second factor. If your panel lets [guests read some pages](../users/authorization.md), there may be no user on those requests, so check first.

In a panel with [tenants](../users/tenancy.md), use :rust[`tenant_middleware`]:go[`TenantMiddleware`]:php[`tenantMiddleware`] for code that needs the tenant. It runs once Halogen has checked that the user belongs to it.

:::warning
None of these run for :php[the links of uploaded files, ]the [HTTP API](../ai-and-api/http-api.md) or the [MCP server](../ai-and-api/mcp-server.md). Put a rule that they share in a [policy](../users/authorization.md).
:::

### Keeping a value for the whole request

Your middleware may find something that other parts of the panel need too. For example, each packing table in the warehouse ships to one country, and the badge in the sidebar counts the orders to that country.

::::rust
Halogen reads some parts of a page after your middleware has ended: the sidebar and its badges, the props of a [custom page](custom-pages.md#custom-pages) and the error pages. The policies that they ask run then too. A value that your middleware only sets around `next`, such as one in a Tokio task-local, is gone by then.

Laravel's [hidden context](https://laravel.com/rust/docs/0.x/context#hidden-values) lasts until the request ends, so keep the value there:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/hidden-context]{meta='title="src/http/middleware/set_packing_country.rs"'}

Then read it where you need it:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/hidden-context-badge]{meta='title="src/admin/resources/orders.rs"'}

The rule that opens the panel runs before your middleware too, so it can't rely on the value.
::::

:::go
Add the value to the [request's context](https://laravel.com/go/docs/0.x/context#adding-values-of-your-own) and pass that request to `next`. The sidebar, its badges, your pages and the policies that they ask receive a context with the value.

An error page is drawn outside your middleware, so its sidebar doesn't have the value. The rule that opens the panel doesn't have it either, because it also runs before your middleware.
:::

:::php
Keep the value in Laravel's [hidden context](https://laravel.com/docs/context#hidden-context) with `Context::addHidden`. The sidebar, its badges and the policies that they ask run before your middleware ends, so they can read it there.

Only an error page is drawn after your middleware has ended. Don't remove the value after `$next`, because the sidebar of that page needs it too.
:::

### Writing to the session

The page itself sends some requests, such as the ones that refresh a list. They only read the session, and anything you write there is lost. Ask :rust[`is_session_read_only`]:go[`IsSessionReadOnly`]:php[`SessionUse::isReadOnly`] before you write:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/session-read-only]{meta='title="src/http/middleware/remember_last_page.rs"'}

::include[../../go/examples/shop/docs/panels/index/session/last_page.go#panels/index/session-read-only]{meta='title="middleware/last_page.go"'}

::include[../../php/examples/shop/docs/app/Panels/RememberLastPage.php#panels/index/session-read-only]{meta='title="app/Http/Middleware/RememberLastPage.php"'}

## Adding your own routes

You may add routes under the panel's address using :rust[`authenticated_routes`]:go[`AuthenticatedRoutes`]:php[`authenticatedRoutes`]. Only users who may open the panel can reach them. Guests go to the login page, and other users get a `403` response:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/authenticated-routes]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/routes/panel.go#panels/index/authenticated-routes]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Extending/Snippets.php#panels/index/authenticated-routes]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::warning
Halogen checks that the user may open the panel, and nothing else. If your route reads a record, check in the handler that the user may see it.
:::

For a route that anyone may call, such as a status page, use :rust[`routes`]:go[`Routes`]:php[`routes`] in the same way.

Your routes come before the resources, so avoid paths that a resource already uses. In a panel with tenants, they stay directly under the panel's address, without the tenant.

If a form validates against your route while the user types, add :rust[`.precognitive()`]:go[`.Precognitive()`]:php[Laravel's `HandlePrecognitiveRequests` middleware] to the route.

## Handling failed requests [#errors]

If something fails during a save, the user sees a short message and keeps what they typed. You may change that message for a given status using the :rust[`error_notification`]:go[`ErrorNotification`]:php[`errorNotification`] method:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/errors-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/errors/admin/panel.go#panels/index/errors-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/errors-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

Pass a status that means an error. You can't change `422`, because validation errors appear on the fields themselves. If an error already carries a message for the user, such as a policy's refusal, they see that message instead.

If the session has expired, the message includes a **Log in** button. The user may log in and save again. If no answer comes, such as while your application restarts behind a proxy, a message says so and the user may try again.

Something in front of your application, such as a firewall, may refuse a request too. The user then sees a message with its status instead of the firewall's own page, or the message that you set for that status.

If you prefer a full error page when a save fails, use :rust[`without_error_notifications`]:go[`WithoutErrorNotifications`]:php[`withoutErrorNotifications`]:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/without-error-notifications]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/options/panel.go#panels/index/without-error-notifications]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/without-error-notifications]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Finding a failure in your logs

If the server itself fails, with a status of `500` or more, the message and the error page end with the ID of the request. Every line that the request writes to your log has the same ID, so a user can send it to you and you can search for it:

:::rust
```text
ERROR request{id=4bf92f3577b34da6a3ce929d0e0e4736 method=PATCH path=/admin/products/7}: laravel::errors: the disk is full
```
:::

:::go
```text
level=ERROR msg="the disk is full" method=PATCH path=/admin/products/7 request_id=4bf92f3577b34da6a3ce929d0e0e4736
```
:::

:::php
```text
production.ERROR: the disk is full {"userId":3,"exception":"…"} {"request_id":"4bf92f3577b34da6a3ce929d0e0e4736"}
```
:::

The response has the ID too, in its `X-Request-Id` header. If your load balancer sends that header with a request, the panel keeps its ID, as long as it has at most 128 letters, digits and `-`, `_`, `.` or `:`.:php[ The ID is in Laravel's context as `request_id`, so the jobs that the request dispatches log it as well.]

An error that the user can solve, such as a missing record or a refusal, shows no ID.

### Changing the refusal page

A user who opens a page they may not see gets an error page. You may use it to tell them whom to ask. This text appears when the refusal has no message of its own, and `APP_DEBUG` is off:

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/errors-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/errors/catalog/panel.go#panels/index/errors-3]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Panels/Snippets.php#panels/index/errors-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

:::php
The file holds the text by its key:

```json {title="resources/messages/en.json"}
{
    "errors.descriptions.forbidden": "Ask an admin for access to this page."
}
```
:::

The [languages page](languages.md) explains how to change any other text of the panel.

## Running code when the panel starts

To run something :rust[once ]:go[once ]when your application starts, use the :rust[`on_boot`]:go[`OnBoot`]:php[`onBoot`] method. :rust[It runs after Halogen has checked the panel and started its plugins:]:go[It runs after Halogen has checked the panel and started its plugins:]:php[It runs after every service provider has booted. This example sends people who are logged in already from your own login page to the panel:]

::include[../../rust/examples/shop/docs/panels/src/index.rs#panels/index/on-boot]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/index/options/panel.go#panels/index/on-boot]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Extending/Snippets.php#panels/index/on-boot]{meta='title="app/Providers/AdminPanelProvider.php"'}

:rust[If your function returns an error, the application doesn't start.]:go[If your function returns an error, the application doesn't start.]:php[PHP starts your application for each request, so keep the function quick. Don't run queries in it.]

## Serving a panel without pages

If only scripts and AI clients use the panel, you may turn off its pages using :rust[`without_ui`]:go[`WithoutUI`]:php[`withoutUi`]. Turn on its [HTTP API](../ai-and-api/http-api.md), its [MCP server](../ai-and-api/mcp-server.md) or both:

::include[../../rust/examples/shop/docs/integrations/src/http_api.rs#integrations/http-api/7]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/integrations/http-api/admin/integrations.go#integrations/http-api/7]{meta='title="admin/integrations.go"'}

::include[../../php/examples/shop/docs/app/Integrations/IntegrationsPanelProvider.php#integrations/http-api/7]{meta='title="app/Providers/IntegrationsPanelProvider.php"'}

Such a panel can't have a renderer, pages, widgets or navigation. :rust[The application doesn't start if you add any.]:go[The application doesn't start if you add any.]:php[The panel shows an error if you add any.]

## Where to go next

- Arrange the sidebar on the [navigation page](navigation.md), and set your logo and colors on the [appearance page](appearance.md).
- Build a [settings page or a page of your own](custom-pages.md).
- Send [notifications](notifications.md), and let your team search from the [command palette](command-palette.md).
- Show the panel in [another language or time zone](languages.md).
- Let open pages [follow each other's changes](realtime.md), or [write and discuss together](collaboration.md).

## Available methods

These are the methods on this page. The [panel methods page](../reference/panel-methods.md) lists every method of a panel.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Panel | `Panel::new`, `id` | `NewPanel` | `Panel::make`, `accessFor` | Create a panel with its access rule and ID. |
| Renderer | `renderer`, `without_ui` | `Renderer`, `WithoutUI` | `renderer` | Draw the pages, or serve only the API and MCP. |
| Address | `path`, `domain` | `Path`, `Domain` | `path`, `domain` | Set the path and the host. |
| Contents | `resource`, `page`, `custom_page`, `dashboard`, `plugin` | `Resources`, `Pages`, `CustomPages`, `Dashboards`, `Plugins` | `discover`, `resources`, `pages`, `plugins` | Register what the panel holds. |
| Options per panel | `page_with`, `custom_page_with`, `plugin_with`, `without_navigation_group` | the methods of each value | a class that extends the page | Change a page or plugin in one panel. |
| First page | `home_url`, `home_url_with` | `HomeURL`, `HomeURLFunc` | `homeUrl`, `homeUrlUsing` | Replace the home dashboard with an address. |
| Links | `url`, `url_in` | `IndexURLIn`, `CreateURLIn`, `EditURLIn`, `ViewURLIn`, `URL`, `URLIn`, `PageURL`, `PageURLIn` | `indexUrl`, `createUrl`, `editUrl`, `viewUrl`, `url` | Link to a page of this panel or another. |
| Current panel | `is_panel`, `halogen::panel` | `CurrentPanel` | `CurrentPanel::is`, `CurrentPanel::id` | Tell which panel is open. |
| Middleware | `middleware`, `auth_middleware`, `tenant_middleware` | `Middleware`, `AuthMiddleware`, `TenantMiddleware` | `middleware`, `authMiddleware`, `tenantMiddleware` | Run code on every request, after login or under a tenant. |
| Session | `is_session_read_only` | `IsSessionReadOnly` | `SessionUse::isReadOnly` | Tell whether a session write would be lost. |
| Routes | `routes`, `authenticated_routes` | `Routes`, `AuthenticatedRoutes` | `routes`, `authenticatedRoutes` | Add routes for everyone or for the panel's users. |
| Errors | `error_notification`, `without_error_notifications` | `ErrorNotification`, `WithoutErrorNotifications` | `errorNotification`, `withoutErrorNotifications` | Change the messages of failed requests or turn them off. |
| Start | `on_boot` | `OnBoot` | `onBoot` | Run code when the application starts. |
