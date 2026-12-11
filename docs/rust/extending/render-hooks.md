---
title: Insert content with render hooks
description: Insert a component at a render hook, with typed props, policy checks, the page's record and filters for resources and pages.
type: how-to
related:
  - extending/render-hooks
  - extending/asset-modules
  - extending/custom-elements
  - plugins/build
prerequisites:
  - concepts/schema-and-renderers
filament: Render hooks
---

Insert a typed component in a named panel region, such as help below the login form or a note under the heading of a product's edit page. Read [extension boundaries](index.md) first and choose a place from the shared [render hook places](../../shared/render-hook-places.md).

## Declare the hook's props

Implement `HookComponent` with its registry name and serializable props:

```rust,standalone_crate {title="src/admin/components/login_help.rs"}
use halogen::HookComponent;
use serde::Serialize;

/// What the note under the login form receives.
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct LoginHelpProps {
    /// Where a member of the team asks for an account.
    pub contact: String,
}

pub struct LoginHelp;

impl HookComponent for LoginHelp {
    const COMPONENT: &'static str = "LoginHelp";
    type Props = LoginHelpProps;
}
# fn main() {}
```

Props hold the data that the browser's component draws. A hook is structured content rather than HTML rendered on the server, and its renderer component or custom element follows the shared component contracts.

## Register the hook and module

Register the note at the login form's trailing place:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct LoginHelpProps {
#         pub contact: String,
#     }
#     pub struct LoginHelp;
#     impl halogen::HookComponent for LoginHelp {
#         const COMPONENT: &'static str = "LoginHelp";
#         type Props = LoginHelpProps;
#     }
# }
use halogen::{AssetModule, CustomElements, Panel, RenderHook};
use halogen_react::React;

use crate::components::{LoginHelp, LoginHelpProps};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .render_hook::<LoginHelp>(
            RenderHook::LoginFormAfter,
            LoginHelpProps {
                contact: "olivia@example.com".into(),
            },
        )
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["LoginHelp"]),
        )
}
# fn main() {}
```

The asset module implements `LoginHelp` and lists it in its manifest. A `CustomElements` module works with every renderer, and a module for one renderer works with that renderer alone. The shared [custom-element guide](../../shared/custom-elements.md) describes the drawing and the registry call.

The login form's hooks show to guests. Give them only props that their audience may read: a hook adds no policy around its data.

## Limit the pages and resource

Use `render_hook_with` when the registration needs filters:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct PriceNoteProps {
#         pub text: String,
#     }
#     pub struct PriceNote;
#     impl halogen::HookComponent for PriceNote {
#         const COMPONENT: &'static str = "PriceNote";
#         type Props = PriceNoteProps;
#     }
# }
use halogen::schema::PageComponent;
use halogen::{AssetModule, CustomElements, Panel, RenderHook};
use halogen_react::React;

use crate::admin::resources::ProductResource;
use crate::components::{PriceNote, PriceNoteProps};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>()
        .render_hook_with::<PriceNote>(RenderHook::PageHeaderHeadingAfter, |hook| {
            hook.props(PriceNoteProps {
                text: "Prices include sales tax.".into(),
            })
            .resource::<ProductResource>()
            .pages([PageComponent::ResourcesCreate, PageComponent::ResourcesEdit])
        })
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["PriceNote"]),
        )
}
# fn main() {}
```

`resource::<ProductResource>()` and the typed `PageComponent` values choose where the price note shows: the product list, its create, edit and View pages and its related pages for the resource, narrowed to the create and edit pages here. They limit where it draws, and grant no access to the resource. A panel without the resource renders the note nowhere.

## Load props for the user

