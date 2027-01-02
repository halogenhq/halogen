# Custom Pages

Build a settings page from fields, tables and widgets, or draw a page of your own.

## Introduction

Not every page is a list of records. A page may hold a form, a table or a report, such as the settings of a store. You build it from the same fields, tables and widgets as a resource, so you don't write any frontend code.

This command creates a page with a form:

```bash
laravel make:halogen-page Settings --form
```

If the page only shows values, use `--read-only` instead of `--form`. To create it in another panel, add `--panel Warehouse`.

In our store, everyone on the team may read the settings, and admins may change them:

```rs title="src/admin/pages/settings.rs" preview="A settings form with a Store section holding a store name and a support email, and a Shipping section holding a dollar amount."
use halogen::form::{Form, Section, TextInput};
use halogen::{ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::{Setting, User};
use crate::policies::AdminPolicy;

/// What the Settings page edits of the store's settings.
#[derive(Input, Serialize, Deserialize)]
pub struct StoreSettings {
    pub store_name: String,
    pub support_email: String,
    pub free_shipping_threshold: Option<Decimal>,
}

#[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
        form.components((
            Section::new("Store").aside().schema((
                TextInput::new(StoreSettings::store_name)
                    .required()
                    .max_length(100),
                TextInput::new(StoreSettings::support_email)
                    .email()
                    .required(),
            )),
            Section::new("Shipping").aside().schema([TextInput::new(
                StoreSettings::free_shipping_threshold,
            )
            .label("Free shipping from")
            .prefix("$")
            .min_value(0.0)
            .helper_text("Leave it empty when shipping is never free.")]),
        ))
    }

    async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
        let setting = Setting::current().await?;
        Ok(Some(StoreSettings {
            store_name: setting.store_name,
            support_email: setting.support_email,
            free_shipping_threshold: setting.free_shipping_threshold,
        }))
    }

    /// The whole team reads the settings, and an admin changes them.
    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the store's settings.")
        })
    }

    async fn submit(
        _user: &User,
        settings: StoreSettings,
    ) -> laravel::Result<ActionResult> {
        Setting::current()
            .await?
            .update()
            .store_name(settings.store_name)
            .support_email(settings.support_email)
            .free_shipping_threshold(settings.free_shipping_threshold)
            .await?;
        Ok(ActionResult::none())
    }
}
```

Register the page on the panel with `page`. It gets an address and an item in the sidebar, both named after the page.

