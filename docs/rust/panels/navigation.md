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

Give staff a direct route to Orders and let admins browse grouped sales and catalog links. Start with a [panel](index.md) that registers the destinations. Keep its renderer when applying the navigation options in each `panel()` below.

## Declare navigation groups

Define `Department` with `halogen::HasLabel` so resources and pages can share group names. Register Sales before Catalog and let users fold Catalog.

::include[../../../rust/examples/shop/src/docs/panels/navigation.rs#panels/navigation/1]{meta='title="src/admin/mod.rs"'}

Ungrouped items, including the home dashboard, come first. Declared groups follow in order, then groups that only their items name. Inside a group, items sort by `navigation_sort`, with registration order breaking ties.

A resource's `view_any` or a page's policy controls its link. Empty groups disappear. To omit a link while keeping its routes, set `navigation = false` on a resource or schema page. Custom pages and dashboards use `SHOULD_REGISTER_NAVIGATION = false`. Account and tenant pages have their own menus.

The expanded sidebar shows the group's label. Each top-level item has its own icon or a document icon. On the collapsed rail, the group icon opens a menu. Use `collapsible()` to allow folding and `collapsed()` to start folded. The browser remembers the choice until logout.

For plugin pages, set `navigation_group`, `navigation_label` and `navigation_sort` in `page_with` or `custom_page_with`. A [resource configuration](../resources/labels-and-urls.md#register-a-configured-resource) can supply the group, icon and sort.

## Add application links

Add two `NavigationItem` values. The order shortcut uses `OrderResource::url(ResourcePage::Create)` and checks `OrderPolicy::create`. **Storefront** opens a fixed address in another tab.

::include[../../../rust/examples/shop/src/docs/panels/navigation.rs#panels/navigation/2]{meta='title="src/admin/mod.rs"'}

| Method | Argument | Purpose |
|---|---|---|
| `url` | URL | Keep the address as written |
| `url_with` | `Fn(&User) -> laravel::Result<String>` | Resolve a destination for the user |
| `open_url_in_new_tab` | None | Open another tab |
| `icon`, `active_icon` | `Icon` | Choose the usual and active shapes |
| `group` | Typed group | Place the item |
| `sort` | `i32` | Order it within the group |
| `visible_for` | User ability | Check visibility |
| `badge_with` | Async callback taking `User` | Return `laravel::Result<Option<Badge>>` |
| `parent_item::<T>()` | Resource or page type | Nest the link |

Use a literal label or a [catalog key](languages.md#label-your-own-fields-from-a-catalog). A typed URL follows its panel, cluster and tenant. Guests can't see links that need a user callback. The destination checks access independently.

To replace an automatic item, use `NavigationItem::resource::<R>()`, `page::<P>()` or `cluster::<C>()`. The item inherits the destination's settings until you override them. A static item for an unregistered destination fails boot.

## Show a count beside an item

In `OrderResource`, keep the form and table bound to `Order::number`. Add an async `navigation_badge` that takes `&User` and counts pending orders through `OrderResource::scoped_query`.

::include[../../../rust/examples/shop/src/docs/panels/navigation.rs#panels/navigation/3]{meta='title="src/admin/resources/orders.rs"'}

The query respects the list's tenant and resource scopes. A zero count returns `None`. Otherwise the user sees the count in the warning color with a **Pending orders** tooltip. The default primary and gray treatments use muted text. On the rail, a dot replaces the count.

Badges load after the page. Guests receive none. A link's `badge_with` overrides its destination's badge and runs only for users who see the link. Cluster members display badges in their sub-navigation. With [broadcasting](../realtime/live-data.md#keep-navigation-counts-current), writes and events the list follows refresh the counts.

## Nest an item under another

Import `ProductResource` and use it as `navigation_parent_item` on the simple `CategoryResource`. Both resources belong to Catalog.

::include[../../../rust/examples/shop/src/docs/panels/navigation.rs#panels/navigation/4]{meta='title="src/admin/resources/categories.rs"'}

The child label lines up under Products without an icon. On the rail, Products stays active when Categories is open. Schema pages accept the same argument. For custom pages and dashboards, set `NAVIGATION_PARENT_ITEM` to `Some(NavigationParent::of::<ProductResource>())`.

To choose the parent for one panel, register both resources and override the Categories item with `parent_item::<ProductResource>()`.

::include[../../../rust/examples/shop/src/docs/panels/navigation.rs#panels/navigation/5]{meta='title="src/admin/mod.rs"'}

Children share their parent's group and can nest only one level. If a user can't see the parent, the child appears directly in the group.

The macros reject a parent alongside `cluster` or `navigation = false`. Boot rejects a missing parent, a parent in another group or cluster, a parent that's already a child, self-parenting and duplicate items for one type.

## Mark the open page with another icon

The Categories declaration sets `navigation_active_icon = Icon::FolderOpen`. You'll see the switch from `FolderTree` when Categories has its own icon, such as when you display it at the top level.

Schema pages accept the same argument. Custom pages and dashboards set `NAVIGATION_ACTIVE_ICON: Option<Icon>`. Override it on a link with `active_icon`. The macros reject active icons on cluster members.

## Choose a navigation position

Use `top_navigation()` for links and group menus beside the brand. Use `without_navigation()` to remove the sidebar. With `without_topbar()`, the user menu and bell move to the sidebar footer and breadcrumbs move above the content.

Choose only one of these calls. Each pair fails boot. See [layout](layout.md) for sidebar widths and breakpoints.

## Build the navigation for each user

Use `Panel::navigation_with` to build the menu for a signed-in user. Both roles get `ShopDashboard`. Admins get two groups. Staff get direct links to Orders, Customers and Products.

::include[../../../rust/examples/shop/src/docs/panels/navigation.rs#panels/navigation/6]{meta='title="src/admin/mod.rs"'}

`items` adds ungrouped links. `group` pairs a group with its items. Include a cluster with `NavigationItem::cluster::<CatalogCluster>()`. Each typed item retains its policy. An unregistered destination fails the request that builds this menu. Guests get the automatic navigation.

Staff can still visit Categories by URL. To restrict the list, change `CategoryPolicy::view_any`.

## See also

- **How-to** [Group resources in a cluster](clusters.md)
- **How-to** [Keep lists, records and widgets live](../realtime/live-data.md)
- **Explanation** [Policies and record scopes](../concepts/authorization.md)
- **Reference** [Panel and integration boot errors](../reference/boot-configuration.md#navigation-and-clusters)
- **Testing** [Test authorization](../testing/authorization.md)
