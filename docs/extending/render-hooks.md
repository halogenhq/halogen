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

Place typed content around Shop's pages, from a public login note to a count of orders that only the users allowed to see orders receive.

Before you start: [Write a custom field, column or entry](custom-components.md) covers component declarations. Read [Asset modules](asset-modules.md) and choose a place from [Render hook places](render-hook-places.md).

## Type the component's props

Declare the contact address shown below the login form:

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

`HookComponent` supplies the registry name and the props type. `laravel make:halogen-component LoginHelp --hook --element` scaffolds this Rust type, a custom element and `resources/js/halogen/login-help.schema.json`, the JSON Schema of the props. Give the schema a `contact` string property, then generate its TypeScript with `npx json2ts -i 'resources/js/halogen/*.schema.json' -o resources/js/halogen`, which writes `login-help.schema.d.ts` for the component to import.

## Add it to a place

Register the hook and the module that implements it on the panel:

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

`render_hook` adds the component after earlier registrations at `LoginFormAfter`. The fixed props are serialized into page data. Document and guest-form hooks can reach guests, so their props must be public.

## Write the component

A custom element reads the hook's data from its `props` property:

```js {title="public/halogen/components/login-help.js"}
/** @typedef {import('@halogenhq/core').HalogenHookElement<import('../../../resources/js/halogen/login-help.schema').LoginHelpProps>} Hook */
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

Register its loader under `LoginHelp::COMPONENT`:

```js {title="public/halogen/elements.js"}
import { registerHalogenElement } from '@halogenhq/core/registry';

registerHalogenElement('LoginHelp', 'app-login-help', () => import('./components/login-help.js'));
```

A React implementation receives the same data through `RenderHookProps<LoginHelpProps>`, with the props type from the same generated file:

```tsx {title="resources/js/halogen/components/login-help.tsx"}
import type { RenderHookProps } from '@halogenhq/core';
import type { LoginHelpProps } from '../login-help.schema';

export default function LoginHelp({ props }: RenderHookProps<LoginHelpProps>) {
    return <p className="text-center text-sm text-muted-foreground">No account yet? Ask {props.contact}.</p>;
}
```

For that implementation, register the default export with `registerHalogenComponent` in a module targeting `React`. Choose one implementation for each name, and list the name in that module's [manifest](asset-modules.md#manifests).

## Show it on one resource's pages

Use `render_hook_using` to narrow a price note to the product create and edit pages:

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

Define and register `PriceNote` following the login note's pattern. `resource::<R>()` selects the resource's list, create, edit, View and related pages; repeated calls add resources. `pages` selects [page components](render-hook-places.md#page-components). Together they select the intersection.

Register every resource named by a scope on the panel. Unresolved resource types produce an empty slug filter, which the renderer treats as unrestricted. [Narrowing a place](render-hook-places.md#narrowing-a-place) describes this behavior. Neither filter authorizes access to props.

## Compute the props for each user

Count orders awaiting shipment when a user whose policy allows it views the top-bar hook:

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
        .render_hook_using::<OrdersToShip>(RenderHook::TopbarEnd, |hook| {
            hook.props_using(|_user: User| async move {
                let open = [OrderStatus::Pending, OrderStatus::Processing];
                let orders = Order::query().filter(Order::status.is_in(&open));
                Ok(OrdersToShipProps {
                    count: orders.count().await?,
                })
            })
            .visible_to(OrderPolicy::view_any)
        })
        .asset_module(
            AssetModule::new::<CustomElements>("/halogen/elements.js")
                .components(["OrdersToShip"]),
        )
}
# fn main() {}
```

Register an `OrdersToShip` component that reads `props.count`. `visible_to(OrderPolicy::view_any)` checks the user's policy for both the component and its props. A denied user receives neither, and guests never receive hooks that use `visible_to` or `props_using`.

Computed props arrive through the optional shared prop `renderHookProps`. A hook entering view requests it through `WhenVisible`, so the initial page doesn't wait for the query. The request computes every hook that its ability allows, including hooks that a resource or page filter keeps off the current page.

In a [tenant panel](../panels/tenancy.md), the closure runs under the request's tenant. Keep authorization in `visible_to` and apply any record scoping the query needs.

## Troubleshooting

### The panel fails to boot: the component has no props

```text
the render hook `topbarEnd`'s `OrdersToShip` has no props: give them with `props(..)` or `props_using(..)`
```

Call `props` or `props_using` in the registration closure, even when the props struct is empty.

### The component doesn't show for a guest

Guest hooks are limited to document and guest-form places, with fixed props and no policy ability. Use a public fixed-props component for those places.

### The component shows a notice in its place

Check the component's name, its compatible module's manifest and its registry call. Rebuild and deploy the module if its registration changed.

## See also

- Reference: [Render hook places](render-hook-places.md)
- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](build-a-plugin.md)
- Reference: [`Plugin`](plugin-reference.md)