For settings that your code reads in one call, use the [Settings plugin](https://halogenhq.dev/plugins/settings). It saves them in one table, and your team edits each group on a page.

To scan a barcode into a field, or to open a record by its code, use the [Barcodes plugin](https://halogenhq.dev/plugins/barcodes). It also prints labels.

If you need something that fields can't do, such as shipping an order with one scan, you may [draw the page yourself](#custom-pages).

## Building the form

The form belongs to a struct of your own, with one member for each field. The page works in three steps:

1. `components` lists the fields. You may use every [field and layout](../forms/index.md) that a resource has.
2. `mount` returns the values that the form starts with. Without it, the fields start with their defaults.
3. `submit` receives the values once they are valid, and saves them.

Without `submit`, the form is read-only and has no button.

After a save, the user sees "Saved" and stays on the page. You may show another message by returning an [action result](../actions/results-and-undo.md). If you return an error that is meant for the user, such as a `409` with a message, they see that message and keep what they typed.

### Leading to another page after a save

You may send the user to another page once they have saved. Add `redirect` to the result that `submit` returns. In this example, they go to the list of products:

```rs title="src/admin/pages/receive_stock.rs"
async fn submit(
    _user: &User,
    _arrival: Arrival,
) -> laravel::Result<ActionResult> {
    // …
    Ok(ActionResult::success("Product received.")
        .redirect(ProductResource::url(ResourcePage::Index)?))
}
```

### Choosing related records and checking unique values

A page isn't tied to a model, so Halogen can't tell which table a field belongs to. For a value that must be unique, name the column using `unique_in`. For a [relationship select](../forms/relationship-select.md), name the relationship and the column to show:

```rs title="src/admin/pages/receive_stock.rs"
use halogen::form::{Form, Select, TextInput};
use halogen::{ActionResult, Icon, Input};
use laravel::model::create;
use laravel::numeric::Decimal;
use laravel::str::Str;
use serde::{Deserialize, Serialize};

use crate::models::{Category, Product, ProductPolicy, User};

/// A product that arrives at the warehouse.
#[derive(Input, Serialize, Deserialize)]
pub struct Arrival {
    pub name: String,
    pub sku: String,
    pub category_id: i64,
    pub price: Decimal,
}

#[halogen::page(policy = ProductPolicy::create, navigation_icon = Icon::PackagePlus)]
impl halogen::Page for ReceiveStockPage {
    fn components(form: Form<Arrival>) -> Form<Arrival> {
        form.components((
            TextInput::new(Arrival::name).required().max_length(255),
            TextInput::new(Arrival::sku)
                .label("SKU")
                .required()
                .max_length(32)
                .unique_in(Product::sku),
            Select::relationship(Arrival::category_id, Category::name).required(),
            TextInput::new(Arrival::price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    }

    async fn submit(_user: &User, arrival: Arrival) -> laravel::Result<ActionResult> {
        create!(Product {
            category_id: arrival.category_id,
            slug: arrival.name.slug(),
            name: arrival.name,
            sku: arrival.sku,
            price: arrival.price,
        })
        .await?;
        Ok(ActionResult::success("Product received."))
    }
}
```

The panel must have a resource for the related records, categories in this case. If only some rows count for the unique check, use `unique_in_where`.

You may search in such a select. You can't create or edit an option from it, or choose from a table, because `create_option_form`, `edit_option_form` and `table_select` don't work on a page.

## Choosing who may open and save

The access rule in `policy` decides who may open the page. Users it refuses don't see the item in the sidebar, and get a `403` response if they open the address.

By default, everyone who may open the page may also save it. To limit that, use `authorize_submit`, as the settings page above does. Other users then see the values without being able to change them, with your message above the form. Halogen checks the rule again when the form is sent.

## Saving safely

### Noticing changes by someone else

Two admins may have the settings open at the same time. By default, the last one to save wins. To avoid that, return a value that changes with every save from `version`, such as the time of the last update:

```rs title="src/admin/pages/settings.rs"
async fn version(_user: &User) -> laravel::Result<Option<String>> {
    let setting = Setting::query().lock_for_update().first().await?;
    Ok(setting.map(|setting| setting.updated_at.to_string()))
}
```

If someone else saved in the meantime, Halogen writes nothing. The form takes over the other person's changes and asks the user to choose where both changed the same field.

Halogen reads the version again inside a database transaction. Lock the row there, as this example does, so that a second save waits for the first.

If you want every save on the panel to run in a transaction, turn on [database transactions](../reference/panel-methods.md).

### Keeping loading and saving together

If a page has a lot of code for loading and saving, you may move that code into a store. The page then only says what users see.

Our store takes payments with a secret key, so the database keeps it encrypted:

```rs title="src/models/setting.rs"
use laravel::crypt::Encrypted;
use laravel::model::model;
use laravel::numeric::Decimal;
use laravel::time::Timestamp;

/// The store's settings: the one row that the Settings page edits.
#[model]
pub struct Setting {
    pub id: i64,
    pub store_name: String,
    pub support_email: String,
    pub free_shipping_threshold: Option<Decimal>,
    /// The key that the store takes payments with, which the database stores encrypted.
    #[serde(skip)]
    pub payment_gateway_key: Option<Encrypted<String>>,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

A store is a `PageStore` with three methods:

- `mount` returns the values that the form starts with, or `None` for the defaults.
- `version` returns a value that changes with every save. Leave it out if the last save may win.
- `save` receives the valid values and writes them.

The page uses the store with `store`:

```rs title="src/admin/pages/settings.rs"
use halogen::form::{Form, Secret, TextInput};
use halogen::{Icon, Input, PageStore};
use laravel::auth::Access;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

/// What the Settings page edits of the store's settings.
#[derive(Input, Serialize, Deserialize)]
pub struct StoreSettings {
    pub store_name: String,
    pub support_email: String,
    pub payment_gateway_key: Option<Secret>,
}

/// Where the Settings page reads the store's settings and saves them.
pub struct SettingsStore;

impl PageStore<User> for SettingsStore {
    type Data = StoreSettings;

    async fn mount(_user: &User) -> laravel::Result<Option<StoreSettings>> {
        let setting = Setting::current().await?;
        Ok(Some(StoreSettings {
            store_name: setting.store_name,
            support_email: setting.support_email,
            payment_gateway_key: setting
                .payment_gateway_key
                .map(|key| Secret::new(key.into_inner())),
        }))
    }

    async fn version(_user: &User) -> laravel::Result<Option<String>> {
        let setting = Setting::query().lock_for_update().first().await?;
        Ok(setting.map(|setting| setting.updated_at.to_string()))
    }

    async fn save(_user: &User, settings: StoreSettings) -> laravel::Result<()> {
        Setting::current()
            .await?
            .update()
            .store_name(settings.store_name)
            .support_email(settings.support_email)
            .payment_gateway_key(
                settings
                    .payment_gateway_key
                    .map(|key| key.expose().to_owned()),
            )
            .await?;
        Ok(())
    }
}

#[halogen::page(
    policy = AdminPolicy::view_panel,
    store = SettingsStore,
    navigation_icon = Icon::Settings
)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
        form.components((
            TextInput::new(StoreSettings::store_name)
                .required()
                .max_length(100),
            TextInput::new(StoreSettings::support_email)
                .email()
                .required(),
            TextInput::new(StoreSettings::payment_gateway_key)
                .label("Payment gateway key")
                .helper_text("Leave it blank to keep the current key."),
        ))
    }

    /// The whole team reads the settings, and an admin changes them.
    async fn authorize_submit(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin changes the store's settings.")
        })
    }
}
```

A `Secret` is never sent to the browser. The field is empty when the form opens, and leaving it empty keeps the current key. Call `expose` only where you write the value.

A page with a store can't have its own `mount`, `version` or `submit`.

## Adding a table

A page may show a list below its form. In this example, the page has no form at all, and lists the products that are running out:

```rs title="src/admin/pages/low_stock.rs"
use halogen::form::Form;
use halogen::table::SortDirection;
use halogen::widgets::TableWidget;
use halogen::{Icon, PageTable};

