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

A panel gives a team one application area with its own entry rule, pages and navigation. It is a Laravel for Go package, which the application lists in `bootstrap/app.go`, so the application's start checks the panel before it serves a route.

Choose the audience first: one panel can serve a whole store, while separate panels can give catalog staff and packers different entry points. A tenant-aware panel additionally selects the store within that area.

## The panel declaration

Shop registers its resources, dashboard, account pages and appearance through one builder:

::include[../../../go/examples/shop/admin/panel.go#panels/index/1]{meta='title="admin/panel.go"'}

List the panel in `laravel.Options.Packages`, beside [Halogen's commands](../getting-started/installation.md#add-the-dependencies-and-command-provider): `Packages: []laravel.Package{console.New[models.User](), admin.Panel()}` in Shop's `bootstrap/app.go`. The panel registers what it takes, its renderer and the stores of its notifications and discussions. `halogen.NewPanel("admin", policies.ViewPanel)` gives the panel the ID `admin` and the path `/admin`, and takes its access ability as the policy's function, which it calls on each check. `models.User`, the user of that ability, types the panel's user. The renderer supplies the page components, and resource and page declarations supply their data. The panel's `Register` checks every declaration as the application starts, and the start fails with every problem it finds, joined in one error.

## Why it works this way

Like Filament, Halogen groups access, navigation and appearance in a panel. A Go panel also carries its user type, `*halogen.Panel[models.User]`, so the policies and the callbacks it takes receive a `*models.User`. Resources can be reused across panels while each panel registers its own routes and the policies still govern each destination.

An item missing from navigation doesn't revoke access. The request checks panel admission, then the destination's authorization. Read [How a panel handles a request](../concepts/request-lifecycle.md) before adding middleware.

## Guides

- [Add panel middleware](middleware.md)
- [Run several panels](multiple-panels.md)
- [Organize the navigation](navigation.md)
- [Group resources in a cluster](clusters.md)
- [Customize the user menu](user-menu.md)
- [Brand a panel](branding.md)
- [Set content widths and navigation layout](layout.md)
- [Configure the command palette](command-palette.md)
- [Customize failed-request feedback](errors.md)
- [Configure breadcrumbs](breadcrumbs.md)
- [Translate a panel](languages.md)
- [Configure time zones and formatting](time-zones.md)

## Reference

- [Panel configuration](configuration.md)
- [Colors](colors.md)
- [Icons](icons.md)

## See also

- Explanation: [Page kinds](../pages/index.md)
- How-to: [Decide who may use a panel](../users-and-access/panel-access.md)
- Explanation: [Testing a panel](../testing/index.md)