Compute the props on each visit, and show the hook only to users that an ability lets see it:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct OrdersToShipProps {
#         pub count: u64,
#     }
#     pub struct OrdersToShip;
#     impl halogen::HookComponent for OrdersToShip {
#         const COMPONENT: &'static str = "OrdersToShip";
#         type Props = OrdersToShipProps;
#     }
# }
use halogen::{AssetModule, CustomElements, HookPage, Panel, RenderHook};
use halogen_react::React;

use crate::components::{OrdersToShip, OrdersToShipProps};
use crate::models::{Order, OrderPolicy, OrderStatus, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .render_hook_with::<OrdersToShip>(RenderHook::TopbarEnd, |hook| {
            hook.props_with(|_user: User, _page: HookPage| async move {
                let open = [OrderStatus::Pending, OrderStatus::Processing];
                let orders = Order::query().filter(Order::status.is_in(&open));
                Ok(OrdersToShipProps {
                    count: orders.count().await?,
                })
            })
            .visible_for(OrderPolicy::view_any)
        })
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["OrdersToShip"]),
        )
}
# fn main() {}
```

`props_with` runs on the server, once the page that shows the component asks for its props: the registration carries `props: null` and a `propsKey`, and the browser reads the value from the optional shared prop `renderHookProps`. Guests never see a component whose props come from the user. Scope a query to the user and the tenant when its data is restricted: an ability that hides the hook doesn't turn an unscoped count into an authorized one.

## Read the page's record

The closure's second argument, a [`HookPage`](https://docs.rs/halogen/latest/halogen/struct.HookPage.html), names the page that the component renders on. `resource_slug()` is the slug of the resource whose page it is, such as `products`, and `record_key()` the key of the page's record, as the write events carry it. A note under the heading of a product's edit page counts the order lines of that product:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize)]
#     pub struct ProductSalesProps {
#         pub order_lines: u64,
#     }
#     pub struct ProductSales;
#     impl halogen::HookComponent for ProductSales {
#         const COMPONENT: &'static str = "ProductSales";
#         type Props = ProductSalesProps;
#     }
# }
use halogen::schema::PageComponent;
use halogen::{AssetModule, CustomElements, HookPage, Panel, RenderHook};
use halogen_react::React;
use serde_json::Value;

use crate::admin::resources::ProductResource;
use crate::components::{ProductSales, ProductSalesProps};
use crate::models::{OrderItem, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .resource::<ProductResource>()
        .render_hook_with::<ProductSales>(RenderHook::PageHeaderHeadingAfter, |hook| {
            hook.props_with(|_user: User, page: HookPage| async move {
                let order_lines = match page.record_key().and_then(Value::as_i64) {
                    Some(product) => {
                        OrderItem::query()
                            .filter(OrderItem::product_id.eq(product))
                            .count()
                            .await?
                    }
                    None => 0,
                };
                Ok(ProductSalesProps { order_lines })
            })
            .resource::<ProductResource>()
            .pages([PageComponent::ResourcesEdit])
        })
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["ProductSales"]),
        )
}
# fn main() {}
```

A record's edit and View pages, its record pages and its relation pages give the key once they have read the record under its policy, so the key is always one that the user may open. A list and a create page give the resource's slug and no key, and a page of no resource, such as the dashboard or a custom page, gives neither. A hook scoped to resources with `resource::<R>()` has its props computed on those resources' pages alone, so the product's count runs nowhere else. Its `pages` filter applies in the browser, which asks for the props only where the component shows.

## Check registration

The panel's boot checks each registration: a component with no props, an empty `COMPONENT`, props that don't serialize to JSON, and a plugin's component that none of the plugin's asset modules lists. The boot report names the hook and the component:

```text
the render hook `topbarEnd`'s `OrdersToShip` has no props: give them with `props(..)` or `props_with(..)`
```

Keep the props' `.schema.json`, their Rust type and the registry's name aligned. `assert_custom_props` validates props set once with `props`. A feature test reads props computed with `props_with` from the page's partial reload of `renderHookProps`, at the `propsKey` that the registration in `panel.renderHooks` carries.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](../plugins/build.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test server extensions](../testing/extensions.md)