use crate::admin::Department;
use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductPolicy, User};

#[halogen::page(
    policy = ProductPolicy::view_any,
    navigation_icon = Icon::PackageMinus,
    navigation_group = Department::Catalog
)]
impl halogen::Page for LowStockPage {
    fn components(form: Form<()>) -> Form<()> {
        form
    }

    fn table() -> Option<PageTable<User>> {
        Some(PageTable::resource(
            TableWidget::<ProductResource>::new()
                .columns((Product::name, Product::sku, Product::stock))
                .scope(|query| query.filter(Product::stock.lt(10)))
                .default_sort(Product::stock, SortDirection::Asc),
        ))
    }
}
```

The page uses the table of the product resource. You may choose the `columns`, narrow the records with `scope` and set a `default_sort`. The rows have no actions unless you turn them on with `record_actions`. Users who may not list products don't see it.

If your rows come from another service, pass a [custom data source](../tables/custom-data.md) to `PageTable::source`.

## Adding widgets

You may show [widgets](../widgets/index.md) above and below the content using `header_widgets` and `footer_widgets`:

```rs title="src/admin/pages/settings.rs"
fn header_widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add::<ShopOverview>()
}

fn footer_widgets(widgets: Widgets<User>) -> Widgets<User> {
    widgets.add::<OrdersByStatus>()
}
```

## Adding buttons to the header

You may put [actions](../actions/index.md) beside the title using `header_actions`. An action has its own access rule. Here, only admins may clear the cache, and they confirm it first:

```rs title="src/admin/pages/settings.rs"
use halogen::action::{PageAction, PageActions};
use halogen::form::{Form, Section, TextInput};
use halogen::{Action, ActionDefinition, ActionResult, Icon, Input};
use laravel::auth::Access;
use laravel::cache;
use laravel::numeric::Decimal;
use serde::{Deserialize, Serialize};

use crate::models::User;
use crate::policies::AdminPolicy;

#[derive(Input, Serialize, Deserialize)]
pub struct StoreSettings {
    pub store_name: String,
    pub support_email: String,
    pub free_shipping_threshold: Option<Decimal>,
}

#[halogen::page(policy = AdminPolicy::view_panel, navigation_icon = Icon::Settings)]
impl halogen::Page for SettingsPage {
    fn components(form: Form<StoreSettings>) -> Form<StoreSettings> {
        form.components([Section::new("Store")
            .schema([TextInput::new(StoreSettings::store_name).required()])])
    }

    fn header_actions(actions: PageActions<Self>) -> PageActions<Self> {
        actions.add::<ClearCache>()
    }
}

/// Clears every value in the store's cache, so that the next requests read afresh.
#[derive(Action)]
pub struct ClearCache;

