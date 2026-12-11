---
title: "Integrate a custom page"
description: Return typed props and authorized handlers for a custom component inside the panel shell.
type: how-to
related:
  - pages/schema-pages
  - extending/asset-modules
  - extending/custom-elements
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - concepts/schema-and-renderers
filament: Custom pages
---

Build a packing station with your own component while keeping its page, props and request handlers typed on the server. Set up an [asset module](../extending/asset-modules.md) and read [schema and renderer boundaries](../concepts/schema-and-renderers.md) first.

## Declare the page and handlers

Implement `CustomPage` with serializable props and register typed handlers:

```rust,standalone_crate {title="src/admin/pages/scan_to_ship.rs"}
# use app::*;
use std::future::Future;

use halogen::custom::{BoxFuture, CustomPage, PageHandler, PageHandlers};
use halogen::i18n::Label;
use halogen::{HasLabel, Icon};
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

impl CustomPage for ScanToShipPage {
    type User = User;
    type Props = ScanToShipProps;
    type Query = ();

    const COMPONENT: &'static str = "ScanToShip";
    const SLUG: &'static str = "scan-to-ship";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ScanBarcode);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
        Some(&Department::Sales);

    fn title() -> Label {
        "Scan to ship".into()
    }

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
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

    fn transaction<'a, T: Send + 'a>(
        enabled: bool,
        write: BoxFuture<'a, T>,
    ) -> BoxFuture<'a, T> {
        match enabled {
            true => Box::pin(laravel::db::transaction(async move |_| write.await)),
            false => write,
        }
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
        let missing = || laravel::abort_with(404, format!("No order #{}.", input.number));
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
# fn main() {}
```

Register `.custom_page::<ScanToShipPage>()` on the panel. `COMPONENT` matches the frontend registry name, and `SLUG` is a kebab-case route segment. The panel checks duplicates, reserved paths and an empty title at boot.

`title` supplies the heading and the browser tab's title, and `navigation_label`, the sidebar item's text, defaults to it. Each returns a [`Label`](https://docs.rs/halogen/latest/halogen/i18n/struct.Label.html): words, as here, or a key of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), such as `ShopText::ScanToShip.into()`, which resolves in the request's locale on every visit.

The example loads shipped orders through `OrderResource::scoped_query`, then checks the shipping ability again for a scanned order. `Order::query()` alone wouldn't apply the resource's restrictions. Initial props are data sent to the browser, so omit values the user cannot read.

## Draw and register the component

[Draw a custom page](../../shared/custom-pages.md) covers the component, registry call and header controls. The server sends custom props under the page's `props` object alongside the shared panel props. Keep serialized field names camelCase.

The component's own source and build belong to your asset module. Register the page component under `ScanToShip`, matching `COMPONENT`, and load that module on every panel that registers this page.

## Validate query parameters

Use a query type when the page has filters:

```rust,standalone_crate {title="src/admin/pages/scan_to_ship.rs"}
# use app::*;
# use std::future::Future;
#
# use halogen::custom::CustomPage;
# use halogen::i18n::Label;
# use laravel::auth::{Ability, Access};
use laravel::http::Query;
use laravel::time::ToSpan;
# use serde::Serialize;
#
# use crate::admin::resources::OrderResource;
# use crate::models::{Order, OrderPolicy, OrderStatus, User};
#
# #[derive(Serialize)]
# pub struct ScanToShipProps {
#     pub shipped: Vec<String>,
# }

/// How far back the list of shipped orders goes, 12 hours unless the URL says.
#[laravel::query]
pub struct ScanQuery {
    pub hours: Option<i64>,
}
#
# pub struct ScanToShipPage;

impl CustomPage for ScanToShipPage {
#     type User = User;
#     type Props = ScanToShipProps;
    type Query = Query<ScanQuery>;
#
#     const COMPONENT: &'static str = "ScanToShip";
#     const SLUG: &'static str = "scan-to-ship";
#
#     fn title() -> Label {
#         "Scan to ship".into()
#     }
#
#     fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
#         Ability::check(OrderPolicy::view_any, Some(user), ())
#     }

    async fn props(
        user: &User,
        Query(query): Query<ScanQuery>,
    ) -> laravel::Result<ScanToShipProps> {
        let hours = query.hours.unwrap_or(12).clamp(1, 72);
        let orders = OrderResource::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Shipped))
            .filter(Order::shipped_at.ge(laravel::now() - hours.hours()))
            .get()
            .await?;
        // …
#         Ok(ScanToShipProps {
#             shipped: orders.into_iter().map(|order| order.number).collect(),
#         })
    }
}
# fn main() {}
```

`Query<T>` reads and validates its request before `props` runs. Use `()` when the page takes no query. Bound page sizes and date ranges so an authenticated visit cannot request an unbounded report.

## Authorize every write

`PageHandler<P>` declares a kebab-case `NAME`, validated input and serializable output. Add it through `PageHandlers::add::<H>()` and build its URL with `H::url()` or `url_in::<P>()`.

The panel checks page admission and the handler's `authorize`, then validates input before `handle`. Its default authorization allows users admitted to the page; record operations must still resolve records within scope and check the operation's policy. Validation returns `422`; denials return `403`.

When using panel transactions, implement the page's documented `transaction` wrapper as in the declaration. A custom handler returns its typed JSON result. Typed header actions instead return `ActionResult` and use the shared action workflow.

## Add header actions

`header_actions` accepts `PageActions<Self>`, including groups, confirmation modals and key bindings. Generate a page action with:

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

The page's layout draws registered header actions. A custom component that draws its own header uses the shared header integration rather than issuing unauthenticated action requests.

## Generate and register a page

```sh
laravel make:halogen-page ScanToShip --custom
```

The generator writes the server declaration with its `title`, the component and its registration, and a test. The navigation label is an optional function beside the title; the icon, group and sort are optional constants. `MAX_CONTENT_WIDTH` overrides the panel's width and `REQUIRES_TENANT_SUBSCRIPTION` the panel's subscription requirement.

`custom_page_with` shows the page differently in one panel: its `PageOptions` set the slug, the title, the navigation label, group and sort, and the badge there, so a page that two panels share carries each panel's words. [Multiple panels](../panels/multiple-panels.md) shows a page registered in two.

## See also

- Explanation: [Page kinds](index.md)
- How-to: [Build a schema page](schema-pages.md)
- How-to: [Translate the panel](../panels/languages.md)
- Reference: [Custom page wire props](../../shared/pages.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
