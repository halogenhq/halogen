# Building a Plugin

Put pages, buttons, widgets and settings in one plugin, and let each panel decide where they appear.

## Introduction

A plugin collects parts of a panel that belong together. Write one when more than one panel needs the same feature, or when you want to share it with other people.

A plugin receives the panel and calls the same methods on it as you do. If you know how to add something to your panel, you know how to add it in a plugin. A few settings, mostly about safety, are [left to the application](#changing-the-settings-of-the-panel).

This page builds Stock alerts. It counts the products that are running low, shows the number in the sidebar, and lets an admin download the list.

## Creating the plugin

This command writes a plugin into your application and adds it to your panel:

```shell
laravel make:halogen-plugin StockAlerts --element
```

With `--element`, its component is a [custom element](../customization/custom-elements.md). Leave the option out to write a component for the panel's renderer, in React, Vue or Svelte.

The plugin shows its element at the end of the sidebar. It names its JavaScript file and lists the element in it:

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::{
    AssetModule, CustomElements, HookComponent, Panel, Plugin, RenderHook,
};
use laravel::config::Section;
use laravel::embed::Embedded;
use serde::Serialize;

use crate::models::User;

/// The settings of the Stock Alerts plugin: each field reads the environment variable
/// that its `#[env(..)]` names, such as `#[env("STOCK_ALERTS_ENABLED", default =
/// true)]`.
#[derive(Clone, Section)]
pub struct StockAlertsConfig {}

/// The plugin's asset module and the files it imports, which the plugin embeds, so
/// that the application needs no copy of them in `public`. The panel serves them at
/// `/vendor/stock-alerts/`.
const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    // The schema version that the bundle in `dist` was built for, which its module
    // lists.
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(
        &self,
        panel: Panel<User>,
        _config: &StockAlertsConfig,
    ) -> Panel<User> {
        panel
            .render_hook::<StockAlertsNotice>(
                RenderHook::SidebarNavEnd,
                StockAlertsNoticeProps {},
            )
            .asset_module(
                AssetModule::embedded(
                    CustomElements,
                    "stock-alerts",
                    BUNDLE,
                    "stock-alerts.js",
                )
                .components([StockAlertsNotice::COMPONENT])
                .schema(1),
            )
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockAlertsNoticeProps {}

pub struct StockAlertsNotice;

impl HookComponent for StockAlertsNotice {
    const COMPONENT: &'static str = "StockAlertsNotice";
    type Props = StockAlertsNoticeProps;
}
```

Every plugin has these parts:

- `ID` is a name that no other plugin on the panel has. Use lowercase words with hyphens.
- `SCHEMA` is the version of Halogen's data format that your JavaScript was built for. The command fills it in. If Halogen moves to another version, the application doesn't start until you update the plugin.
- `register` receives the panel and adds your content to it.

`Config` is the type of the [settings](#adding-settings). Use `()` if there are none.

## Adding the content

The finished plugin adds a notice, a page to download the list and its own JavaScript.

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::{
    AnyPanel, AssetModule, CustomElements, HookComponent, HookPage, Panel, Plugin,
    RenderHook,
};
use laravel::auth::Authenticated;
use laravel::config::Section;
use laravel::db::Builder;
use laravel::embed::Embedded;
use laravel::http::{IntoResponse, Response, header};
use serde::Serialize;

use crate::models::{Product, ProductPolicy, ProductStatus, User};

/// The settings of the Stock alerts plugin, which the deploy sets.
#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    /// An active product with fewer units in stock than this runs low.
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}

const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

/// Counts the products that run low on stock, at the end of the sidebar unless the
/// panel places it elsewhere, for those who reorder them.
#[derive(Default)]
pub struct StockAlerts {
    place: Option<RenderHook>,
}

impl StockAlerts {
    /// Shows the notice at `hook` rather than at the end of the sidebar's navigation.
    pub fn render_hook(mut self, hook: RenderHook) -> Self {
        self.place = Some(hook);
        self
    }
}

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(
        &self,
        panel: Panel<User>,
        config: &StockAlertsConfig,
    ) -> Panel<User> {
        let threshold = config.threshold;
        let place = self.place.unwrap_or(RenderHook::SidebarNavEnd);
        panel
            .render_hook_with::<StockAlertsNotice>(place, |hook| {
                hook.props_with(move |_admin: User, _page: HookPage| async move {
                    Ok(StockAlertsNoticeProps {
                        count: low_on_stock(threshold).count().await?,
                        threshold,
                        url: laravel::url::route(download, ())?,
                    })
                })
                .visible_for(ProductPolicy::create)
            })
            .authenticated_routes(|route| {
                route.get("/stock-alerts/low-stock", download);
            })
            .asset_module(
                AssetModule::embedded(
                    CustomElements,
                    "stock-alerts",
                    BUNDLE,
                    "stock-alerts.js",
                )
                .components([StockAlertsNotice::COMPONENT])
                .stylesheets(["stock-alerts.css"])
                .schema(1),
            )
    }

    /// Refuses to start with a threshold that no product could run below.
    async fn boot(
        &self,
        _panel: &AnyPanel<User>,
        config: &StockAlertsConfig,
    ) -> laravel::Result<()> {
        if config.threshold > 0 {
            Ok(())
        } else {
            Err(laravel::Error::msg(format!(
                "STOCK_ALERTS_THRESHOLD is {}, but a product runs low below a number of \
                 units, such as 10",
                config.threshold
            )))
        }
    }
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct StockAlertsNoticeProps {
    /// How many active products run low.
    pub count: u64,
    /// The number of units that they have fewer of.
    pub threshold: i32,
    /// Where their list downloads, as a CSV file.
    pub url: String,
}

pub struct StockAlertsNotice;

impl HookComponent for StockAlertsNotice {
    const COMPONENT: &'static str = "StockAlertsNotice";
    type Props = StockAlertsNoticeProps;
}

/// `GET /admin/stock-alerts/low-stock`: the products that run low, fewest first, as
/// CSV.
async fn download(
    Authenticated(user): Authenticated<User>,
    config: Section<StockAlertsConfig>,
) -> laravel::Result<Response> {
    ProductPolicy::create(&user).authorize()?;
    let products = low_on_stock(config.threshold)
        .order_by(Product::stock.asc())
        .get()
        .await?;
    let mut csv = String::from("sku,name,stock\n");
    for product in products {
        let (sku, name) = (field(&product.sku), field(&product.name));
        csv.push_str(&format!("{sku},{name},{}\n", product.stock));
    }
    Ok((
        [
            (header::CONTENT_TYPE, "text/csv; charset=utf-8"),
            (
                header::CONTENT_DISPOSITION,
                r#"attachment; filename="low-stock.csv""#,
            ),
        ],
        csv,
    )
        .into_response())
}

/// The active products with fewer than `threshold` units in stock.
fn low_on_stock(threshold: i32) -> Builder<Product> {
    Product::query()
        .filter(Product::status.eq(ProductStatus::Active))
        .filter(Product::stock.lt(threshold))
}

/// A CSV field: quoted, with its quotes doubled, when it holds a comma, a quote or a
/// line break.
fn field(text: &str) -> String {
    if text.contains([',', '"', '\n', '\r']) {
        format!("\"{}\"", text.replace('"', "\"\""))
    } else {
        text.to_owned()
    }
}
```

The [render hook](../customization/render-hooks.md) checks the policy before it shows the notice, and the download checks it again. A user can open the address of the download directly, so hiding the notice isn't enough.

### Drawing the notice

The element that the command wrote only shows a fixed text. Change `stock_alerts/dist/stock-alerts-notice.js` to draw the values that the server sends:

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

The command doesn't write a stylesheet. Create the one that the plugin lists in the same directory. The application doesn't start without it:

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
| [Resources](../resources/index.md) and [pages](../panels/custom-pages.md) | `resource`, `page`, `custom_page` |
| [Links and groups](../panels/navigation.md) in the sidebar | `navigation_item`, `navigation_group`, `navigation_groups` |
| [Content on existing pages](../customization/render-hooks.md) | `render_hook`, `render_hook_with` |
| [JavaScript and CSS](../customization/custom-components.md#registering-the-component) | `asset_module`, `stylesheet` |
| [Widgets](#adding-a-widget) on the dashboard | `widget`, `widget_with` |
| [Columns, filters and actions](../resources/listing-records.md#extend-several-lists) on many lists | `resources_with` |
| [Routes](../panels/index.md#adding-your-own-routes) | `routes`, `authenticated_routes` |
| [Permissions](../users/authorization.md#answering-before-the-policies) | `authorize_with` |
| [Second factors](../users/multi-factor-authentication.md#writing-your-own-factor) | `multi_factor_authentication_provider` |

Only call methods of the panel in `register`. Halogen also runs it once with the default settings, before it reads the environment, to find the plugins that yours adds. Don't write files or send requests there.

### Adding to the lists of the panel

A plugin may add a column, a filter or an action to resources that it didn't write. Use `resources_with`, and choose the resources by their slug. This one marks the products that sold out:

```rs title="src/admin/plugins/stock_alerts.rs"
use std::collections::BTreeMap;

use halogen::json::Value;
use halogen::{Panel, PanelColumn, Plugin};

use crate::models::{Product, User};

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.resources_with(|resource, additions| match resource.slug() {
            "products" => additions
                .add_column(PanelColumn::new("sold_out", sold_out).label("Sold out")),
            _ => additions,
        })
    }
}

/// A mark for each listed product without a unit in stock, by the slug of its URL.
async fn sold_out(
    _resource: &str,
    slugs: &[String],
    _user: Option<&User>,
) -> laravel::Result<BTreeMap<String, Value>> {
    let products = Product::query()
        .filter(Product::slug.is_in(slugs) & Product::stock.eq(0))
        .get()
        .await?;
    Ok(products
        .into_iter()
        .map(|product| (product.slug, Value::from("Sold out")))
        .collect())
}
```

Halogen calls the function once for each resource when the application starts, after every plugin has added its own. The user must still be allowed to open the list.

The second argument has these methods for a plugin. [Extending several resources](../resources/listing-records.md#extend-several-lists) shows each of them:

| To add | In code |
|---|---|
| A column or a filter | `add_column`, `add_filter` |
| A button on each row or above a record | `add_record_action`, `add_record_header_action` |
| A button above the list or for the selection | `add_header_action`, `add_bulk_action` |

Names must be unique on each list. If another plugin may use the same word, start yours with the name of your plugin.

### Offering a resource to AI

The [assistant and AI apps](../ai-and-api/resource-access.md) can't use the resources of your plugin until the application opens them. In the resource's `ai` method, name everything that may be useful to AI, including writes and actions. The application then opens [all of it at once](../ai-and-api/resource-access.md#opening-the-resource-of-a-plugin), so list it in your README. Without the method, the application opens reading.

The application doesn't start if your plugin calls `open_to_ai` itself.

## Letting the panel choose

A plugin may have methods of its own, so that each panel can use it differently. Stock alerts has one for the place of the notice:

```rs title="src/admin/mod.rs"
.plugin_with(StockAlerts::default().render_hook(RenderHook::SidebarNavStart))
```

Give such a setting a default, so that the plugin also works without it. The Catalog links plugin lets each panel choose a sidebar group for its Storefront link:

```rs title="src/admin/plugins/catalog_links.rs"
use halogen::i18n::Label;
use halogen::{Icon, NavigationItem, Panel, Plugin};
use halogen_react::React;
use laravel::config::Section;

use crate::admin::Department;
use crate::models::User;
use crate::policies::AdminPolicy;

/// Where the shop's storefront lives, which the deploy sets.
#[derive(Clone, Section)]
pub struct CatalogLinksConfig {
    #[env("STOREFRONT_URL", default = "https://shop.example")]
    pub storefront: String,
}

/// Links the panel to the shop's storefront.
#[derive(Default)]
pub struct CatalogLinks {
    group: Option<Label>,
}

impl CatalogLinks {
    /// Files the Storefront link under the panel's sidebar `group`.
    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.group = Some(group.into());
        self
    }
}

impl Plugin<User> for CatalogLinks {
    const ID: &'static str = "catalog-links";
    const SCHEMA: u32 = 1;
    type Config = CatalogLinksConfig;

    fn register(
        &self,
        panel: Panel<User>,
        config: &CatalogLinksConfig,
    ) -> Panel<User> {
        let storefront = NavigationItem::new("Storefront")
            .url(config.storefront.clone())
            .icon(Icon::Store)
            .open_url_in_new_tab();
        panel.navigation_item(match self.group.clone() {
            Some(group) => storefront.group(group),
            None => storefront,
        })
    }
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .plugin_with(CatalogLinks::default().navigation_group(Department::Catalog))
}
```

### Placing pages in the sidebar

If your plugin has resources or pages, let the panel put them in a [group or a cluster](../panels/navigation.md#clusters). `Placement` keeps that choice for you:

```rs title="src/admin/plugins/tag_manager.rs"
use halogen::form::{Form, TextInput};
use halogen::i18n::Label;
use halogen::table::{Table, TextColumn};
use halogen::{Cluster, NavigationItem, Panel, Placement, Plugin};

use crate::models::{Tag, TagPolicy, User};

#[halogen::resource(model = Tag, policy = TagPolicy, configuration = Placement)]
impl halogen::ResourceHooks for TagResource {
    fn form(form: Form<Tag>) -> Form<Tag> {
        form.components((
            TextInput::new(Tag::name).required(),
            TextInput::new(Tag::slug).required(),
        ))
    }

    fn table(table: Table<Tag>) -> Table<Tag> {
        table.columns([TextColumn::new(Tag::name)])
    }
}

#[derive(Default)]
pub struct TagManager {
    placement: Placement,
}

impl TagManager {
    pub fn cluster<C: Cluster>(mut self) -> Self {
        self.placement = self.placement.cluster::<C>();
        self
    }

    pub fn navigation_group(mut self, group: impl Into<Label>) -> Self {
        self.placement = self.placement.navigation_group(group);
        self
    }
}

impl Plugin<User> for TagManager {
    const ID: &'static str = "tag-manager";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        let guide =
            NavigationItem::new("Tag guide").url("https://shop.example/tag-guide");
        panel
            .configured_resource(TagResource::with_configuration(
                self.placement.clone(),
            ))
            .navigation_item(match self.placement.sidebar_group() {
                Some(group) => guide.group(group),
                None => guide,
            })
    }
}
```

A resource receives the placement as its configuration. The `configuration` in its attribute names the type, `with_configuration` gives it a value, and `configured_resource` adds the result to the panel. For a page, use `page_with` or `custom_page_with` and call `placement` in its function.

If the panel sets both, the cluster wins. `sidebar_group` returns the group for your other links, or `None` when there isn't one. For a cluster, it returns the group that the cluster is in.

### Reading the plugin during a request

Your routes and pages may need the settings of the open panel. Read the plugin with `halogen::plugin`:

```rs title="src/admin/plugins/catalog_links.rs"
use halogen::i18n::Label;
use halogen::{Panel, Plugin};

use crate::models::User;

#[derive(Default)]
pub struct CatalogLinks {
    group: Option<Label>,
}

impl Plugin<User> for CatalogLinks {
    const ID: &'static str = "catalog-links";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.authenticated_routes(|route| {
            route.get("/catalog-links/group", group);
        })
    }
}

/// `GET /admin/catalog-links/group`: the sidebar group of this panel's Storefront
/// link.
async fn group() -> laravel::Result<String> {
    let links = halogen::plugin::<CatalogLinks>().await?;
    Ok(links.group.as_ref().map(Label::text).unwrap_or_default())
}
```

Code that can't wait, such as the data of a component as it serializes, calls `halogen::plugin_now` instead. It returns `None` where no panel is open.

These functions tell you more about the request:

- `halogen::user_name` returns the name of a user, as the panel shows it.
- `halogen::record_links` returns the title and the page of records that the user may see, from the type and the keys of a polymorphic relation. Show the record that a file or a comment belongs to with it.
- `halogen::i18n::locale` returns the language of the page.
- `halogen::tenancy::id` returns a text that names the open [tenant](../users/tenancy.md), such as `Store:3`.
- `halogen::tenancy::key_as::<i64>()` returns its key alone, for a query. You don't need to know the model of the tenant. If you do, `tenancy::key::<Store>()` returns the key in the type of the model.

### Reading records as the user

If your plugin shows records of a resource that it didn't write, don't query the table yourself. Ask the panel for the records that the user may see:

```rs title="src/admin/pending_orders.rs"
use halogen::records::ListQuery;

use crate::models::User;

/// The keys of the pending orders that `user` may see.
pub async fn pending_orders(user: &User) -> laravel::Result<Vec<String>> {
    let panel = halogen::panel::<User>().await?;
    let orders = panel.records(user, "orders").await?;
    let page = orders.list(ListQuery::new().tab("pending")).await?;
    Ok(page.records.into_iter().map(|order| order.key).collect())
}
```

`halogen::panel` returns the open panel. `records` takes a user and the slug of a resource. It follows the policy of the resource, and only returns records of the open tenant.

### Changing records as the user

To change a record for the user, read it first and pass its version to `update`:

```rs title="src/admin/plugins/stock_alerts.rs"
use serde_json::{Map, json};

use crate::models::User;

/// Archives a product that its supplier stopped making.
pub async fn archive(user: &User, key: &str) -> laravel::Result<()> {
    let panel = halogen::panel::<User>().await?;
    let products = panel.records(user, "products").await?;
    let product = products.read(key).await?;
    let values = Map::from_iter([("status".to_owned(), json!("archived"))]);
    products.update(key, product.version, values).await?;
    Ok(())
}
```

This does what a save on the edit page does. The policy decides, the form's rules check the values, the [hooks](../resources/lifecycle-hooks.md) run and the [activity log](../resources/activity-log.md) names the user. Give only the fields that you change, by their names in the form. The others stay as they are.

If somebody saved the record after you read it, the update is refused with `ResourceError::Stale`. Without a version, it replaces what they wrote.

`create` and `delete` work the same way, and `run` runs one of the resource's actions. To find out whether a call would be allowed without changing anything, use `check_create`, `check_update`, `check_delete` or `check_run`. Show your button only if the answer is yes. These calls can't upload a file, and can't run an action that asks for a password.

## Adding settings

Some settings belong to the application and not to one panel, such as the number of units at which stock is low. Read those from the environment:

```rs title="src/admin/plugins/stock_alerts.rs"
use laravel::config::Section;

#[derive(Clone, Section)]
pub struct StockAlertsConfig {
    #[env("STOCK_ALERTS_THRESHOLD", default = 10)]
    pub threshold: i32,
}
```

Set `Config` to this type, and the panel passes it to `register` and `boot`.

### Registering migrations and services

A plugin in a crate of its own may also bring migrations, listeners and commands. Add a service provider in `providers`:

```rs title="rust/src/lib.rs"
use halogen::{Panel, PanelId, PanelUser, Plugin};
use laravel::config::{Config, Env, Section};
use laravel::container::Registrar;
use laravel::foundation::{Providers, ServiceProvider};

laravel::db::migrations!(fn migrations = "database/migrations");

/// The banner's message, which the deploy sets.
#[derive(Clone, Section)]
pub struct MaintenanceBannerConfig {
    #[env("MAINTENANCE_BANNER_MESSAGE", default = "")]
    pub message: String,
}

/// What the crate registers in the application beyond its panels.
pub struct MaintenanceBannerServiceProvider;

impl ServiceProvider for MaintenanceBannerServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.discover(env!("CARGO_CRATE_NAME"), env);
    }

    fn register(&self, app: &mut Registrar) {
        app.migrations().add(migrations());
        app.discover(env!("CARGO_CRATE_NAME"));
    }
}

#[derive(Default)]
pub struct MaintenanceBanner;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for MaintenanceBanner {
    const ID: &'static str = "maintenance-banner";
    const SCHEMA: u32 = 1;
    type Config = MaintenanceBannerConfig;

    fn providers(&self, providers: &mut Providers) {
        providers.add(MaintenanceBannerServiceProvider);
    }

    fn register(
        &self,
        panel: Panel<U, P>,
        _config: &MaintenanceBannerConfig,
    ) -> Panel<U, P> {
        panel
    }
}
```

Laravel registers each type of provider once, even if several panels use the plugin.

If your plugin adds another plugin only when a setting is on, always add the other plugin's providers in `providers`. Halogen looks for them with your default settings, so it can't find them in `register`.

### Deleting old rows

If your plugin writes a row each time something happens, its table grows until somebody deletes the old ones. Delete them in the panel's [cleanup](../production/queues-and-files.md#schedule-halogenprune) using the `on_prune` method. Say that Stock alerts keeps a row for each email that it sent:

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::{Panel, Plugin};
use laravel::db;
use laravel::prelude::*;

use crate::models::User;

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.on_prune("stock alert emails", || async {
            db::table("stock_alert_emails")
                .filter(db::col("sent_at").lt(laravel::now() - 30.days()))
                .delete()
                .await
        })
    }
}
```

The function returns how many rows it deleted, and `halogen:prune` prints that number with your name for them, such as "Deleted 12 stock alert emails". If the function fails, the command reports the error and goes on with the rest.

The function runs once for each panel that has the plugin. If two panels keep the rows for a different time, the shorter one decides.

### Calling an address that a user typed

If an admin may type the address of another service in your settings, such as where to send a notice, check that it is on the public internet. Otherwise a typed address could reach a server inside your own network. Check it when the admin saves it, and again before each request:

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::public_network;
use laravel::http::client;
use serde_json::json;

/// Tells the address in the settings that a product runs low.
pub async fn notify(url: &str, sku: &str) -> laravel::Result<()> {
    public_network::check(url, &[])?;
    client::post(url)
        .configure_transport(public_network::transport(&[]))
        .json(json!({ "low_stock": sku }))
        .ensure_successful()
        .await?;
    Ok(())
}
```

`public_network::check` returns an `AddressError` that tells you what is wrong, so that you can show it below the field:

| Error | The address |
|---|---|
| `NotUrl` | Isn't a URL with a host. |
| `NotHttps` | Doesn't start with `https`. |
| `NotPublic` | Is a private, local or reserved IP address, or writes its host as a number. |
| `UserInfo` | Holds a user name or a password. |

`public_network::transport` prepares Laravel's HTTP client for the request. It looks up the host, refuses it if one of its addresses isn't public, and connects to the address that it looked up. It uses no proxy, and the answer to a redirect is the redirect itself.

For a service inside your network, let the application name its host. Both functions take the list of allowed hosts as their last argument. An allowed host may be private and may use `http`.

### Checking the settings at startup

The `boot` method runs when the application starts. Return an error to stop it, for example when a setting makes no sense or the plugin can't work with the panel:

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::{AnyPanel, Panel, Plugin};

use crate::models::User;

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = StockAlertsConfig;

    fn register(
        &self,
        panel: Panel<User>,
        _config: &StockAlertsConfig,
    ) -> Panel<User> {
        panel
    }

    async fn boot(
        &self,
        panel: &AnyPanel<User>,
        config: &StockAlertsConfig,
    ) -> laravel::Result<()> {
        if panel.has_tenancy() {
            return Err(laravel::Error::msg(format!(
                "the panel `{}` has tenants, and Stock alerts counts every store's products",
                panel.id()
            )));
        }
        if config.threshold > 0 {
            Ok(())
        } else {
            Err(laravel::Error::msg(
                "STOCK_ALERTS_THRESHOLD is under 1 unit",
            ))
        }
    }
}
```

The `AnyPanel` value describes the finished panel. You may use it to check that the panel has a resource which yours needs, or that another plugin is there. It holds these values:

| To read | In code |
|---|---|
| Its name and address | `id`, `path`, `domain` |
| What draws it | `renderer` |

| Its languages | `locale`, `locales` |
| The languages of its records | `content_locales` |
| Its tenants | `has_tenancy`, `tenant_model` |
| Its resources | `resources`, `has_resource` |

| Its plugins | `plugin_ids`, `has_plugin` |

The application may check its own panel in the same way, using [`on_boot`](../panels/index.md#running-code-when-the-panel-starts). That function runs after the plugins have started.

## Adding JavaScript to the plugin

Many plugins need none. If yours stores a value for each record, first try a field of the panel, such as a [tags input](../forms/tags-input.md#store-related-values) or a [checkbox list](../forms/checkbox-list.md#store-related-values), with a [related value](../customization/custom-components.md#storing-a-value-in-another-table) that loads and saves it. The field looks and works like every other one, in every renderer. If no field fits, write a [custom element](../customization/custom-elements.md).

A plugin carries its built files inside the crate, so the application has nothing to copy to `public`. Embed the directory, and name the file that registers your components:

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::{AssetModule, CustomElements};
use laravel::embed::Embedded;

const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

pub fn module() -> AssetModule {
    AssetModule::embedded(CustomElements, "stock-alerts", BUNDLE, "stock-alerts.js")
        .components(["StockAlertsNotice"])
        .stylesheets(["stock-alerts.css"])
        .schema(1)
}
```

The second value is the directory in the address, so these files are at `/vendor/stock-alerts/`. Use your plugin's ID, so that no other module has the same name. The directory can't be `halogen` or start with `halogen-`.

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

Compile it and put the result beside your JavaScript. If a file that you list is missing, the application doesn't start.

### Supporting more than one renderer

A custom element works in every panel. If you also have a component for one renderer, such as one that uses its [panel controls](../customization/panel-controls.md), add both. Give each module the ID of its renderer, which is `react`, `vue` or `svelte`, and the panel loads the ones that are made for it. Here, the notice has a component for React and a custom element:

```rs title="src/admin/plugins/stock_alerts.rs"
use halogen::{AssetModule, CustomElements, Panel, Plugin, RendererId};
use laravel::embed::Embedded;

use crate::models::User;

const BUNDLE: Embedded = laravel::embed!("src/admin/plugins/stock_alerts/dist");

/// The notice as a React component, which a React panel loads, named by the
/// renderer's ID, so that the plugin doesn't depend on its crate.
fn react() -> AssetModule {
    AssetModule::embedded(
        RendererId("react"),
        "stock-alerts",
        BUNDLE,
        "react/stock-alerts.js",
    )
    .components(["StockAlertsNotice"])
    .schema(1)
}

/// The notice as a custom element, which a panel of any other renderer loads.
fn elements() -> AssetModule {
    AssetModule::embedded(CustomElements, "stock-alerts", BUNDLE, "stock-alerts.js")
        .components(["StockAlertsNotice"])
        .stylesheets(["stock-alerts.css"])
        .schema(1)
}

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.asset_module(react()).asset_module(elements())
    }
}
```

A panel that uses Vue or Svelte loads the custom element. To give it a component too, write one in that framework, build it into a file of its own and add a module with its ID.

If the plugin has a module for the panel's renderer, the panel skips all of the plugin's custom elements. The modules for that renderer must then list every component that the plugin shows.

## Storing data for a record

Your team may want a different limit for some products. The products table belongs to the application, so the plugin keeps the number in a table of its own:

```rs title="database/migrations/2026_12_17_100000_create_stock_alert_reorder_points_table.rs"
use laravel::db::Transaction;

/// The Stock alerts plugin's own table: the reorder point of each product that has one.
pub async fn migrate(tx: &mut Transaction<'_>) -> laravel::Result<()> {
    tx.schema()
        .create("stock_alert_reorder_points", |table| {
            table.foreign_id("product_id").constrained().cascade_on_delete();
            table.integer("reorder_below");

            table.primary(["product_id"]);
        })
        .await
}
```

Then create the table:

```shell
laravel migrate
```

A related value loads and saves that number with the product. [Custom Components](../customization/custom-components.md#storing-a-value-in-another-table) shows its code and the form field. The field has a component of its own, `StockAlertsReorderPoint`. Register it in the JavaScript file, and list it in the plugin's asset module:

```rs title="src/admin/plugins/stock_alerts.rs"
.asset_module(
    AssetModule::embedded(
        CustomElements,
        "stock-alerts",
        BUNDLE,
        "stock-alerts.js",
    )
    .components([StockAlertsNotice::COMPONENT, ReorderPoint::COMPONENT])
    .stylesheets(["stock-alerts.css"])
    .schema(1),
)
```

The count then uses the limit of the product, or the setting if the product has none:

```rs title="src/admin/plugins/stock_alerts.rs"
/// The active products with fewer units in stock than their reorder point, or than
/// `threshold` for those without one.
fn low_on_stock(threshold: i32) -> Builder<Product> {
    Product::query()
        .filter(Product::status.eq(ProductStatus::Active))
        .filter(db::raw!(
            "stock < coalesce((select reorder_below from stock_alert_reorder_points \
             where product_id = products.id), {threshold})"
        ))
}
```

## Adding a widget

A widget that you add in `register` appears on the dashboard of the panel:

```rs title="src/admin/plugins/stock_alerts.rs" preview="A stat card labelled Out of stock showing 3."
use halogen::widgets::{Context, Stat, StatsOverviewWidget, Widget};
use halogen::{Panel, Plugin};

use crate::models::{Product, User};

/// The products without a unit in stock.
#[derive(Widget)]
pub struct OutOfStock;

impl Widget for OutOfStock {
    type User = User;
    type Filters = ();
    type Content = StatsOverviewWidget;

    async fn content(
        context: &Context<'_, Self>,
    ) -> laravel::Result<StatsOverviewWidget> {
        let sold_out = context
            .scope::<Product>(Product::query())
            .filter(Product::stock.eq(0));
        Ok(StatsOverviewWidget::new([Stat::of(sold_out)
            .label("Out of stock")
            .count()
            .await?]))
    }
}

#[derive(Default)]
pub struct StockAlerts;

impl Plugin<User> for StockAlerts {
    const ID: &'static str = "stock-alerts";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        panel.widget::<OutOfStock>()
    }
}
```

Use `widget_with` to set options of the widget, such as who may see it: `panel.widget_with::<OutOfStock>(|widget| widget.visible_for(ProductPolicy::create))`.

If a dashboard already shows the same figures, it may leave your widget out using `without`:

```rs title="src/admin/dashboard.rs"
use halogen::widgets::Widgets;
use halogen::{Dashboard, PanelPage};

use crate::admin::widgets::{OrdersByStatus, RevenuePerWeek, ShopOverview};
use crate::models::User;

/// The panel's home page: how the shop did over the last month.
pub struct ShopDashboard;

impl PanelPage for ShopDashboard {
    type User = User;
    const SLUG: &'static str = "";
}

impl Dashboard for ShopDashboard {
    type Filters = ();

    fn widgets(widgets: Widgets<User>) -> Widgets<User> {
        widgets
            .add_with::<ShopOverview>(|widget| widget.eager())
            .add::<RevenuePerWeek>()
            .add::<OrdersByStatus>()
            .without::<OutOfStock>()
    }
}
```

## Adding a public page

Use `authenticated_routes` for a route that needs a user. For a route that anyone may open, use `routes`:

```rs title="src/admin/mod.rs"
use halogen::Panel;
use halogen_react::React;

use crate::models::User;
use crate::policies::AdminPolicy;

async fn status() -> &'static str {
    "ok"
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .routes(|route| {
            route.get("/stock-alerts/status", status);
        })
}
```

Guests can read everything that such a route returns, so it must not depend on who is logged in.

## Supporting any user model

The plugins above only work with the `User` of one application. If yours doesn't read anything from the user, accept every type:

```rs title="src/lib.rs"
use halogen::{Icon, NavigationItem, Panel, PanelId, PanelUser, Plugin};

/// Links each panel that installs it to the shop's status page.
#[derive(Default)]
pub struct StatusLink;

impl<U: PanelUser, P: PanelId> Plugin<U, P> for StatusLink {
    const ID: &'static str = "status-link";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<U, P>, _config: &()) -> Panel<U, P> {
        panel.navigation_item(
            NavigationItem::new("Status")
                .url("https://status.shop.example")
                .icon(Icon::Activity)
                .open_url_in_new_tab(),
        )
    }
}
```

[Publishing a Plugin](publish-a-plugin.md#make-it-generic-over-the-applications-user) shows what to do when you need to ask the user something.

## Changing the settings of the panel

Some settings of a panel add up. Every plugin may add links, groups and addresses for the [content security policy](../production/security.md#csp):

```rs title="src/admin/plugins/supplier_catalog.rs"
use halogen::csp::Directive;
use halogen::{Icon, NavigationGroup, NavigationItem, Panel, Plugin};

use crate::admin::Department;
use crate::models::User;

/// Links the catalog to the supplier's, whose product photos the team pastes into
/// descriptions.
#[derive(Default)]
pub struct SupplierCatalog;

impl Plugin<User> for SupplierCatalog {
    const ID: &'static str = "supplier-catalog";
    const SCHEMA: u32 = 1;
    type Config = ();

    fn register(&self, panel: Panel<User>, _config: &()) -> Panel<User> {
        let catalog = NavigationGroup::new(Department::Catalog).icon(Icon::Package);
        panel
            .navigation_group(catalog)
            .navigation_item(
                NavigationItem::new("Supplier catalog")
                    .url("https://supplier.example/catalog")
                    .icon(Icon::Truck)
                    .group(Department::Catalog)
                    .open_url_in_new_tab(),
            )
            .content_security_policy(
                Directive::ImgSrc,
                ["https://images.supplier.example"],
            )
    }
}
```

If your plugin shows text, write it in English and ship its translations as [language files](../panels/languages.md#translating-your-own-texts) in a `lang` directory. The application may add a language that you don't have, and change your wording. Users see the English text where theirs is missing.

Register the directory with `app.translations(laravel::embed!("lang"))` in the `register` method of the service provider that your plugin adds in `providers`.

Give a text with a number or a name to Halogen as `Label::count` or `Label::with`, so that each user reads it in their own language.

Other settings have one value. A plugin may set one if nobody else does, such as these:

- the look: `density`, `colors`, `theme_color` and `without_theme_switcher`
- the menu: `navigation_with` and `without_ui`
- the language: `locale_with`, `on_locale_changed` and `translation_driver`
- the user's name and picture: `user_name_with` and `user_avatar_with`
- forms and logins: `form_defaults` and `timebox`

If the panel or another plugin also sets it, the application doesn't start. For example, a plugin can't choose a `density` if the panel has one.

`timebox` is the [least time that a login takes](../users/login.md#make-every-attempt-take-as-long). Set it only if your plugin makes checking a password slower. `form_defaults` changes [every form of the panel](../forms/fields.md#setting-panel-defaults), and not only the forms of your plugin.

Decisions about safety belong to the application. The application doesn't start if a plugin calls `guest_access`, `allow_public_files_disk`, `without_history_encryption`, `without_session_lock`, `assistant` or `content_security_policy_report_only`.

## Reacting to changes

A plugin may listen for the [events](../reference/events.md) that the panel sends when a record changes. By default, a listener runs once the change is saved. If your code must be saved together with the record, use `#[listener(at_dispatch)]`. If it fails, the record isn't saved either.

If your plugin lists the background jobs of the application, leave [imports](../resources/importing.md) to Halogen. `halogen::import::is_run` tells you whether a workflow is an import. Don't offer to retry or cancel one, because the panel has its own **Try again** button.

If an action of your plugin changes your own tables, the activity log can't see it. Report the change with `action::changed(ActionChange::new(..))`, which takes a name, a label and the values before and after. This only works while the action runs on a record. [Activity Log](../resources/activity-log.md#record-an-actions-own-changes) has an example.

To follow the actions that run in the background, listen for `QueuedActionStarted` and `QueuedActionEnded`. Both hold the [run's ID, its tenant and its user](../reference/events.md#queued-action-events). The jobs themselves have names that begin with `halogen.actions.`, so a list of the application's jobs can leave them out.

If an action calls another service, use `without_database_transactions` on its definition. The database then doesn't stay locked while you wait for an answer. [Actions](../actions/index.md#call-a-service) shows how.

## Testing the plugin

`assert_plugin_conforms` checks what the application checks at startup. It also compares the fixed data of each component with its JSON Schema.

Data that you load in a function is only known during a request, so check it with `assert_render_hook_props`. Then test your own code, such as who may download the list:

```rs title="tests/admin/stock_alerts_plugin.rs"
use app::admin::plugins::StockAlerts;
use app::models::{Product, User};
use halogen::testing::assert_plugin_conforms;
use halogen::testing::prelude::*;
use halogen_react::React;
use laravel::model::create;
use laravel::testing::prelude::*;

#[test]
fn stock_alerts_conforms() {
    assert_plugin_conforms::<User, React>(StockAlerts::default());
}

/// The active products with fewer than 10 units, fewest first: one with 3 and the seed's
/// studio headphones, which only an admin may download.
#[laravel::test]
async fn admins_download_the_products_that_run_low(
    app: Application,
) -> laravel::Result<()> {
    let low = create!(Product::factory() { stock: 3 }).await?;
    create!(Product::factory() { stock: 40 }).await?;

    app.get("/admin/stock-alerts/low-stock")
        .await
        .assert_redirect_to("/admin/login");
    let staff = User::factory().staff().create().await?;
    app.get("/admin/stock-alerts/low-stock")
        .acting_as(&staff)
        .await
        .assert_forbidden();
    let admin = User::factory().create().await?;
    let download = app
        .get("/admin/stock-alerts/low-stock")
        .acting_as(&admin)
        .await;
    download.assert_ok();
    assert_eq!(
        download.header("content-type"),
        Some("text/csv; charset=utf-8")
    );
    assert_eq!(
        download.text(),
        format!(
            "sku,name,stock\n{},{},3\nAUD-1003,Studio Monitor Headphones,8\n",
            low.sku, low.name
        )
    );
    Ok(())
}

/// The seed's studio headphones are the one product that runs low.
#[laravel::test]
async fn the_notice_counts_the_products_that_run_low(
    app: Application,
) -> laravel::Result<()> {
    let admin = User::factory().create().await?;

    let props = app
        .get("/admin")
        .acting_as(&admin)
        .await
        .assert_halogen()
        .assert_render_hook_props(
            "StockAlertsNotice",
            include_str!("../../resources/js/halogen/stock-alerts-notice.schema.json"),
        )
        .await;
    assert_eq!(props["count"], 1);
    assert_eq!(props["threshold"], 10);
    assert_eq!(
        props["url"],
        "http://localhost/admin/stock-alerts/low-stock"
    );
    Ok(())
}
```

A component without a schema file isn't compared.

The test creates a panel for the plugin, with the renderer that you name. If the plugin has modules for more than one renderer, run the test once for each. If yours needs tenants, resources or another ID, build the panel yourself and pass it to `assert_plugin_conforms_in::<StockAlerts, React, _, _>`.

A plugin in a crate of its own also sets `VERSION` and `MANIFEST_DIR`. The first tells `halogen:doctor` which release is installed, and the second tells the test where the JSON Schemas are. Both are `None` by default, which is right for a plugin inside your application.

[Testing Plugins & APIs](../testing/plugins-and-apis.md) shows how to test a plugin on a panel of its own.

## Available methods

These belong to the plugin:

| Option | Method | Does |
|---|---|---|
| Name | `ID` | Name the plugin. |
| Format | `SCHEMA` | Say which version of Halogen's data format it was built for. |
| Content | `register` | Add the content to the panel. |
| Settings | `Config` | Read settings of the application. |
| Services | `providers` | Register migrations, listeners and commands. |
| Startup | `boot` | Stop the application if something is wrong. |
| Own settings | `boot` | Check the values that the panel set. |
| Old rows | `Panel::on_prune` | Delete them when the panel cleans up. |
| Release | `VERSION` | Tell `halogen:doctor` the version. |
| Schemas | `MANIFEST_DIR` | Say where the JSON Schemas are, for the test. |

These help you write one:

| Option | Method | Does |
|---|---|---|
| Place | `Placement`, with `cluster` and `navigation_group` | Let the panel place your pages. |
| Group | `Placement::sidebar_group` | Put other links in the same group. |
| Other plugins | `AnyPanel::has_plugin`, in `boot` | Check for a plugin that yours builds on. |
| Lists | `resources_with` | Add columns, filters and actions to other resources. |
| Configured resource | `configured_resource`, `with_configuration` | Add a resource with a setting. |
| Panel | `AnyPanel` | Read what the panel has. |
| Records | `AnyPanel::records` | Read and change records as the user, with the resource's policy. |
| Typed address | `public_network` | Call an address that a user typed, on the public internet alone. |
| Current plugin | `halogen::plugin`, `halogen::plugin_now` | Read the settings of the open panel. |
| Current panel | `halogen::panel` | Know which panel is open. |
| Files | `AssetModule::embedded` | Load JavaScript from the plugin. |
| Styles | `stylesheets` | Load CSS with the JavaScript. |
| File format | `schema` | Say which version the JavaScript was built for. |
| Renderer | `RendererId` | Load a file only in the panels of one renderer. |
| Test | `assert_plugin_conforms`, `assert_plugin_conforms_in` | Check the plugin. |
