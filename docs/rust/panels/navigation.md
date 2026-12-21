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

Give staff a direct route to Orders and let admins browse grouped sales and catalog links. Start with a [panel](index.md) that registers the destinations, and keep its renderer when you apply the navigation options in each `panel()` below.

## Declare navigation groups

Define `Department` with `halogen::HasLabel`, so resources and pages share one set of group names. Register Sales before Catalog, and let users fold Catalog.

::include[../../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/1]{meta='title="src/admin/mod.rs"'}

A group's name is a label: a variant of an enum that derives `HasLabel`, words such as `"Catalog"`, or a [catalog key](languages.md#label-your-own-fields-from-a-catalog). An item joins the group whose label has the same key, a catalog's key or the words themselves, so it finds its group in every language.

Ungrouped items, the home dashboard among them, come first. The declared groups follow in order, then the groups that only their items name. Inside a group, items with a `navigation_sort` come first, lowest first. Ties and unsorted items keep the panel's order: its resources, then its pages and clusters as it registered them, each cluster where its first member came, then its links.

A resource's `view_any` or a page's policy decides whether its link shows, and an empty group disappears. A resource or a schema page leaves out its link with `navigation = false`, and its routes stay open. Account and tenant pages have menus of their own.

A resource and a schema page set their item with the arguments of their attribute. A custom page and a dashboard set the same item on their `PanelPage`, where every page of the panel declares it:

| On `PanelPage` | Holds |
|---|---|
| `fn title`, `fn navigation_label` | A `Label`, the page's title unless the item names another |
| `fn navigation_group` | `Option<Label>`, `None` unless set, as `Some(Department::Catalog.into())` |
| `NAVIGATION_ICON`, `NAVIGATION_ACTIVE_ICON` | The item's icons |
| `NAVIGATION_SORT` | Its position within the group |
| `NAVIGATION_PARENT_ITEM` | The item it nests under |
| `SHOULD_REGISTER_NAVIGATION` | Whether the page has an item |

The expanded sidebar shows each group's label, and each top-level item shows its own icon or a document icon. On the collapsed rail, a group's icon opens a menu of its items. `collapsible()` lets users fold a group and `collapsed()` starts it folded, and the browser remembers the choice until logout.

For a plugin's pages, set `navigation_group`, `navigation_label` and `navigation_sort` in `page_with` or `custom_page_with`. A [resource configuration](../resources/labels-and-urls.md#register-a-configured-resource) supplies a resource's group, icon and sort.

## Add application links

Add two `NavigationItem` values. The order shortcut opens `OrderResource::url(ResourcePage::Create)` and checks `OrderPolicy::create`. **Storefront** opens a fixed address in another tab.

::include[../../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/2]{meta='title="src/admin/mod.rs"'}

| Method | Argument | Purpose |
|---|---|---|
| `url` | URL | Keep the address as written |
| `url_with` | `Fn(&User) -> laravel::Result<String>` | Resolve a destination for the user |
| `open_url_in_new_tab` | None | Open another tab |
| `icon`, `active_icon` | `Icon` | Choose the usual and active shapes |
| `group` | `impl Into<Label>` | Place the item |
| `sort` | `i32` | Order it within the group |
| `visible_for` | User ability | Check visibility |
| `badge_with` | Async callback taking `User` | Return `laravel::Result<Option<Badge>>` |
| `parent_item::<T>()` | Resource or page type | Nest the link |

A typed URL follows its panel, cluster and tenant. Guests don't see a link that needs a user's callback, and the destination checks access on its own.

To replace an automatic item, add `NavigationItem::resource::<R>()`, `page::<P>()` or `cluster::<C>()`. The item takes the destination's settings until you override them. A static item for an unregistered destination fails the boot.

## Show a count beside an item

In `OrderResource`, keep the form and table bound to `Order::number`, and add an async `navigation_badge` that takes `&User` and counts the pending orders through `OrderResource::scoped_query`.

::include[../../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/3]{meta='title="src/admin/resources/orders.rs"'}

The query follows the list's tenant and resource scopes. A zero count returns `None`. Otherwise the user sees the count in the warning colour, with a **Pending orders** tooltip. The default primary and gray badges use muted text, and on the rail a dot stands for the count.

Badges load after the page, and guests receive none. A link's `badge_with` replaces its destination's badge and runs only for the users who see the link. A cluster's members show their badges in its sub-navigation. With [broadcasting](../realtime/live-data.md#keep-navigation-counts-current), the writes and events that the list follows refresh the counts.

## Nest an item under another

Import `ProductResource` and name it as the `navigation_parent_item` of the simple `CategoryResource`. Both resources belong to Catalog.

::include[../../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/4]{meta='title="src/admin/resources/categories.rs"'}

The child's label lines up under Products, without an icon. On the rail, Products stays active while Categories is open. A schema page takes the same argument, and a custom page or a dashboard sets `NAVIGATION_PARENT_ITEM` to `Some(NavigationParent::of::<ProductResource>())` on its `PanelPage`.

To choose the parent in one panel alone, register both resources and override the Categories item with `parent_item::<ProductResource>()`.

::include[../../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/5]{meta='title="src/admin/mod.rs"'}

A child shares its parent's group and nests one level deep. When a user can't see the parent, the child shows directly in the group.

The macros refuse a parent beside `cluster` or `navigation = false`. The boot check refuses a missing parent, a parent in another group or cluster, a parent that is a child itself, an item that is its own parent and two items for one type.

## Mark the open page with another icon

The Categories declaration sets `navigation_active_icon = Icon::FolderOpen`. The icon switches from `FolderTree` while Categories is open, where Categories shows its own icon, as at the top level.

A schema page takes the same argument, and a custom page or a dashboard sets `NAVIGATION_ACTIVE_ICON` on its `PanelPage`. A link overrides it with `active_icon`. The macros refuse an active icon on a cluster's member.

## Choose a navigation position

`top_navigation()` puts the links and group menus beside the brand, and `without_navigation()` removes the sidebar. With `without_topbar()`, the user menu and the bell move to the sidebar's footer, and the breadcrumbs move above the content.

Choose one of these calls: each pair fails the boot. [Layout](layout.md) covers the sidebar's widths and breakpoints.

## Build the navigation for each user

`Panel::navigation_with` builds the menu for each signed-in user. Both roles get `ShopDashboard`. Admins get two groups, and staff get direct links to Orders, Customers and Products.

::include[../../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/6]{meta='title="src/admin/mod.rs"'}

`items` adds ungrouped links, and `group` pairs a `NavigationGroup` with its items. `NavigationItem::cluster::<CatalogCluster>()` places a cluster. Each typed item keeps its policy. An unregistered destination fails the request that builds the menu, and guests get the automatic navigation.

Staff can still open Categories by its URL. To keep them out of the list, change `CategoryPolicy::view_any`.

## See also

- **How-to** [Group resources in a cluster](clusters.md)
- **How-to** [Keep lists, records and widgets live](../realtime/live-data.md)
- **Explanation** [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
- **Reference** [Panel and integration boot errors](../reference/boot-configuration.md#navigation-and-clusters)
- **Testing** [Test authorization](../testing/authorization.md)
