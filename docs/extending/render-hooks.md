---
title: Insert content with render hooks
description: Insert a component at a render hook, with typed props, policy checks and filters for resources and pages.
type: how-to
related:
  - extending/render-hook-places
  - extending/asset-modules
  - extending/custom-elements
  - extending/build-a-plugin
prerequisites:
  - core-concepts/frontend
filament: Render hooks
---

Put a component of your own at one of the layout's fixed places, such as below the login form, at the end of the top bar or under a page's heading, with props typed in Rust.

Before you start: a render hook's component lives in an [asset module](asset-modules.md), as a [custom field's](custom-components.md) does. [Render hook places](render-hook-places.md) lists every place.

## Name the component and its props

A render hook renders a component whose type implements `HookComponent`: the name that the asset module registers, and the struct of props that the component receives. The shop's login page tells the team whom to ask for an account:

```rust,standalone_crate {title="src/admin/components/login_help.rs"}
use halogen::HookComponent;
use serde::Serialize;

/// What the note under the login form receives.
#[derive(Serialize, halogen::TS)]
#[ts(
    crate = "halogen::ts_rs",
    export,
    export_to = "../resources/js/halogen/login-help.gen.ts"
)]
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

`laravel make:halogen-component LoginHelp --hook --element` writes this type with a custom element for it.

## Add it to a place

`Panel::render_hook` puts the component at a place, with its props, after anything the place renders already:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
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

The document's places and the guest pages' forms also render for guests, so the props of a component there are public: never put anything in them that a guest may not read. Every other place renders only for the users whom the panel lets in.

## Write the component

The component receives the props as `props`. As a custom element, which every renderer hosts:

```js {title="public/halogen/components/login-help.js"}
/** @typedef {import('@halogenhq/core').HalogenHookElement<import('../../../resources/js/halogen/login-help.gen').LoginHelpProps>} Hook */
class LoginHelp extends HTMLElement {
    /** @type {Hook['props'] | undefined} */
    #props;

    /** @param {Hook['props']} props */
    set props(props) {
        this.#props = props;
        this.#render();
    }

    connectedCallback() {
        this.#render();
    }

    #render() {
        if (!this.isConnected || !this.#props) return;
        const text = this.querySelector('p') ?? this.appendChild(document.createElement('p'));
        text.className = 'text-center text-sm text-muted-foreground';
        text.textContent = `No account yet? Ask ${this.#props.contact}.`;
    }
}

customElements.define('app-login-help', LoginHelp);
```

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('LoginHelp', 'app-login-help', () => import('./components/login-help.js'));
```

As a React component, it is the default export of a file that a React module registers with `registerHalogenComponent`, typed by `RenderHookProps<LoginHelpProps>` from `@halogenhq/core`:

```tsx {title="resources/js/halogen/components/login-help.tsx"}
import type { RenderHookProps } from '@halogenhq/core';
import type { LoginHelpProps } from '../login-help.gen';

export default function LoginHelp({ props }: RenderHookProps<LoginHelpProps>) {
    return <p className="text-center text-sm text-muted-foreground">No account yet? Ask {props.contact}.</p>;
}
```

The module that registers the component lists it in `components([..])`, as with every custom component: [Asset modules](asset-modules.md#manifests) explains why.

## Show it on one resource's pages

`Panel::render_hook_using` says more about where and for whom the component renders. A banner under the heading of a product's create and edit pages reminds the admins that prices include sales tax:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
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
        .render_hook_using::<PriceNote>(RenderHook::PageHeaderHeadingAfter, |hook| {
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

- `resource::<R>()` renders the component only on the pages of the resource `R`: its list, its create, edit and View pages, and its related pages. Call it again to add another resource. Register `R` on the panel when using it as a scope; see [Narrowing a place](render-hook-places.md#narrowing-a-place).
- `pages([..])` renders it only on those [page components](render-hook-places.md#page-components), here the create and edit pages.

Register `PriceNote` in `public/halogen/elements.js` and define its element, following the login help example. Both filters together narrow to their intersection: the product's create and edit pages, and no other resource's.

## Compute the props for each user

`props_using` computes the props on each visit, for the logged-in user. The shop's top bar shows the staff how many orders wait to ship:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
# mod components {
#     #[derive(serde::Serialize, halogen::TS)]
#     #[ts(crate = "halogen::ts_rs")]
#     pub struct OrdersToShipProps {
#         #[ts(type = "number")]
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
        .render_hook_using::<OrdersToShip>(RenderHook::TopbarEnd, |hook| {
            hook.props_using(|_user: User| async move {
                let open = [OrderStatus::Pending, OrderStatus::Processing];
                let orders = Order::query().filter(Order::status.is_in(&open));
                Ok(OrdersToShipProps {
                    count: orders.count().await?,
                })
            })
            .visible(OrderPolicy::view_any)
        })
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["OrdersToShip"]),
        )
}
# fn main() {}
```

Register an `OrdersToShip` element in the module and render its `props.count`.

The renderer requests the optional shared prop `renderHookProps` when a hook with computed props enters view. That request computes every hook's `props_using` whose `visible` check allows the user, including hooks outside the page's resource or page filters. The initial page response doesn't wait for these queries.

In a panel with [tenants](../panels/tenancy.md), the closure runs under the request's tenant, as the page does. Guests never see a component whose props come from the user.

`visible(ability)` shows the component only to the users whom a policy method without a record allows, such as `OrderPolicy::view_any` or `ProductPolicy::create`. A user it refuses gets neither the component nor its props.

## Troubleshooting

### The panel fails to boot: the component has no props

```text
the render hook `topbarEnd`'s `OrdersToShip` has no props: give them with `props(..)` or `props_using(..)`
```

`render_hook_using`'s closure set neither. Every hook's component receives props, even an empty struct.

### The component doesn't show for a guest

Only the places of the document and of the guest pages' forms render for guests, and only with props set once. A component with `props_using` or `visible` never renders for a guest.

### The component shows a notice in its place

No module that the page loaded registers its name. Check the name in the module against the type's `COMPONENT`, and that the module's `components([..])` lists it.

## See also

- Reference: [Render hook places](render-hook-places.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Reference: [`Plugin`](plugin-reference.md)
