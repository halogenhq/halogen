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

Give staff a direct route to Orders and let admins browse grouped sales and catalog links. Start with a [panel](index.md) that registers the destinations, and keep its renderer when you apply the navigation options in each `Panel()` below.

## Declare navigation groups

Name each group by its label, which a resource's `NavigationGroup` and a page's name the same way. Shop keeps the labels in constants of its `admin` package, `sales` and `catalog`, so the panel and its resources can't spell them apart. Register Sales before Catalog, and let users fold Catalog.

::include[../../../go/examples/shop/docs/panels/navigation/groups/panel.go#panels/navigation/1]{meta='title="admin/panel.go"'}

A group's name is a label: words such as `"Catalog"`, or a label of one of your [catalogs](languages.md#label-your-own-fields-from-a-catalog). An item joins the group whose label has the same key, a catalog's key or the words themselves, so it finds its group in every language.

Ungrouped items, the home dashboard among them, come first. The declared groups follow in order, then the groups that only their items name. Inside a group, items with a `NavigationSort` come first, lowest first. Ties and unsorted items keep the panel's order: its resources, then its dashboards, schema pages, custom pages and clusters as it registered them, each cluster where its first member came, then its links.

A resource's `ViewAny` or a page's policy decides whether its link shows, and an empty group disappears. A resource's, a page's or a dashboard's `WithoutNavigation` leaves out its link, and its routes stay open. Account and tenant pages have menus of their own.

A resource sets its item with `NavigationLabel`, `NavigationIcon`, `NavigationActiveIcon`, `NavigationGroup`, `NavigationSort` and `NavigationParentItem`, as [its labels](../resources/labels-and-urls.md#arrange-navigation) describe. A schema page, a custom page and a dashboard take `NavigationLabel`, `NavigationIcon`, `NavigationGroup` and `NavigationSort` on their registration, and an item of the panel nests them with its `ParentItem`.

The expanded sidebar shows each group's label, and each top-level item shows its own icon or a document icon. A group's `Icon` gives the collapsed rail one shape for the group, which opens a menu of its items. `Collapsible` lets users fold a group and `Collapsed` starts it folded, and the browser remembers the choice until logout.

A plugin's resource or page is a value that the plugin configures before it adds it. A setter of the plugin takes the group and passes it on to the value's `NavigationGroup`, `NavigationLabel` and `NavigationSort`.

## Add application links

Add links with `navigation.NewItem` and the panel's `NavigationItems`.

::include[../../../go/examples/shop/docs/panels/navigation/items/panel.go#panels/navigation/2]{meta='title="admin/panel.go"'}

| Method | Takes | Purpose |
|---|---|---|
| `URL` | `string` | Keep the address as written |
| `URLFunc` | `func(ctx context.Context, user *U) (string, error)` | Resolve a destination for the request or the user |
| `OpenURLInNewTab` | Nothing | Open another tab |
| `Icon`, `ActiveIcon` | `schema.Icon` | Choose the usual and active shapes |
| `Group` | Words or an `i18n.Label` | Place the item |
| `Sort` | `int` | Order it within the group |
| `VisibleFor` | `func() auth.Ability[U]` | Check visibility |
| `BadgeFunc` | `func(ctx context.Context, user *U) (*schema.NavigationBadge, error)` | Show a badge that loads after the page |
| `ParentItem` | A resource or page of the panel | Nest the link |

`navigation.NewItem` takes the item's label as words or a catalog's label, which reads in the request's locale each time the navigation is built. A literal URL stays as written. Give a panel destination a `URLFunc` that builds its URL from the resource, such as `orders.CreateURL(ctx)`, so its URL follows the panel's path, a cluster and a tenant. Visibility governs the item, and the destination checks access on its own. The boot refuses an item without a label, an item that leads nowhere, and a resource's or a page's item with a URL of its own.

`U` is the type of the panel's users. An item learns it from its functions, so write them all over the panel's. The boot refuses an item whose functions take another type, here and in the [user menu](user-menu.md) and the tenant menu:

```text
halogen: the admin panel's Docs navigation item takes the user type models.Customer, not the panel's, models.User: write its functions over *models.User
```

To replace an automatic item, add `navigation.NewResourceItem`, `NewPageItem` or `NewClusterItem` with the registered resource, page or [cluster](clusters.md#show-counts-in-the-cluster). The item takes the destination's settings until you override them. A destination that the panel doesn't register fails the boot:

```text
halogen: a navigation item names the categories resource, which the panel doesn't register: add it to the panel
```

## Show a count beside an item

Compute a badge in the resource's `NavigationBadgeFunc`, counting through the resource's `ScopedQuery`.

::include[../../../go/examples/shop/docs/panels/navigation/badge/orders.go#panels/navigation/3]{meta='title="admin/orders.go"'}

The query follows the list's tenant and resource scopes, as the list does. A `schema.NavigationBadge` without a `Color` is `primary`, and a `Tooltip` says what the number counts. On the collapsed rail, a dot stands for the count.

Badges load after the page, so a slow count never holds it up, and guests receive none. An item's `BadgeFunc` replaces its destination's badge and runs only for the users who see the item. A cluster's members show their badges in its sub-navigation. With [broadcasting](../realtime/live-data.md), the writes of the resource's records, from any browser or job, and the events that its list follows refresh the counts.

## Nest an item under another

Name the parent of a resource's item with `NavigationParentItem`, which takes the parent's resource value. Categories show under Products in the Catalog group.

::include[../../../go/examples/shop/docs/panels/navigation/parent/categories.go#panels/navigation/4]{meta='title="admin/categories.go"'}

Pass the value that the panel registers, `products` in `Resources(products, Categories(products))`, since the parent is matched by that value.

To choose the parent in one panel alone, the panel's item for the resource sets its own parent.

::include[../../../go/examples/shop/docs/panels/navigation/parentitem/panel.go#panels/navigation/5]{meta='title="admin/panel.go"'}

A child shares its parent's group and nests one level deep. When a user can't see the parent, the child shows directly in the group.

The [boot checks](../reference/boot-configuration.md#navigation-and-clusters) refuse a parent that the panel doesn't register, a parent in another group, a parent that is a child itself, an item that is its own parent and two items for one resource or page:

```text
halogen: the categories resource's item is under the products resource's, which is in another group: give both one NavigationGroup
```

## Mark the open page with another icon

`NavigationActiveIcon(schema.IconFolderOpen)` in the Categories declaration replaces the item's icon while one of the resource's pages is open. An item's `ActiveIcon` overrides it. A cluster's sub-navigation keeps each member's icon.

## Choose a navigation position

The panel's `TopNavigation` puts the links and group menus beside the brand, and `WithoutNavigation` removes the sidebar. With `WithoutTopbar`, the user menu and the bell move to the sidebar's footer, and the breadcrumbs move above the content.

Choose one of these calls: each pair fails the boot.

```text
halogen: the admin panel: it has TopNavigation and WithoutTopbar, but the top navigation shows in the topbar
halogen: the admin panel: it has TopNavigation and WithoutNavigation: drop one of them
halogen: the admin panel: it has WithoutNavigation and WithoutTopbar, which leave its user menu no place: keep one of the sidebar and the topbar
```

[Layout](layout.md) covers the sidebar's widths and breakpoints.

## Build the navigation for each user

`NavigationFunc` builds the menu for each signed-in user, when an audience needs a different grouping.

::include[../../../go/examples/shop/docs/panels/navigation/peruser/panel.go#panels/navigation/6]{meta='title="admin/panel.go"'}

`Items` adds ungrouped links, and `Group` pairs a `navigation.Group` with its items. A group added twice keeps its first place and settings, and takes from the second those that the first leaves unset. `navigation.NewClusterItem(store)` places a cluster. Each typed item keeps its policy. An item that names an unregistered destination, or that takes another type of user, fails the request that builds the menu, with the message that the boot would give. Guests get the automatic navigation, since the function takes a member.

Staff can still open Categories by its URL. To keep them out of the list, change the categories policy's `ViewAny`.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- Reference: [Panel and integration boot errors](../reference/boot-configuration.md#navigation-and-clusters)
- Testing: [Test authorization](../testing/authorization.md)