impl PageAction<SettingsPage> for ClearCache {
    type Input = ();

    fn definition(definition: ActionDefinition<(), ()>) -> ActionDefinition<(), ()> {
        definition
            .label("Clear the cache")
            .icon(Icon::RefreshCw)
            .requires_confirmation()
    }

    async fn authorize(user: &User) -> laravel::Result<Access> {
        Ok(if user.is_admin() {
            Access::allow()
        } else {
            Access::deny("Only an admin clears the cache.")
        })
    }

    async fn handle(_user: &User, _input: ()) -> laravel::Result<ActionResult> {
        cache::flush().await?;
        Ok(ActionResult::success("The cache was cleared."))
    }
}
```

## Changing the texts

Three texts of the page may depend on the user and on the loaded values:

- `heading` replaces the title at the top of the page, which is otherwise the page's title.
- `subheading` adds a line below it.
- `submit_label` changes the button, which otherwise says "Save changes".

In this example, the title has the name of the store, and staff see whom to ask:

```rs title="src/admin/pages/settings.rs"
fn heading(_user: &User, settings: Option<&StoreSettings>) -> String {
    match settings {
        Some(settings) => format!("{} settings", settings.store_name),
        None => "Settings".to_owned(),
    }
}

fn subheading(user: &User, _settings: Option<&StoreSettings>) -> Option<String> {
    (!user.is_admin()).then(|| "Ask an admin to change these.".to_owned())
}

fn submit_label(
    _user: &User,
    _settings: Option<&StoreSettings>,
) -> Option<String> {
    Some("Save the settings".to_owned())
}
```

## Changing the address, item and width

You may set the address of the page, how its sidebar item looks and how wide it is:

```rs title="src/admin/pages/settings.rs"
#[halogen::page(
    policy = AdminPolicy::view_panel,
    slug = "store",
    title = "Store settings",
    max_content_width = Width::ThreeExtraLarge,
    navigation_label = "Store",
    navigation_icon = Icon::Store,
    navigation_group = Department::Catalog,
    navigation_sort = 9,
    without_activity_log
)]
```

These options work as they do for a resource. The [navigation page](navigation.md) explains groups, [clusters](navigation.md#clusters), counts and hiding an item. The [appearance page](appearance.md#layout) explains widths.

A count on the item comes from `navigation_badge`. A page may also have a `navigation_parent_item` and a `navigation_active_icon`. If the options differ between panels, set them [when you register the page](index.md#sharing-a-page-between-panels).

If your panel keeps an [activity log](../resources/activity-log.md), it records each save that changes a field. To leave the page out, use `without_activity_log`.

If your panel is for paying tenants, you may keep the page for those with a [subscription](../users/tenant-domains-and-billing.md). Use `requires_tenant_subscription`. Set it to `false` to open a page to everyone in a panel that requires one.

Your team may also [discuss a page](collaboration.md#discussions).

## Drawing the page yourself

If fields aren't enough, you may write the page as a component of your own, in the framework of [your panel's renderer](../getting-started/installation.md#choosing-a-renderer). The server still decides who may open it and what data it receives. This command creates both parts:

```bash
laravel make:halogen-page ScanToShip --custom
```

With `--element`, you get a [custom element](../customization/custom-elements.md) instead of a component for the panel's renderer.

In this example, a packer scans a parcel and the page ships the order:

```rs title="src/admin/pages/scan_to_ship.rs"
use std::future::Future;

use halogen::custom::{CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Label;
use halogen::{Icon, PanelPage};
use laravel::auth::{Ability, Access};
use laravel::time::ToSpan;
use serde::Serialize;

use crate::admin::Department;
use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// What the `ScanToShip` component receives as `props`.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ScanToShipProps {
    /// The orders shipped in the last 12 hours, the latest first.
    pub shipped: Vec<ShippedOrder>,
    /// Where the component posts each number that the scanner reads.
    pub ship_url: String,
}

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct ShippedOrder {
    pub number: String,
    pub shipping_country: String,
}

pub struct ScanToShipPage;

impl PanelPage for ScanToShipPage {
    type User = User;
    const SLUG: &'static str = "scan-to-ship";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ScanBarcode);

    fn title() -> Label {
        "Scan to ship".into()
    }

    fn navigation_group() -> Option<Label> {
        Some(Department::Sales.into())
    }
}

