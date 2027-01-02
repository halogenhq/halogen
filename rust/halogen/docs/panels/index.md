# Panels

Create a panel, choose who may open it, and add pages, middleware and routes to it.

## Introduction

A panel is the admin area of your application. It has an address, a login page and a sidebar, and it holds the pages your team works with. This is the smallest one you can write:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).renderer::<React>()
}
```

A panel needs two things:

- The first is a rule that decides who may open it, which is usually a method of a [policy](../users/authorization.md).
- The second is a [renderer](../getting-started/installation.md#choosing-a-renderer), which draws the pages in the browser with React, Vue or Svelte. Your server delivers its files, so you don't need Node.

To make the panel available, register it with your application:

Add `providers.add(admin::panel())` to `src/app.rs`. The panel is then at `/admin`.

If you run `laravel halogen:install`, it does all of this for you. The [installation guide](../getting-started/installation.md) explains each step.

## Adding pages to a panel

A panel starts empty. You add what your team needs, one line at a time:

```rs title="src/admin/mod.rs"
.dashboard::<ShopDashboard>()
.resource::<OrderResource>()
.page::<SettingsPage>()
```

- A [resource](../resources/index.md) manages the records of a model, such as orders. Register it with `resource`.
- A [page](custom-pages.md) holds anything else, such as settings. Register it with `page`, or with `custom_page` if you draw it yourself.
- A [dashboard](../widgets/dashboards.md) shows numbers and charts. Register it with `dashboard`.
- A [plugin](../plugins/index.md) adds features that someone else wrote. Register it with `plugin`.

If a page has options that differ between panels, register it with `page_with` or `custom_page_with`. If a plugin takes settings, register it with `plugin_with`.

When your application starts, Halogen checks everything you registered. For example, if a link points to a resource that the panel doesn't have, the application stops with a message that tells you what to fix.

This is the panel of our example store, with its logo, its sidebar groups and its resources:

```rs title="src/admin/mod.rs"
use halogen::form::FormDefaults;
use halogen::{Colors, Icon, NavigationGroup, Panel};
use halogen_react::React;

use crate::admin::{dashboard, resources};
use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

/// The shop's panel at `/admin`, where the team ships the orders and keeps the
/// catalog.
pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .brand_logo("/logo.svg")
        .dark_mode_brand_logo("/logo-dark.svg")
        .brand_logo_height("1.75rem")
        .favicon("/favicon.svg")
        .colors(Colors::new().primary("#3654d5"))
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog).icon(Icon::Store),
        ])
        // Orders are placed and shipped to the minute.
        .form_defaults(FormDefaults::new().without_seconds())
        .dashboard::<dashboard::ShopDashboard>()
        .resource::<resources::OrderResource>()
        .resource::<resources::CustomerResource>()
        .resource::<resources::ProductResource>()
        .resource::<resources::CategoryResource>()
}
```

## Changing the address

You may serve the panel at another path using the `path` method:

```rs title="src/admin/mod.rs"
.path("/staff")
```

To serve it on a host of its own, use `domain`. The panel then answers on that host only, so its path may be `/`:

```rs title="src/warehouse/mod.rs"
.id::<Warehouse>()
.domain("warehouse.example.com")
.path("/")
```

## Choosing who may open the panel

The rule you pass to `Panel::new` runs for every logged-in user. If it refuses, the user sees a page that says they may not enter. If someone isn't logged in, they go to the login page first.

Each resource and page then has a rule of its own. You may read more about both on the [users page](../users/index.md).

## Choosing the first page

By default, the panel's address shows its home dashboard. If your team starts the day somewhere else, you may send them there instead.

For a page of the panel, pass a function to `home_url_with`, as the [warehouse panel](#multiple-panels) below does to open on its orders. For any other address, use the `home_url` method:

```rs title="src/admin/mod.rs"
.home_url("https://shop.example.com")
```

The logo leads to the same address. A panel can't have both a home URL and a home dashboard, and the application doesn't start if you set them together.

## Having more than one panel

One panel is enough for most teams. If admins and staff share their work, let [policies](../users/policies.md) decide what each of them may do. A second panel makes sense if a group needs its own address, its own first page or its own rule for who may enter.

If each of your customers needs the same pages with their own records, you don't need more panels. Use [tenancy](../users/tenancy.md) instead.

To create a second panel, run this command:

```bash
laravel make:halogen-panel Warehouse
```

In our store, the warehouse team packs orders in a panel of their own. It opens on the list of orders and has its menu at the top:

```rs title="src/warehouse/mod.rs"
use halogen::{Panel, PanelId, ResourcePage};
use halogen_react::React;
use laravel::auth::policy;

use crate::admin::resources::{CustomerResource, OrderResource};
use crate::models::User;

/// The warehouse's panel, where the team packs and ships the orders.
pub struct Warehouse;

impl PanelId for Warehouse {
    const ID: &'static str = "warehouse";
}

/// Who may open the warehouse's panel.
pub struct WarehousePolicy;

#[policy]
impl WarehousePolicy {
    /// The whole team packs orders, admins and staff alike.
    pub fn view_panel(_user: &User) -> bool {
        true
    }
}

