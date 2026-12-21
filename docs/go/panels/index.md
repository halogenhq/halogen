---
title: "Panels"
description: Choose a panel's access rule, renderer, routes and navigation, then configure the area your team uses.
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

`Panel()` returns a `*halogen.Panel[models.User]`. It checks `policies.ViewPanel` for admission, draws its pages with the renderer that `Renderer(react.New())` names, and registers Shop's dashboard, resources, settings page and account features.

::include[../../../go/examples/shop/admin/panel.go#panels/index/1]{meta='title="admin/panel.go"'}

`halogen.NewPanel("admin", policies.ViewPanel)` gives the panel the ID `admin` and the path `/admin`. It takes the access ability as the policy's function, which it calls on each check, and the ability's user, `models.User`, types the panel. `halogen.For[models.User]()` keeps that type for the package's resources, pages and dashboards.

Register the resources that your forms and [relation managers](../resources/relation-managers.md) use too. Shop's panel lists `OrderItems()` for the order's Items manager and `Tags()` for the product tag selector.

List the panel in `laravel.Options.Packages`, beside [Halogen's commands](../getting-started/installation.md#add-the-dependencies-and-command-provider): `Packages: []laravel.Package{console.New[models.User](), admin.Panel()}` in Shop's `bootstrap/app.go`. The panel registers what it takes itself: its renderer and the stores of its features. Its `Register` checks every declaration, such as the [relationships](../reference/boot-resources.md#relationships), as the application starts. The start fails with every problem it finds, joined in one error.

## Why it works this way

Like Filament, Halogen keeps each panel's navigation and appearance with its page registrations. A Go panel carries its user type, `*halogen.Panel[models.User]`, so the policies and callbacks it takes receive a `*models.User`. Panels can share resources, while each registers its own routes and the policies govern each destination.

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

- Explanation: [Page kinds](../pages/index.md)
- How-to: [Decide who may use a panel](../../users-and-access/index.md#panel-access)
- Testing: [Smoke tests](../testing/smoke-tests.md)
