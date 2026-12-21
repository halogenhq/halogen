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

Use a render hook to show account help below the login form or a sales count on a product's Edit page. Choose a [hook location](../../shared/render-hook-places.md) and a [component type](index.md) for the content.

## Declare the hook's props

Implement `HookComponent` for `LoginHelp`. Its `COMPONENT` names the browser registration and `LoginHelpProps` carries the address staff can contact for an account.

::include[../../../rust/examples/shop/src/admin/components/login_help.rs#extending/render-hooks/1]{meta='title="src/admin/components/login_help.rs"'}

The server serializes the props as data. A renderer component or custom element supplies the markup.

## Register the hook and module

Import `LoginHelp` and `LoginHelpProps` from `crate::admin::components`. In `panel`, pass the contact address to `Panel::render_hook` at `RenderHook::LoginFormAfter`. Register the element on the same panel.

::include[../../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/2]{meta='title="src/admin/mod.rs"'}

Guests can read the address. Use only public information in these props. The panel's sign-in policy doesn't restrict what guests see on the login form.

The `CustomElements` target works with any renderer. The [custom element guide](../../shared/custom-elements.md) covers the registry call in `/halogen/elements.js`.

## Limit the pages and resource

For a sales tax reminder, use `Panel::render_hook_with` and import `PageComponent` from `halogen::schema`. Register `ProductResource` on the panel and scope `PriceNote` to that resource's Create and Edit pages.

::include[../../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/3]{meta='title="src/admin/mod.rs"'}

The panel registration makes the resource available. The hook's `resource` filter narrows the note to product pages, and `pages` excludes the list, View and related pages. Neither filter grants access. Without the resource the note has nowhere to appear.

## Load props for the user

Show `OrdersToShip` at `TopbarEnd` for users allowed by `OrderPolicy::view_any`. The async `props_with` closure receives `User` and `HookPage` and counts pending and processing orders.

::include[../../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/4]{meta='title="src/admin/mod.rs"'}

The registration carries `props: null` and a `propsKey`. When the hook appears, the browser requests the optional shared prop `renderHookProps` and looks up that key. Guests never receive a user-dependent hook.

This query counts all open orders. If the user or tenant can see only some orders, scope the query too. `visible_for` decides who can see the hook.

## Read the page's record

For a count under the product heading, use the closure's [`HookPage`](https://docs.rs/halogen/latest/halogen/struct.HookPage.html). `ProductSales` reads the numeric record key and counts matching `OrderItem` rows. A missing or nonnumeric key gives zero.

::include[../../../rust/examples/shop/docs/extending/src/render_hooks.rs#extending/render-hooks/5]{meta='title="src/admin/mod.rs"'}

`record_key` gives the authorized record's key on Edit, View, record pages and relation pages. The count measures order lines, regardless of the quantity on each line. List and Create have a `resource_slug` but no record key. A dashboard or custom page has neither.

The server limits props to the resources named by `resource`. The browser applies `pages` and requests the count on Edit.

## Check registration

Boot the panel to catch an empty component name, missing props or fixed props that fail JSON serialization. A plugin must list its hook component in its own modules. A missing props declaration names the location and component.

```text
the render hook `topbarEnd`'s `OrdersToShip` has no props: give them with `props(..)` or `props_with(..)`
```

Check fixed props against the component's JSON Schema with `assert_custom_props`. For `props_with`, find `propsKey` in `panel.renderHooks`. Request `renderHookProps` in a partial reload and assert the value under that key.

## See also

- Reference: [Asset modules](asset-modules.md)
- How-to: [Build a plugin](../plugins/build.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Testing: [Test server extensions](../testing/extensions.md)
