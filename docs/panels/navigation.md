---
title: Navigation
description: Arrange resources, pages and links in groups, clusters and the user menu.
type: how-to
related:
  - panels/branding
  - panels/command-palette
  - resources/labels-and-urls
  - users-and-access/profile
filament: Navigation
api:
  rust: halogen::NavigationItem
  go: halogenhq.dev/halogen/navigation.Item
---

Group destinations by the work people do, such as taking orders or managing the catalog.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/groups/panel.go#panels/navigation/1]{meta='title="admin/panel.go"'}

## Order groups and items [#declare-navigation-groups]

Ungrouped items lead. Declared groups follow in order, then groups named only by their items. Within each group, numbered items come first, lowest first.

| Option | Rust | Go | Does |
|---|---|---|---|
| Groups | `navigation_groups`, `navigation_group` | `NavigationGroups` | Sets order and group defaults. |
| Group controls | `icon`, `collapsible`, `collapsed` | `Icon`, `Collapsible`, `Collapsed` | Adds a symbol, allows folding or starts folded. |
| Links | `navigation_item` | `NavigationItems` | Adds a link or replaces a destination's item. |
| Destination | `url`, `url_with` | `URL`, `URLFunc` | Uses a fixed address or builds one per user. |
| Separate tab | `open_url_in_new_tab` | `OpenURLInNewTab` | Leaves the panel open. |
| Placement | `group`, `sort`, `parent_item` | `Group`, `Sort`, `ParentItem` | Places a link within a group. |
| Icons | `icon`, `active_icon` | `Icon`, `ActiveIcon` | Distinguishes the open destination. |
| Visibility | `visible_for` | `VisibleFor` | Checks an ability before showing the link. |
| Count | `badge_with` | `BadgeFunc` | Loads a badge after the page appears. |
| Per-user tree | `navigation_with` | `NavigationFunc` | Replaces automatic navigation. |
| Top bar | `top_navigation` | `TopNavigation` | Turns groups into menus on wide screens. |
| Hide navigation | `without_navigation` | `WithoutNavigation` | Leaves routes accessible. |
| Hide top bar | `without_topbar` | `WithoutTopbar` | Moves account controls to the sidebar. |

Choose at most one of the last three options. Use [layout settings](branding.md#layout) to control when the sidebar folds.

## Add a shortcut and a count

Check the create ability on the order shortcut. Its destination still checks access.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/items/panel.go#panels/navigation/2]{meta='title="admin/panel.go"'}

Count pending orders through the resource's scoped query. Return :rust[`None`]:go[`nil`] for zero.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/badge/orders.go#panels/navigation/3]{meta='title="admin/orders.go"'}

On a resource, use :rust[`navigation_label`, `navigation_icon`, `navigation_active_icon`, `navigation_group`, `navigation_sort` and `navigation_badge`]:go[`NavigationLabel`, `NavigationIcon`, `NavigationActiveIcon`, `NavigationGroup`, `NavigationSort` and `NavigationBadgeFunc`]. Hide its item with :rust[`navigation = false`]:go[`WithoutNavigation`].

## Nest an item under another

Use :rust[`navigation_parent_item`]:go[`NavigationParentItem`] on a resource or set the parent on a replacement item. The parent must belong to the same group and can't itself be a child. Register each destination once. A visible child moves into the group when its parent is hidden.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/parent/categories.go#panels/navigation/4]{meta='title="admin/categories.go"'}

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/parentitem/panel.go#panels/navigation/5]{meta='title="admin/panel.go"'}

Replace an automatic item with :rust[`NavigationItem::resource`, `page` or `cluster`]:go[`navigation.NewResourceItem`, `NewPageItem` or `NewClusterItem`]. Use :rust[`items` and `group`]:go[`Items` and `Group`] to place items in a custom tree.

To change the whole tree by role, build it from registered destinations. Their policies still apply.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/peruser/panel.go#panels/navigation/6]{meta='title="admin/panel.go"'}

## Clusters

Use a cluster for pages that share a URL prefix and their own navigation. Give it a title, slug and sidebar placement.

::include[../../rust/examples/shop/src/admin/clusters/catalog.rs#panels/navigation/clusters-1]{meta='title="src/admin/clusters/catalog.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/catalog_cluster.go#panels/navigation/clusters-1]{meta='title="admin/catalog_cluster.go"'}

Assign each member with :rust[`cluster`]:go[`Cluster`] and register it on the panel. The first member introduces the cluster. Opening `/admin/catalog` redirects to the first accessible member or returns `403`.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/products.go#panels/navigation/clusters-2]{meta='title="admin/products.go"'}

A custom page or dashboard can join with a nonempty slug. :rust[Set `CLUSTER` on its `PanelPage`.] Keep the home dashboard outside clusters.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-3]{meta='title="src/admin/pages/stock_count.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/stock_count.go#panels/navigation/clusters-3]{meta='title="admin/stock_count.go"'}

Set membership at registration when only one panel groups these pages together.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-4]{meta='title="src/placement.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/plugins/low_stock.go#panels/navigation/clusters-4]{meta='title="admin/plugins/low_stock.go"'}

Member links sort by navigation order. They can't have parent items or separate active icons. Set :rust[`sub_navigation_position`]:go[`SubNavigationPosition`] to place links at the start, at the end or above the content as tabs.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/subnav/panel.go#panels/navigation/clusters-5]{meta='title="admin/panel.go"'}

Give the cluster its own count. Each member keeps its badge beside its link.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/counts/panel.go#panels/navigation/clusters-6]{meta='title="admin/panel.go"'}

## Breadcrumbs

Edit shows the resource label, record title and operation. A cluster adds its title first. Override it with :rust[`breadcrumb`]:go[`Breadcrumb`]. Set the final crumb through :rust[`page_heading` or `record_heading`]:go[`PageHeadingFunc` or `RecordHeadingFunc`] in [page headings](../rust/resources/labels-and-urls.md#word-the-page-headings).

Without a top bar the trail moves above the content. To remove all trails, use :rust[`without_breadcrumbs`]:go[`WithoutBreadcrumbs`].

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/breadcrumbs-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/breadcrumbs/admin/panel.go#panels/navigation/breadcrumbs-1]{meta='title="admin/panel.go"'}

## User menu

Each :rust[`user_menu_items`]:go[`UserMenuItems`] call groups links and panel actions above theme choice and logout. Give actions distinct names and authorize each run. Use :rust[`color`]:go[`Color`] to distinguish a destructive action.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/user-menu/admin/panel.go#panels/navigation/user-menu-1]{meta='title="admin/panel.go"'}

Offer [language choices](languages.md) here.

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/user-menu/admin/languages.go#panels/navigation/user-menu-2]{meta='title="admin/languages.go"'}

Customize the displayed name and portrait with :rust[`user_name_with` and `user_avatar_with`]:go[`UserNameFunc` and `UserAvatarFunc`].

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/user-menu/admin/identity.go#panels/navigation/user-menu-3]{meta='title="admin/identity.go"'}

The profile leads the menu when registered. An absent portrait falls back to initials. Move the menu to the sidebar with :rust[`user_menu_position`]:go[`UserMenuPosition`]. Removing it with :rust[`without_user_menu`]:go[`WithoutUserMenu`] also removes its theme, language and logout controls. Provide another way to sign out.
