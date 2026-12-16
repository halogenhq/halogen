---
title: "Organize the navigation"
description: Arrange authorized resource and page links using groups, nested items, active icons, badges and per-user navigation.
type: how-to
related:
  - panels/clusters
  - panels/user-menu
  - panels/layout
  - resources/labels-and-urls
  - panels/command-palette
prerequisites:
  - panels
filament: Navigation
---

Help staff reach the store's catalog and sales work through grouped navigation. Register the [panel](index.md) and its destinations before arranging their items.

## Declare navigation groups

Name each group by its label, which a resource's `NavigationGroup` and a page's name the same way. Shop keeps the labels in constants of its `admin` package, `sales` and `catalog`, so that the panel and its resources can't spell them apart:

::include[../../../go/examples/shop/docs/panels/navigation/groups/panel.go#panels/navigation/1]{meta='title="admin/panel.go"'}

A label is words or a label of one of your [catalogs](languages.md#label-your-own-fields-from-a-catalog). An item joins the group whose label has the same key, a catalog's key or the words themselves, so it finds its group in every language.

The items without a group lead, the home dashboard among them. The declared groups follow in their order, and the groups that items name without a declaration come last. A group without an item that the user may see is left out. Items with a `NavigationSort` come first in their group, lowest first, then the others in the panel's order. A resource's `ViewAny` and a page's policy decide who sees its item.

A group's `Icon` replaces its items' icons with one shape, and in the sidebar collapsed to its rail the group becomes a menu. `Collapsible` lets the user fold the group, and `Collapsed` starts it folded. The browser keeps each choice until the user logs out.

A resource's, a page's or a dashboard's `WithoutNavigation` leaves out its item and keeps its routes. The account and tenant pages live in their menus rather than the sidebar.

A plugin's resource or page is a value that the plugin configures before it adds it, so a plugin's setter takes the group and passes it on to the resource's or the page's `NavigationGroup`, `NavigationLabel` and `NavigationSort`.

## Add application links

Add links with `navigation.NewItem` and the panel's `NavigationItems`:

::include[../../../go/examples/shop/docs/panels/navigation/items/panel.go#panels/navigation/2]{meta='title="admin/panel.go"'}

| Method | Takes | Result |
|---|---|---|
| `URL` | `string` | A fixed link |
| `URLFunc` | `func(ctx context.Context, user *U) (string, error)` | A destination that depends on the request or the user |
| `OpenURLInNewTab` | Nothing | Opens in another browser tab |
| `Icon` | `schema.Icon` | The item's icon |
| `ActiveIcon` | `schema.Icon` | The icon while the item's page is open |
| `Group` | `string` or an `i18n.Label` | The group it joins |
| `Sort` | `int` | Its position within the group |
| `VisibleFor` | `func() auth.Ability[U]` | Who sees the item |
| `BadgeFunc` | `func(ctx context.Context, user *U) (*schema.NavigationBadge, error)` | A badge that loads after the page |
| `ParentItem` | A resource or page of the panel | The item that it nests under |

`navigation.NewItem` takes the item's own label the same way, and reads a catalog's in the request's locale each time the navigation is built. A literal URL stays as written. Give a panel destination a `URLFunc` that builds its URL from the resource, such as `orders.CreateURL(ctx)`, so that its URL follows the panel's path, a cluster and a tenant. Visibility governs the item; the destination still authorizes its own requests. The boot refuses an item without a label, an item that leads nowhere, and a resource's or a page's item with a URL of its own.

In the table, `U` is the type of the panel's users. An item is declared without it and learns it from its functions, so write them all over the panel's. The boot refuses an item whose functions take another type, here and in the [user menu](user-menu.md) and the tenant menu:

```text
halogen: the admin panel's Docs navigation item takes the user type models.Customer, not the panel's, models.User: write its functions over *models.User
```

`navigation.NewResourceItem`, `NewPageItem` and `NewClusterItem` stand for a registered resource, page or [cluster](clusters.md#show-counts-in-the-cluster): the item takes the place of the one that the panel adds for it, and keeps its label, icon, group, sort, parent, active icon and badge unless it sets its own. A destination that the panel doesn't register fails the boot:

```text
halogen: a navigation item names the categories resource, which the panel doesn't register: add it to the panel
```

## Show a count beside an item

Compute a badge with a scoped query in the resource's `NavigationBadgeFunc`:

::include[../../../go/examples/shop/docs/panels/navigation/badge/orders.go#panels/navigation/3]{meta='title="admin/orders.go"'}

The function runs after the page shows, so a slow count never holds it up. A `schema.NavigationBadge` without a `Color` is `primary`, and a `Tooltip` says what the number counts. The sidebar collapsed to its rail shows a dot in place of the badge. A guest receives no badges. Count through the resource's `ScopedQuery`, so that a tenant or the resource's `QueryFunc` narrows the count as it narrows the list.

In a panel that [broadcasts](../realtime/live-data.md), a write of the resource's records reloads the badges, from any browser or job, and so does each event that its list follows.

An item's `BadgeFunc` replaces the badge of the resource or page that it stands for. Halogen runs it only for a user who sees the item: a user whom the destination's policy turns away gets neither the item nor its badge. A member of a cluster shows its badge in the cluster's sub-navigation.

## Nest an item under another

Declare the item that a resource's item nests under with `NavigationParentItem`, which takes the parent's resource value:

::include[../../../go/examples/shop/docs/panels/navigation/parent/categories.go#panels/navigation/4]{meta='title="admin/categories.go"'}

Categories show under Products in the Catalog group. Pass the value that the panel registers, `products` in `Resources(products, Categories(products))`, since the parent is matched by that value.

A panel's item for the same resource or page sets its own parent instead:

::include[../../../go/examples/shop/docs/panels/navigation/parentitem/panel.go#panels/navigation/5]{meta='title="admin/panel.go"'}

Children stay one level deep and share their parent's group. A user who doesn't see the parent sees the child in its place in the group. The boot refuses a parent that the panel doesn't register, an item that is its own parent, a parent under another item, a parent in another group and two items that name one resource or page:

```text
halogen: the categories resource's item is under the products resource's, which is in another group: give both one NavigationGroup
```

## Mark the open page with another icon

`NavigationActiveIcon(schema.IconFolderOpen)` replaces the item's icon while one of the resource's pages is open, as the Categories sample above shows, and an item's `ActiveIcon` replaces the declared one. A cluster's sub-navigation keeps each member's icon.

## Choose a navigation position

The panel's `TopNavigation` puts the links and the group menus in the topbar, beside the brand. `WithoutNavigation` removes the sidebar; `WithoutTopbar` keeps the sidebar and puts the user menu and the bell at its foot, and the breadcrumbs move above the content.

The boot refuses each pair that removes a place the other needs:

```text
halogen: the admin panel: it has TopNavigation and WithoutTopbar, but the top navigation shows in the topbar
halogen: the admin panel: it has TopNavigation and WithoutNavigation: drop one of them
halogen: the admin panel: it has WithoutNavigation and WithoutTopbar, which leave its user menu no place: keep one of the sidebar and the topbar
```

[Content widths and layout](layout.md) covers the width at which the sidebar collapses.

## Build the navigation for each user

Use `NavigationFunc` when an audience needs a different grouping:

::include[../../../go/examples/shop/docs/panels/navigation/peruser/panel.go#panels/navigation/6]{meta='title="admin/panel.go"'}

`Items` adds links without a group and `Group` adds a group with its items; a group added twice keeps its first place and settings, and takes from the second those that the first leaves unset. Typed items keep their policies, and a cluster joins as `navigation.NewClusterItem(store)`. An item that names a resource or a page that the panel doesn't register, or that takes another type of user, fails the request that builds the navigation, with the message that the boot would give. A guest gets the panel's own navigation, since the function takes a member.

Leaving Categories out of the staff's navigation doesn't forbid its URL. Enforce that restriction in the categories' policy, `ViewAny`, when the staff must not open it.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Reference: [Diagnose a failed boot](../reference/boot-errors.md)
- Testing: [Test authorization](../testing/authorization.md)
