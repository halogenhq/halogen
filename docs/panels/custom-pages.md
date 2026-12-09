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

Give the panel a page that fields and tables can't draw, such as a station where the staff scan packing slips to ship orders, with a component of your own inside the panel's layout.

Before you start: the component lives in an [asset module](../extending/asset-modules.md), so the panel needs one, and [Renderers and the frontend](../core-concepts/frontend.md) explains how a renderer hosts your code.

## Declare the page and its props

A custom page is a type that implements `CustomPage`. It names the component that draws it, its path and title, who may open it, and the props the component receives, a struct that ts-rs exports to TypeScript. Shop's packers ship an order by scanning the number on its packing slip:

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

`.custom_page::<ScanToShipPage>()` adds the page to the panel at `/admin/scan-to-ship`, with an item in the Sales group. `props` runs on each visit, for the user who opens the page, so it reads the orders through `OrderResource::scoped_query`: the records the same user reaches on the orders list. `ScanToShipPage::url()` is the page's URL, for a navigation item or a widget's link.

`cargo test` writes the TypeScript types into `resources/js/halogen/scan-to-ship.gen.ts`, so renaming a field in Rust breaks the component's type check rather than the page in production.

The constants and functions a custom page takes:

| Item | Does | Default |
|---|---|---|
| `COMPONENT` | The name the asset module registers the component under | Required |
| `SLUG`, `TITLE` | The path segment, and the heading and tab title | Required |
| `NAVIGATION_LABEL`, `NAVIGATION_ICON`, `NAVIGATION_GROUP`, `NAVIGATION_SORT` | The page's item in the navigation | The title, no icon, no group, unsorted |
| `SHOULD_REGISTER_NAVIGATION` | `false` leaves the page out of the navigation | `true` |
| `MAX_CONTENT_WIDTH` | How wide the content grows (see [Set the layout](layout.md#give-one-page-its-own-width)) | The panel's |
| `REQUIRES_TENANT_SUBSCRIPTION` | `Some(true)` or `Some(false)` against the panel's [subscription](tenant-billing.md) | The panel's |
| `authorize(user)` | Who may open the page | Required |
| `Query`, `props(user, query)` | The URL's parameters, and the props for them | Required |
| `navigation_badge(user)` | A badge on the item, which loads after the page | None |
| `handlers(handlers)` | The requests the component sends | None |
| `header_actions(actions)` | The actions beside the heading | None |
| `transaction(enabled, write)` | Runs handlers and actions in a database transaction | Runs them as they are |

A user whom `authorize` denies sees no item, and opening the URL gives them a `403` with the denial's message. A custom page joins no [cluster](clusters.md).

## Draw the page in a component

The component receives `CustomPageProps<ScanToShipProps>` from `@halogenhq/core`: the page's `title`, its `maxContentWidth`, its `headerActions` and your `props`. The panel's layout draws the sidebar, the breadcrumbs and the header with the title and the actions, and the component draws the content below them:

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

Register the component under the page's `COMPONENT` in the asset module:

```ts {title="resources/js/halogen-extensions.ts"}
import { registerHalogenPage } from '@halogenhq/core/registry';

registerHalogenPage('ScanToShip', () => import('./halogen/pages/scan-to-ship'));
```

The panel loads the module with `.asset_module(AssetModule::new::<React>("/build/halogen-extensions.js"))`, and the component downloads the first time a page shows it. `Section`, `Input`, `EmptyState` and `toast` come from `@halogenhq/react`, so the page matches the panel in light and dark mode, in its accent and in its density. [Asset modules](../extending/asset-modules.md) covers the build, and [Write a component for every renderer](../extending/custom-elements.md) draws the same page as a custom element, which imports no framework.

Moving to or from the page replaces only the content: the sidebar stays mounted, as between Halogen's own pages. When the module fails to load, the page shows the panel's error page inside its layout, with the message "ScanToShip can't show, since the asset module /build/halogen-extensions.js failed to load." A component named in Halogen's `Halogen/` namespace fails the boot.

## Handle the requests the component sends

A handler is a typed `POST` that the component sends beside the page's visits. It implements `PageHandler` for the page:

- `NAME` places it at `POST {panel}/{SLUG}/{NAME}`, here `/admin/scan-to-ship/ship`. `PageHandlers::add` panics on a name that isn't one kebab-case segment, on a second handler of the same name, and on `actions`, which the header's actions use.
- `Input` is a `#[laravel::input]` struct, which its rules validate. Invalid input answers `422` with the fields' errors.
- `Output` is what `handle` answers, as JSON. ts-rs exports both types for the component.
- `authorize` decides who may send it, after the page's own `authorize`, and its denial answers `403` with its message. Without it, everyone who may open the page may send it.
- `handle` does the work, inside the page's `transaction`.

`ShipScanned::url()` is the handler's URL, which `props` passes to the component. The component sends the input through Inertia's `useHttp`, so the request carries the session's XSRF token and waits its turn among the panel's own requests. A number that matches no order answers `404` with "No order #10263.", and an order that already shipped answers `403` with the policy's "Only a pending or processing order ships.", which the component shows in a danger toast.

The panel calls `transaction` for each handler and each header action, with `enabled` set from the panel's `database_transactions()`. Halogen has no database driver of its own, so a page that writes implements it with `laravel::db::transaction`, as above.

## Read parameters from the URL

`Query` is `()` for a page without parameters, or `laravel::http::Query<T>` of a `#[laravel::query]` struct, which the page's URL fills. A field with a fallback, such as an `Option`, falls back when the query string leaves it out or holds what it can't read, so an old bookmark still opens the page. Here `?hours=24` widens the list to a whole day:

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

The page's `props` are an Inertia prop of their own, computed only when the response carries them. A visit that reloads only them runs `props` again with the new parameters and leaves the layout and the header as they are. In the component, `<Link href="?hours=24" only={['props']}>` and `router.reload({ only: ['props'] })` make such visits, as the scan station does after each order ships.

## Add actions to the header

A custom page's header takes the same typed page actions as a [schema page's](schema-pages.md#add-actions-and-widgets-to-the-header). `header_actions` lists them, each a type that implements `PageAction<ScanToShipPage>`. The renderer draws them in the layout's header with its own action components, whatever draws the content, and runs them at `POST {panel}/{SLUG}/actions/{action}` under the page's `authorize` and the action's own, inside the page's `transaction`. A request for an action that is hidden, disabled or refused gets a `403`, and one for an unknown action a `404`.

```sh
laravel make:halogen-action PrintPackingSlips --page ScanToShipPage
```

writes such an action, authorized by the page's own `authorize`, with its test.

## Show the page in several panels

A custom page is a type, so one page serves every panel that registers it, with its props, handlers, actions and access written once. `custom_page_with::<ScanToShipPage>(|page| page.navigation_label("Ship"))` adds it to a panel as `custom_page` does, with a `PageOptions` that sets its `slug`, `navigation_label`, `navigation_group`, `navigation_sort` and `navigation_badge` in that panel, or `without_navigation_group()`. Each panel routes the page and its handlers under its own path, and `ScanToShipPage::url_in::<Warehouse>()` is its URL in the panel `Warehouse`. `halogen::is_panel::<Warehouse>()` tells the page's code which panel serves the request. [Run several panels](multiple-panels.md) covers panels as types.

## Generate a page

```sh
laravel make:halogen-page ScanToShip --custom
```

The command writes the page in `src/admin/pages/scan_to_ship.rs`, adds it to the panel, and writes its component in `resources/js/halogen/pages/scan-to-ship.tsx`, registered with `registerHalogenPage` in `resources/js/halogen-extensions.ts`. When the project has no asset module yet, it creates one, with `vite.halogen.config.ts`, the `build:halogen` and `watch:halogen` scripts, and the panel's `asset_module` line. `--element` writes the component as a custom element in `public/halogen/pages/scan-to-ship.js` instead, which needs no build. `--panel Warehouse` writes the page for that panel.

## Troubleshooting

### The page shows an error that its component can't show

The asset module didn't load, or registers no component under the page's `COMPONENT`. Check that the build wrote the file the panel's `asset_module` names, and that the name in `registerHalogenPage` matches `COMPONENT` exactly.

### A handler answers 404

The panel routes only the handlers that `handlers` adds, under each panel that registers the page. Check that the page's `handlers` adds the handler and that the component posts to the URL that `url()` gave, not one written by hand.

## See also

- How-to: [Build a page from fields, tables and widgets](schema-pages.md)
- Reference: [Asset modules](../extending/asset-modules.md)
- How-to: [Write a component for every renderer](../extending/custom-elements.md)
- Testing: [Test pages, dashboards and widgets](../testing/pages-and-widgets.md)
- [`CustomPage` on docs.rs](https://docs.rs/halogen/latest/halogen/custom/trait.CustomPage.html)
