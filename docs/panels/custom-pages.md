---
title: Build a page with your own components
description: Draw a page of the panel with your own component, fed typed props from Rust, with typed handlers for the requests it sends.
type: how-to
related:
  - panels/schema-pages
  - extending/asset-modules
  - extending/custom-elements
  - actions/placing-actions
  - testing/pages-and-widgets
prerequisites:
  - core-concepts/frontend
filament: Custom pages
---

Build a scanning station or another task-specific screen with your own component inside the panel layout.

Before you start: set up an [asset module](../extending/asset-modules.md) and read [Renderers and the frontend](../core-concepts/frontend.md).

## Declare the page and its props

Implement `CustomPage` to declare its component, URL, access and typed props. The example lists recently shipped orders and handles packing-slip scans:

```rust,standalone_crate {title="src/admin/pages/scan_to_ship.rs"}
# use app::*;
use std::future::Future;

use halogen::custom::{BoxFuture, CustomPage, PageHandler, PageHandlers};
use halogen::{HasLabel, Icon};
use laravel::auth::{Ability, Access};
use laravel::time::ToSpan;
use serde::Serialize;

use crate::admin::Department;
use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

/// What the `ScanToShip` component receives as `props`.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/scan-to-ship.gen.ts"
)]
#[serde(rename_all = "camelCase")]
pub struct ScanToShipProps {
    /// The orders shipped in the last 12 hours, the latest first.
    pub shipped: Vec<ShippedOrder>,
    /// Where the component posts each number that the scanner reads.
    pub ship_url: String,
}

#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/scan-to-ship.gen.ts"
)]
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
    const TITLE: &'static str = "Scan to ship";
    const NAVIGATION_ICON: Option<Icon> = Some(Icon::ScanBarcode);
    const NAVIGATION_GROUP: Option<&'static (dyn HasLabel + Sync)> =
        Some(&Department::Sales);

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
#[derive(halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/scan-to-ship.gen.ts"
)]
pub struct ScanInput {
    #[validate(required)]
    pub number: String,
}

/// What the station tells the packer once the order shipped.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/scan-to-ship.gen.ts"
)]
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

Register it with `.custom_page::<ScanToShipPage>()`. The page appears under Sales at `/admin/scan-to-ship`. Each visit computes `props` for the user. Reading through `OrderResource::scoped_query(user)` applies the orders list's scope to the shipment list.

`ScanToShipPage::url()` builds the page's URL. The `halogen::TS` derives export component types during `cargo test`, so changes to Rust fields reach TypeScript checking.

| Item | Purpose | Default |
|---|---|---|
| `User`, `Props`, `Query` | User, serialized props and query parameter types | Required; use `Query = ()` for no parameters |
| `COMPONENT` | Registered component name | Required |
| `SLUG`, `TITLE` | Path segment and heading | Required |
| `NAVIGATION_LABEL` | Item label | Title |
| `NAVIGATION_ICON`, `NAVIGATION_GROUP`, `NAVIGATION_SORT` | Navigation placement | No icon or group; unsorted |
| `SHOULD_REGISTER_NAVIGATION` | Whether to show an item | `true` |
| `MAX_CONTENT_WIDTH` | Override [content width](layout.md#give-one-page-its-own-width) | Panel width |
| `REQUIRES_TENANT_SUBSCRIPTION` | Override the [subscription requirement](tenant-billing.md) | Panel requirement |
| `authorize(user)` | Page access | Required |
| `props(user, query)` | Load component props | Required |
| `navigation_badge(user)` | Deferred badge future | None |
| `handlers(handlers)` | Register component requests | None |
| `header_actions(actions)` | Register header actions | None |
| `transaction(enabled, write)` | Wrap handlers and actions | Run the write directly |

Denied users see no navigation item; a direct visit returns `403` with the denial message. Custom pages don't join [clusters](clusters.md).

## Draw the page in a component

The renderer supplies `CustomPageProps<ScanToShipProps>` from `@halogenhq/core`. Your data lives in `props`; the surrounding fields describe the title, content width and header actions. The panel draws the header and navigation; your component draws the content:

```tsx {title="resources/js/halogen/pages/scan-to-ship.tsx"}
import type { CustomPageProps } from '@halogenhq/core';
import { EmptyState, Input, Label, Section, toast } from '@halogenhq/react';
import { HttpResponseError } from '@inertiajs/core';
import { router, useHttp } from '@inertiajs/react';
import type { FormEvent } from 'react';
import type { ScanInput, ScanToShipProps, Shipped } from '../scan-to-ship.gen';

/** A field that a barcode scanner types each order number into, and what shipped. */
export default function ScanToShip({ props }: CustomPageProps<ScanToShipProps>) {
    const http = useHttp<ScanInput, Shipped>({ number: '' });

    const ship = (event: FormEvent) => {
        event.preventDefault();
        http.post(props.shipUrl).then(
            ({ message }) => {
                void toast({ status: 'success', title: message });
                http.reset('number');
                router.reload({ only: ['props'] });
            },
            (error: unknown) => void toast({ status: 'danger', title: reason(error) }),
        );
    };

    return (
        <Section title="Scan a packing slip">
            <form onSubmit={ship} className="flex flex-col gap-2">
                <Label htmlFor="order-number">Order number</Label>
                <Input
                    id="order-number"
                    autoFocus
                    autoComplete="off"
                    value={http.data.number}
                    onChange={(event) => http.setData('number', event.target.value)}
                />
            </form>
            {props.shipped.length > 0 ? (
                <ul aria-label="Shipped in the last 12 hours" className="divide-y">
                    {props.shipped.map((order) => (
                        <li key={order.number} className="flex justify-between py-2">
                            <span>#{order.number}</span>
                            <span className="text-muted-foreground">
                                {order.shippingCountry}
                            </span>
                        </li>
                    ))}
                </ul>
            ) : (
                <EmptyState
                    title="Nothing shipped yet"
                    description="Orders you scan show here."
                />
            )}
        </Section>
    );
}

