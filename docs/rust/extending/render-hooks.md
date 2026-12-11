---
title: Insert content with render hooks
description: Insert a component at a render hook, with typed props, policy checks and filters for resources and pages.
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

Insert a typed component in a named panel region, such as help below the login form. Read [extension boundaries](index.md) first and choose a place from the shared [render hook places](../../shared/render-hook-places.md).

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

Props contain the data delivered to the browser implementation. A hook is structured content, rather than server-rendered HTML. Its renderer component or custom element follows the shared component contracts.

## Register the hook and module

Register content at the login form's trailing place:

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

The asset module must implement `LoginHelp` and list it in its manifest. `CustomElements` works across renderers; a renderer-targeted module works only with that renderer. Shared's [custom-element guide](../../shared/custom-elements.md) describes the drawing and registry call.

Login hooks may be shown to guests. Supply only props that are safe for their audience; declaring a hook doesn't introduce a policy around its data.

## Limit the pages and resource

Use `render_hook_with` when registration needs filters:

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

The resource type and typed `PageComponent` values select where this price note appears. They limit presentation, rather than granting access to the resource. The shared places reference lists which regions receive which page and record context.

## Load props for the user

Compute request-specific props and gate the hook with an ability:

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
use halogen::{AssetModule, CustomElements, Panel, RenderHook};
use halogen_react::React;

use crate::components::{OrdersToShip, OrdersToShipProps};
use crate::models::{Order, OrderPolicy, OrderStatus, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .render_hook_with::<OrdersToShip>(RenderHook::TopbarEnd, |hook| {
            hook.props_with(|_user: User| async move {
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

The callback runs on the server. Scope any record queries to the user and tenant when the data is restricted. A visibility rule doesn't transform an unscoped aggregate into an authorized one; use the resource's scoped query when that is the intended boundary.

## Check registration

The panel checks that a compatible asset module lists each hook component. Plugin hooks must be provided by that plugin's own modules. A missing registration produces a boot report identifying its owner and component:

```text
the render hook `topbarEnd`'s `OrdersToShip` has no props: give them with `props(..)` or `props_with(..)`
```

Keep props schema, Rust serialization and registry names aligned. `assert_custom_props` validates custom props; configured-panel boot catches manifest and page-registration errors.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](../plugins/build.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test server extensions](../testing/extensions.md)