impl CustomPage for ScanToShipPage {
    type Props = ScanToShipProps;
    type Query = ();

    const COMPONENT: &'static str = "ScanToShip";

    fn authorize(
        user: &User,
    ) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(OrderPolicy::view_any, Some(user), ())
    }

    async fn props(user: &User, _query: ()) -> laravel::Result<ScanToShipProps> {
        let orders = OrderResource::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Shipped))
            .filter(Order::shipped_at.ge(laravel::now() - 12.hours()))
            .order_by(Order::shipped_at.desc())
            .get()
            .await?;
        Ok(ScanToShipProps {
            shipped: orders
                .into_iter()
                .map(|order| ShippedOrder {
                    number: order.number,
                    shipping_country: order.shipping_country,
                })
                .collect(),
            ship_url: ShipScanned::url()?,
        })
    }

    fn handlers(handlers: PageHandlers<Self>) -> PageHandlers<Self> {
        handlers.add::<ShipScanned>()
    }
}

/// The order number that the scanner reads off a packing slip.
#[laravel::input]
#[validate(authenticated)]
pub struct ScanInput {
    #[validate(required)]
    pub number: String,
}

/// What the station tells the packer once the order shipped.
#[derive(Serialize)]
pub struct Shipped {
    pub message: String,
}

/// Ships the order whose number the scanner read.
pub struct ShipScanned;

impl PageHandler<ScanToShipPage> for ShipScanned {
    const NAME: &'static str = "ship";
    type Input = ScanInput;
    type Output = Shipped;

    async fn handle(user: &User, input: ScanInput) -> laravel::Result<Shipped> {
        let missing =
            || laravel::abort_with(404, format!("No order #{}.", input.number));
        let mut order = OrderResource::scoped_query(user)?
            .filter(Order::number.eq(input.number.as_str()))
            .first()
            .await?
            .ok_or_else(missing)?;
        OrderPolicy::ship(user, &order).authorize()?;
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(Shipped {
            message: format!("Order #{} shipped.", order.number),
        })
    }
}
```

The page has an address and a title, which come from `PanelPage`. `CustomPage` adds the name of the component, the access rule and `props`, the data that the component receives. Register it with `custom_page`.

The sidebar options are the ones above.

You set them as constants and methods of `PanelPage`. `CustomPage` has the width in `MAX_CONTENT_WIDTH`, and also a `navigation_badge` and `header_actions`. For a page that needs a paying tenant, set `REQUIRES_TENANT_SUBSCRIPTION`.

### Answering the component

A handler answers what the component sends. In the example above, `ShipScanned` is one.

Its `handle` method receives the user and the input, and what it returns goes back to the component as JSON. You add it to the page with `handlers.add` inside the page's `handlers`.

The handler's name is part of its address, so this one is at `/admin/scan-to-ship/ship`. Write the name in lowercase, with hyphens between words, and use it once on the page. You can't use `actions`, because the header actions have that address.

Halogen checks that the user may open the page before the handler runs. If the input isn't valid, it answers with a `422`. A handler may also have an `authorize` method, for users who may open the page but not run this handler.

:::warning
Halogen doesn't know which record your handler changes. Find the record within the user's scope and check the policy before you write, as this example does.
:::

Send the handler's address to the component as part of its data. You get it from the handler's `url`.

### Reading the address

You may read values from the query string, such as a period to report on. Declare them as a type:

```rs title="src/admin/pages/scan_to_ship.rs"
use laravel::http::Query;

/// How far back the list of shipped orders goes, 12 hours unless the address says.
#[laravel::query]
pub struct ScanQuery {
    pub hours: Option<i64>,
}
```

Then receive it in `props`. Keep the values within limits, since anyone can edit an address:

```rs title="src/admin/pages/scan_to_ship.rs"
type Query = Query<ScanQuery>;