pub fn panel() -> Panel<User, Warehouse> {
    Panel::new(WarehousePolicy::view_panel)
        .id::<Warehouse>()
        .path("/warehouse")
        .renderer::<React>()
        .top_navigation()
        .home_url_with(|_user: &User| {
            OrderResource::url_in::<Warehouse>(ResourcePage::Index)
        })
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
}
```

The first panel is called `Admin`. Any other panel needs an ID, which you set with the `id` method. Call it right after `Panel::new`, before you add pages, plugins or `on_boot`. If the ID comes later, the application doesn't start.

The ID doesn't change the address, so set `path` as well.

Two panels can't share the same host and path.

### Linking to another panel

To link to a page of another panel, use `url_in` with that panel's ID. The link stays correct when you change the panel's path or host:

```rs title="src/admin/mod.rs"
.navigation_item(
    NavigationItem::new("Packing table")
        .url_with(|_user: &User| {
            OrderResource::url_in::<Warehouse>(ResourcePage::Index)
        })
        .icon(Icon::Package)
        .group(Department::Sales),
)
```

`ResourcePage` also has `Create`, `Edit` and `View`. Pages and dashboards have a `url_in` method of their own, and `url` links within the same panel.

### Sharing a page between panels

You may register the same page in two panels and give it another address and name in each. The page keeps its form and its access rule:

```rs title="src/warehouse/mod.rs"
.id::<Warehouse>()
.path("/warehouse")
.page_with::<ShippingRatesPage>(|page| {
    page.slug("rates")
        .navigation_label("Rates")
        .without_navigation_group()
})
```

If the page belongs to a sidebar group that this panel doesn't have, `without_navigation_group` takes it out of the group. Inside `page_with` you may also set `cluster`, `title`, `navigation_group`, `navigation_sort` and `navigation_badge_with`.

### Knowing which panel is open

If your code runs in more than one panel, it may ask which one it is in using `is_panel`. In this example, the packer reads where the parcel goes, and the office reads its number:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::is_panel;

use crate::models::Order;
use crate::warehouse::Warehouse;

/// The packer reads where the parcel goes, and the office reads its number.
pub fn shipped_message(order: &Order) -> String {
    let number = &order.number;
    if is_panel::<Warehouse>() {
        format!(
            "Order #{number} is on its way to {}.",
            order.shipping_country
        )
    } else {
        format!("Order #{number} shipped.")
    }
}
```

This also works in a job that you dispatch from the panel.

If you need the panel itself, such as to read its path, use `halogen::panel::<User>().await?`. Outside a panel, such as in a command, it returns the first panel of those users, while `is_panel` returns `false`.

## Middleware

You may run your own code on every request to the panel. In this example, a middleware measures how long the server takes to answer:

```rs title="src/http/middleware/server_timing.rs"
use std::time::Instant;

use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn add_server_timing(request: Request, next: Next) -> Response {
    let started = Instant::now();
    let response = next.run(request).await;
    let duration = started.elapsed().as_millis();
    response.with_header("server-timing", format!("app;dur={duration}"))
}
```

Add it to the panel using the `middleware` method:

```rs title="src/admin/mod.rs"
.middleware(add_server_timing)
```

It runs on every page, including the login page. The session and the user's language are already loaded by then.

:::warning
Halogen brings its own session, CSRF and Inertia middleware. Don't put the panel inside your application's web middleware group. Inertia would run twice, and every visit could fail with a `409` response.
:::

### Running after login

If your middleware needs a user who may open the panel, add it with `auth_middleware` instead. Here, the browser never stores the pages that only the team may see:

```rs title="src/admin/mod.rs"
.middleware(CacheHeaders::new().private().no_cache())
.auth_middleware(CacheHeaders::new().private().no_store())
```

It runs before Halogen asks the user to verify their email or enter a second factor. If your panel lets [guests read some pages](../users/authorization.md), there may be no user on those requests, so check first.

In a panel with [tenants](../users/tenancy.md), use `tenant_middleware` for code that needs the tenant. It runs once Halogen has checked that the user belongs to it.

:::warning
None of these run for the [HTTP API](../ai-and-api/http-api.md) or the [MCP server](../ai-and-api/mcp-server.md). Put a rule that they share in a [policy](../users/authorization.md).
:::

### Writing to the session

The page itself sends some requests, such as the ones that refresh a list. They only read the session, and anything you write there is lost. Ask `is_session_read_only` before you write:

```rs title="src/http/middleware/remember_last_page.rs"
use halogen::is_session_read_only;
use laravel::http::{Next, Request, Response, middleware};

#[middleware]
pub async fn remember_last_page(
    request: Request,
    next: Next,
) -> laravel::Result<Response> {
    if !is_session_read_only(&request) {
        request.session()?.put("last_page", request.full_url());
    }
    Ok(next.run(request).await)
}
```

## Adding your own routes

You may add routes under the panel's address using `authenticated_routes`. Only users who may open the panel can reach them. Guests go to the login page, and other users get a `403` response:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen_react::React;

