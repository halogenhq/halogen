---
title: "Panels"
description: Choose a panel’s access rule, renderer, routes and navigation, then configure the area your team uses.
type: explanation
related:
  - panels/navigation
  - panels/branding
  - pages/schema-pages
  - panels/multiple-panels
  - concepts/request-lifecycle
prerequisites:
  - concepts
filament: Panel configuration
---

Choose who can enter the panel and where they should land. Shop's sales and catalog teams share a dashboard at `/admin`. Packers can use [a separate panel](multiple-panels.md) that opens on Orders. If each store needs the same pages with its own records, start with [tenant boundaries](../../users-and-access/tenancy.md).

## The panel declaration

Use the `Department` enum to give resources a choice of two sidebar groups. The `panel()` function returns a `Panel<User>`. It checks `AdminPolicy::view_panel` for admission and selects `halogen_react::React` to draw the pages.

::include[../../../rust/examples/shop/docs/panels/src/index.rs#panels/index/1]{meta='title="src/admin/mod.rs"'}

`ShopDashboard` supplies the home page. The four resource registrations put orders, customers, products and categories in the panel. The builder also sets Shop's accent color and hides seconds on time inputs.

Register the resources that your forms and [relation managers](../resources/relation-managers.md) use too. With Shop's full resource definitions, add `resources::OrderItemResource` for the Items manager and `resources::TagResource` for the product tag selector.

Add `providers.add(admin::panel())` in `src/app.rs`. The default identity is `Admin`. The service provider checks the [relationships](../reference/boot-resources.md#relationships) at boot and mounts the panel's routes under `/admin`.

## Why it works this way

Like Filament, Halogen keeps each panel's navigation and appearance with its page registrations. In Rust, the user and identity types distinguish panels that share resources. Each panel can send users back to its own list after a save.

On a [protected request](../concepts/request-lifecycle.md), admission runs before the destination's policy. A hidden navigation item still has a URL. Use the policy to restrict access.

## Guides

- [Add panel middleware](middleware.md) where your checks have the request data they need.
- [Run several panels](multiple-panels.md) over shared resources.
- [Organize the navigation](navigation.md) with groups, badges and links.
- [Group resources in a cluster](clusters.md) under one URL prefix.
- [Customize the user menu](user-menu.md) with links and actions.
- [Brand a panel](branding.md) with your store's name and logo.
- [Set content widths and navigation layout](layout.md).
- [Configure the command palette](command-palette.md) and its shortcut.
- [Customize failed-request feedback](errors.md).
- [Configure breadcrumbs](breadcrumbs.md) for record pages.
- [Translate a panel](languages.md) for your team.
- [Configure time zones and formatting](time-zones.md) per user.

## Reference

- [Panel configuration](configuration.md) lists builder options and defaults.
- [Colors](colors.md) covers semantic roles and contrast.
- [Icons](icons.md) covers sets, aliases and custom shapes.

## See also

- **Explanation** [Page kinds](../pages/index.md)
- **How-to** [Decide who may use a panel](../../users-and-access/index.md#panel-access)
- **Testing** [Smoke tests](../testing/smoke-tests.md)