async fn props(
    user: &User,
    Query(query): Query<ScanQuery>,
) -> laravel::Result<ScanToShipProps> {
    let hours = query.hours.unwrap_or(12).clamp(1, 72);
    let orders = OrderResource::scoped_query(user)?
        .filter(Order::status.eq(OrderStatus::Shipped))
        .filter(Order::shipped_at.ge(laravel::now() - hours.hours()))
        .order_by(Order::shipped_at.desc())
        .get()
        .await?;
    Ok(ScanToShipProps {
        shipped: orders
            .into_iter()
            .map(|order| ShippedOrder {
                number: order.number,
                shipping_country: order.shipping_country,
            })
            .collect(),
        ship_url: ShipScanned::url()?,
    })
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

```rs title="src/admin/mod.rs"
.custom_page::<ScanToShipPage>()
.asset_module(
    AssetModule::new(React, "/build/halogen-extensions/extensions.js")
        .pages(["ScanToShip"]),
)
```

If no asset module names the component, the application doesn't start.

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

```rs title="src/packing_board.rs"
use laravel::auth::{Authenticate, Authenticated};
use laravel::prelude::*;
use laravel::view::Html;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn routes(route: &mut Router) {
    route.middleware(Authenticate).group(|route| {
        route.get("/packing-board", packing_board);
    });
}

/// Shows the board to everyone who may open the panel.
async fn packing_board(
    Authenticated(user): Authenticated<User>,
) -> laravel::Result<Html> {
    user.authorize(AdminPolicy::view_panel, ()).await?;
    Ok(Html::raw(include_str!("../resources/packing-board.html")))
}
```

Your panel shares its users and sessions with your application, so someone who logged in to the panel opens this page without another login. The route asks for a login and then for the rule that opens the panel.

Keep the address outside the panel's path, as in `/packing-board` and not `/admin/packing-board`. Unless a link opens in a new tab, the panel opens an address below its path as one of its own pages. Then [add a link](navigation.md#adding-your-own-links) to the sidebar.

Add the routes to the web routes of your application. A guest goes to your application's login page. If only the panel has one, they get a `401` response.

:::warning
This page has neither the panel's sidebar nor its [content security policy](../production/security.md#csp). A [second factor](../users/multi-factor-authentication.md) that the panel requires, a [verified email address](../users/registration.md#email-verification) and the [limit on idle users](../users/login.md#idle-timeout) don't protect it either.
:::

If the page needs them, add its route to [the panel's own routes](index.md#adding-your-own-routes) instead. Then its address is below the panel's path, so open its link with `open_url_in_new_tab`. The panel's policy applies to this page too, so an inline script or a `<style>` element needs [the nonce](../production/security.md#adding-a-script-or-style-of-your-own).

A page of your own may also send its content bit by bit, for a long report for example. Laravel calls this a [streamed response](https://laravel.com/rust/docs/0.x/responses#streamed-responses).

## Available methods

These belong to a page made of fields, tables and widgets:

| Option | Method | Does |
|---|---|---|
| Page | `#[halogen::page]`, `policy` | Declare the page and who may open it. |
| Form | `components` | List the fields. |
| Loading | `mount` | Return the values to start with. |
| Saving | `submit`, `authorize_submit` | Save the values, and decide who may. |
| After a save | `redirect` | Lead to another page. |
| Conflicts | `version` | Notice a save by someone else. |
| Store | `store` | Load, check and save in one place. |
| Table | `table`, `PageTable::resource`, `PageTable::source` | Show rows below the form. |
| Widgets | `header_widgets`, `footer_widgets` | Show widgets around the content. |
| Actions | `header_actions` | Add buttons beside the title. |
| Texts | `heading`, `subheading`, `submit_label` | Change the title, the line below it and the button. |
| Address | `slug`, `title`, `cluster` | Set the path and the name. |
| Item | `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort`, `navigation_badge`, `navigation_parent_item`, `navigation_active_icon`, `navigation = false` | Arrange the [sidebar item](navigation.md). |
| Width | `max_content_width` | Limit the width of the content. |
| Activity log | `without_activity_log` | Leave the page out. |
| Subscription | `requires_tenant_subscription` | Require one, or make an exception. |
| Discussion | `discussions`, `moderate_discussion` | Let users [discuss the page](collaboration.md#discussions). |
| Links | `url`, `url_in` | Link to the page. |

These belong to a page you draw yourself:

| Option | Method | Does |
|---|---|---|
| Component | `COMPONENT` | Name the component to draw. |
| Access | `authorize` | Decide who may open the page. |
| Data | `props`, `Query` | Return the component's data. |
| Handlers | `handlers`, `add`, `handle` | Answer the component's requests. |
| Handler links | `url`, `url_in` | Return a handler's address. |
| Header and width | `header_actions`, `MAX_CONTENT_WIDTH` | Add buttons beside the title and limit the width. |
| Subscription | `REQUIRES_TENANT_SUBSCRIPTION` | Require one, or make an exception. |
| Asset module | `pages` | Name the components that a file holds. |