/** The server's message, such as the policy's denial, or a fallback. */
function reason(error: unknown): string {
    if (error instanceof HttpResponseError) {
        try {
            const { message } = JSON.parse(error.response.data) as { message?: string };
            if (message) return message;
        } catch {
            // Not JSON, such as a proxy's error page.
        }
    }
    return "The order didn't ship.";
}
```

Register its loader under the Rust `COMPONENT` name:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship'));
```

Load the asset module with `.asset_module(AssetModule::new::<React>("/build/halogen-extensions.js"))`. The page component downloads when first needed. The renderer's `Section`, `Input`, `EmptyState` and `toast` use the panel's theme and density.

[Write a component for every renderer](../extending/custom-elements.md) explains the custom-element alternative. Both approaches keep the layout mounted between visits. A module load failure displays an error within that layout. Component names in Halogen's `Halogen/` namespace fail boot.

## Handle the requests the component sends

Add `PageHandler` types through `handlers`. Each defines a validated input, JSON output and `NAME`, producing `POST {panel}/{slug}/{name}`. `PageHandlers::add` panics on duplicate names, names outside one kebab-case segment, and the reserved name `actions`.

The page's authorization runs before the handler's `authorize`. Without a handler override, every user admitted to the page may call it. Invalid input returns `422`; authorization denial returns `403`.

Pass `ShipScanned::url()` in props rather than constructing its path in TypeScript. Inertia's `useHttp` supplies the session's XSRF token and coordinates the request with other panel requests. The example returns `404` for a missing order and checks `OrderPolicy::ship` before changing a matching order. A shipped order is refused with "Only a pending or processing order ships.".

Handlers and header actions run through `transaction`, with `enabled` set by `Panel::database_transactions()`. Implement the wrapper with `laravel::db::transaction`, as the example does, to make that option effective for the page's writes. The default wrapper opens no transaction.

## Read parameters from the URL

Set `Query` to `laravel::http::Query<T>` for a `#[laravel::query]` struct. Fields with fallbacks use them when parameters are absent or unreadable:

```rust,standalone_crate {title="src/admin/pages/scan_to_ship.rs"}
# use app::*;
# use std::future::Future;
#
# use halogen::custom::CustomPage;
# use laravel::auth::{Ability, Access};
use laravel::http::Query;
use laravel::time::ToSpan;
# use serde::Serialize;
#
# use crate::admin::resources::OrderResource;
# use crate::models::{Order, OrderPolicy, OrderStatus, User};
#
# #[derive(Serialize, halogen::TS)]
# #[ts(crate = "halogen::ts_rs")]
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
#     const TITLE: &'static str = "Scan to ship";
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

Here `?hours=24` widens the shipment list, bounded between one and 72 hours. The `props` value is a separate Inertia prop. `<Link href="?hours=24" only={['props']}>` and `router.reload({ only: ['props'] })` recompute it without rebuilding the header or layout.

## Add actions to the header

Implement `PageAction<ScanToShipPage>` and add it through `header_actions`, as on a [schema page](schema-pages.md#add-actions-and-widgets-to-the-header). The renderer draws these actions beside the heading and posts them to `{panel}/{slug}/actions/{action}`.

Both page and action authorization apply inside the page's transaction wrapper. Hidden, disabled or denied actions return `403`; unknown actions return `404`.

Generate an action and its test with:

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

The generated action starts with the page's authorization rule.

## Show the page in several panels

Register the same type in each panel. `custom_page_with::<ScanToShipPage>(|page| page.navigation_label("Ship"))` supplies per-panel `PageOptions`: slug, navigation label, group, sort and badge. `without_navigation_group()` clears the declared group.

Each panel routes its own page, handlers and actions. Use `ScanToShipPage::url_in::<Warehouse>()` and a handler's `url_in::<Warehouse>()` for typed links. `halogen::is_panel::<Warehouse>()` identifies the serving panel in shared code. [Run several panels](multiple-panels.md) covers panel identities.

## Generate a page

```sh
laravel make:halogen-page ScanToShip --custom
```

The generator writes and registers the Rust page and its TSX component. If needed, it creates the asset module, `vite.halogen.config.ts`, build and watch scripts, and the panel's module registration.

`--element` writes a custom element in `public/halogen/pages/scan-to-ship.js` without a build step. `--panel Warehouse` selects another panel.

## Troubleshooting

### The page shows an error that its component can't show

Check that the asset build produced the registered module URL and that `registerHalogenPage` matches `COMPONENT` exactly. A missing file or registration prevents the renderer from loading the content.

### A handler answers 404

Add it to the page's `handlers`, register that page in the target panel and post to its typed URL. Only registered handlers receive routes.

## See also

- How-to: [Build a page from fields, tables and widgets](schema-pages.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
- Reference: [`CustomPage` on docs.rs](https://docs.rs/halogen/latest/halogen/custom/trait.CustomPage.html)