use crate::models::{Order, OrderStatus, User};
use crate::policies::AdminPolicy;

/// `GET /admin/pending-orders`: how many orders wait for their payment.
async fn pending_orders() -> laravel::Result<String> {
    let pending = Order::query()
        .filter(Order::status.eq(OrderStatus::Pending))
        .count()
        .await?;
    Ok(pending.to_string())
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .authenticated_routes(|route| {
            route.get("/pending-orders", pending_orders);
        })
}
```

:::warning
Halogen checks that the user may open the panel, and nothing else. If your route reads a record, check in the handler that the user may see it.
:::

For a route that anyone may call, such as a status page, use `routes` in the same way.

Your routes come before the resources, so avoid paths that a resource already uses. In a panel with tenants, they stay directly under the panel's address, without the tenant.

If a form validates against your route while the user types, add `.precognitive()` to the route.

## Handling failed requests

If something fails during a save, the user sees a short message and keeps what they typed. You may change that message for a given status using the `error_notification` method:

```rs title="src/admin/mod.rs"
.error_notification(
    StatusCode::PAYLOAD_TOO_LARGE,
    "Too large to save",
    "Each product photo must be under 8 MB. Resize it and try again.",
)
```

Pass a status that means an error. You can't change `422`, because validation errors appear on the fields themselves. If an error already carries a message for the user, such as a policy's refusal, they see that message instead.

If the session has expired, the message includes a **Log in** button. The user may log in and save again. If no answer comes, such as while your application restarts behind a proxy, a message says so and the user may try again.

If you prefer a full error page when a save fails, use `without_error_notifications`:

```rs title="src/admin/mod.rs"
.without_error_notifications()
```

### Finding a failure in your logs

If the server itself fails, with a status of `500` or more, the message and the error page end with the ID of the request. Every line that the request writes to your log has the same ID, so a user can send it to you and you can search for it:

```text
ERROR request{id=4bf92f3577b34da6a3ce929d0e0e4736 method=PATCH path=/admin/products/7}: laravel::errors: the disk is full
```

The response has the ID too, in its `X-Request-Id` header. If your load balancer sends that header with a request, the panel keeps its ID, as long as it has at most 128 letters, digits and `-`, `_`, `.` or `:`.

An error that the user can solve, such as a missing record or a refusal, shows no ID.

### Changing the refusal page

A user who opens a page they may not see gets an error page. You may use it to tell them whom to ask. This text appears when the refusal has no message of its own, and `APP_DEBUG` is off:

```rs title="src/admin/mod.rs"
.translations(
    "en",
    r#"{
    "errors.descriptions.forbidden": "Ask an admin for access to this page."
}"#,
)
```

The [languages page](languages.md) explains how to change any other text of the panel.

## Running code when the panel starts

To run something once when your application starts, use the `on_boot` method. It runs after Halogen has checked the panel and started its plugins:

```rs title="src/admin/mod.rs"
.on_boot(|panel| {
    Box::pin(async move {
        println!("The panel is ready at {}", panel.path());
        Ok(())
    })
})
```

If your function returns an error, the application doesn't start.

## Serving a panel without pages

If only scripts and AI clients use the panel, you may turn off its pages using `without_ui`. Turn on its [HTTP API](../ai-and-api/http-api.md), its [MCP server](../ai-and-api/mcp-server.md) or both:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen::api::Api;

use super::orders::OrderResource;
use super::products::ProductResource;
use crate::admin::resources::{
    CategoryResource, CustomerResource, OrderItemResource,
};
use crate::models::{AccessToken, DatabaseNotification, User};
use crate::policies::AdminPolicy;

pub fn integrations() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .path("/integrations")
        .without_ui()
        .access_tokens::<AccessToken>()
        .api(Api::new())
        .database_notifications::<DatabaseNotification>()
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
        .resource::<OrderItemResource>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
}
```

Such a panel can't have a renderer, pages, widgets or navigation. The application doesn't start if you add any.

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
| Panel | `Panel::new`, `id` | Create a panel with its access rule and ID. |
| Renderer | `renderer`, `without_ui` | Draw the pages, or serve only the API and MCP. |
| Address | `path`, `domain` | Set the path and the host. |
| Contents | `resource`, `page`, `custom_page`, `dashboard`, `plugin` | Register what the panel holds. |
| Options per panel | `page_with`, `custom_page_with`, `plugin_with`, `without_navigation_group` | Change a page or plugin in one panel. |
| First page | `home_url`, `home_url_with` | Replace the home dashboard with an address. |
| Links | `url`, `url_in` | Link to a page of this panel or another. |
| Current panel | `is_panel`, `halogen::panel` | Tell which panel is open. |
| Middleware | `middleware`, `auth_middleware`, `tenant_middleware` | Run code on every request, after login or under a tenant. |
| Session | `is_session_read_only` | Tell whether a session write would be lost. |
| Routes | `routes`, `authenticated_routes` | Add routes for everyone or for the panel's users. |
| Errors | `error_notification`, `without_error_notifications` | Change the messages of failed requests or turn them off. |
| Start | `on_boot` | Run code when the application starts. |
