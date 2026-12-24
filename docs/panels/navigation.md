---
title: Navigation
description: Arrange the sidebar in groups and clusters, add your own links and counts, and customize the user menu.
type: how-to
related:
  - panels/appearance
  - panels/command-palette
  - resources/labels-and-urls
  - users/profile
filament: Navigation
api:
  rust: halogen::NavigationItem
  go: halogenhq.dev/halogen/navigation.Item
---

## Introduction

By default, every :rust[resource, page and dashboard]:go[resource, page and dashboard]:php[resource and page] you register gets an item in the sidebar. You don't need to write the menu yourself. :rust[A [nested resource](../resources/nested-resources.md) is the exception, because users reach it from its parent record.]:go[A [nested resource](../resources/nested-resources.md) is the exception, because users reach it from its parent record.] Users only see the items they may open, because Halogen asks each page's policy first.

As the menu grows, you may put related items in groups. Name the groups on the panel using the :rust[`navigation_groups`]:go[`NavigationGroups`]:php[`navigationGroups`] method:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/groups/panel.go#panels/navigation/1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Groups/AdminPanelProvider.php#panels/navigation/1]{meta='title="app/Providers/AdminPanelProvider.php"'}

A resource joins a group with its own :rust[`navigation_group`]:go[`NavigationGroup`]:php[`navigationGroup`] option. This page starts with the groups, then shows how to add links, counts and nested items.

## Grouping items [#declare-navigation-groups]

Items without a group come first in the sidebar. The groups follow in the order you name them. A group that you didn't name on the panel, but that an item uses, comes last.

:::rust
The groups in this example are an enum, so a misspelt group doesn't compile. You may also use plain text. To add one group at a time, use `navigation_group`.
:::

An :rust[`icon`]:go[`Icon`]:php[`icon`] represents the group when the sidebar is collapsed. When the sidebar is open, you see the icon of each item instead.

### Folding a group

The :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`] method lets users fold a group away, and their browser remembers it. If a group is rarely used, you may fold it from the start using :rust[`collapsed`]:go[`Collapsed`]:php[`collapsed`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/collapsed-group]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/options/panel.go#panels/navigation/collapsed-group]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/collapsed-group]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Arranging the items

Each resource decides how its own item looks and where it goes. You may set these options on the resource:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/4]{meta='title="src/admin/resources/categories.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/parent/categories.go#panels/navigation/4]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Items/CategoryResource.php#panels/navigation/4]{meta='title="app/Admin/CategoryResource.php"'}

- :rust[`navigation_label`]:go[`NavigationLabel`]:php[`navigationLabel`] changes the text, which is otherwise the plural name of the resource.
- :rust[`navigation_icon`]:go[`NavigationIcon`]:php[`navigationIcon`] sets the icon, and :rust[`navigation_active_icon`]:go[`NavigationActiveIcon`]:php[`navigationActiveIcon`] sets another one for when the page is open.
- :rust[`navigation_group`]:go[`NavigationGroup`]:php[`navigationGroup`] puts the item in a group.
- :rust[`navigation_sort`]:go[`NavigationSort`]:php[`navigationSort`] sets its place in the group. Lower numbers come first, and items without a number come last.

:rust[A page has the same options.]:go[A page has the same options, except `NavigationActiveIcon` and `NavigationParentItem`. To set those, [replace the page's item](#changing-an-existing-item).]:php[A page has the same options.] If you don't want an item at all, :rust[use `navigation = false`]:go[use `WithoutNavigation`]:php[return `false` from `hasNavigation`]. The page stays available to anyone who has its link and may open it.

### Showing a count

You may show a number beside an item, such as how many orders wait for payment. Return a badge from :rust[`navigation_badge`]:go[`NavigationBadgeFunc`]:php[the `navigationBadge` method of the `HasNavigationBadge` interface], or :rust[`None`]:go[`nil`]:php[`null`] to show nothing:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/3]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/badge/orders.go#panels/navigation/3]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Badge/OrderResource.php#panels/navigation/3]{meta='title="app/Admin/OrderResource.php"'}

Start the query from the resource's own scope, so that users only count the records they may see. The count loads after the page, so a slow query doesn't delay it. When the sidebar is collapsed, a dot takes the place of the number.

:::rust
A badge is in the primary color unless you call `color`. The text in `tooltip` appears when the user points at it.
:::

:::go
A badge has a `Label`, a `Color` and a `Tooltip`, which appears when the user points at it.
:::

:::php
A badge has a label, a color and a tooltip, which appears when the user points at it. The badge is in the primary color unless you pass another.
:::

### Placing an item under another

If a resource belongs to another one, you may show it below that item using :rust[`navigation_parent_item`]:go[`NavigationParentItem`]:php[`navigationParentItem`]. The first example in this section does this, so **Categories** appears under **Products**.

Both items must be in the same group, and there is only one level: a child can't have children. If a user may open the child but not its parent, the child takes the parent's place.

## Adding your own links

You may add any link to the sidebar using the :rust[`navigation_item`]:go[`NavigationItems`]:php[`navigationItems`] method. In this example, one link opens the form that creates an order, and the other opens the store itself:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/items/panel.go#panels/navigation/2]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Links/AdminPanelProvider.php#panels/navigation/2]{meta='title="app/Providers/AdminPanelProvider.php"'}

Use :rust[`url`]:go[`URL`]:php[`url`] for a fixed address, and :rust[`url_with`]:go[`URLFunc`]:php[`urlUsing`] for one that depends on the user or on a page of the panel. :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`] keeps the panel open.

If only some users should see the link, pass a rule to :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. This only hides the link. The page behind it needs a rule of its own.

To place the link, use :rust[`group`]:go[`Group`]:php[`group`] for its group, :rust[`sort`]:go[`Sort`]:php[`sort`] for its position in the group and :rust[`parent_item`]:go[`ParentItem`]:php[`parentItem`] to show it below another item. A link may also have a count, using :rust[`badge_with`]:go[`BadgeFunc`]:php[`badgeUsing`], and an :rust[`active_icon`]:go[`ActiveIcon`]:php[`activeIcon`].

### Changing an existing item

Sometimes you want to change the item of a resource for one panel only. You may replace it with an item made from the resource:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/parentitem/panel.go#panels/navigation/5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Replaced/AdminPanelProvider.php#panels/navigation/5]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may do the same for a page with :rust[`NavigationItem::page`]:go[`navigation.NewPageItem`]:php[`NavigationItem::for`], or for a cluster with :rust[`NavigationItem::cluster`]:go[`navigation.NewClusterItem`]:php[the same method]. The resource or page must be registered on the panel, and may have only one such item.

Your item keeps the label, icon and place of the original unless you change them. The original access rule always applies, and :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`] may only hide the item from more users.

:::rust
`NavigationItem::activity` does this for the [activity log](../resources/activity-log.md).
:::

## Building the menu for each user

If admins and staff need different menus, you may build the whole menu yourself using :rust[`navigation_with`]:go[`NavigationFunc`]:php[`navigationUsing`]. Your function receives the user:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/peruser/panel.go#panels/navigation/6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/PerUser/AdminPanelProvider.php#panels/navigation/6]{meta='title="app/Providers/AdminPanelProvider.php"'}

Add items without a group using :rust[`items`]:go[`Items`]:php[`items`], and a group with its items using :rust[`group`]:go[`Group`]:php[`group`]. This replaces the automatic menu, so an item that you leave out doesn't appear. Policies still apply to the ones you add.

## Moving the menu [#layout]

### Showing the menu at the top

If your panel has few pages, you may show the menu in the top bar using :rust[`top_navigation`]:go[`TopNavigation`]:php[`topNavigation`]. Each group becomes a menu that opens:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/top-navigation]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/options/panel.go#panels/navigation/top-navigation]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/top-navigation]{meta='title="app/Providers/AdminPanelProvider.php"'}

On a small screen, the same items open from the side.

### Hiding the top bar

You may remove the top bar using :rust[`without_topbar`]:go[`WithoutTopbar`]:php[`withoutTopbar`]. The user menu and the notification bell then move to the bottom of the sidebar, and the breadcrumbs to the top of the page:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/without-topbar]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/options/panel.go#panels/navigation/without-topbar]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/without-topbar]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Hiding the menu

A panel with a single page may not need a menu. You may remove it using :rust[`without_navigation`]:go[`WithoutNavigation`]:php[`withoutNavigation`]. All pages keep their addresses:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/without-navigation]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/options/panel.go#panels/navigation/without-navigation]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/without-navigation]{meta='title="app/Providers/AdminPanelProvider.php"'}

You may use only one of these :rust[three]:go[three]:php[two] methods, since each of them needs what another removes. To change the width of the sidebar or how it folds, read the [appearance page](appearance.md#layout).

## Grouping pages in a cluster [#clusters]

A cluster puts several pages behind one item in the sidebar. The pages share a part of their address, and each shows a small menu that leads to the others. For example, products and categories may live together under **Catalog**:

::include[../../rust/examples/shop/src/admin/clusters/catalog.rs#panels/navigation/clusters-1]{meta='title="src/admin/clusters/catalog.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/catalog_cluster.go#panels/navigation/clusters-1]{meta='title="admin/catalog_cluster.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Cluster/CatalogCluster.php#panels/navigation/clusters-1]{meta='title="app/Admin/Clusters/CatalogCluster.php"'}

:::rust
The cluster's name and address come from the struct's name, so `CatalogCluster` gives **Catalog** at `catalog`. In the `cluster` attribute you may set `slug`, `title`, `navigation_label`, `navigation_icon`, `navigation_group`, `navigation_sort` and `breadcrumb`.
:::

:::go
A cluster has a title, which also gives its slug. You may set `Slug`, `NavigationLabel`, `NavigationIcon`, `NavigationGroup`, `NavigationSort` and `Breadcrumb`.
:::

:::php
The cluster's name and address come from the class's name, so `CatalogCluster` gives **Catalog** at `catalog`. You may override `slug`, `title`, `navigationLabel`, `navigationIcon`, `navigationGroup`, `navigationSort` and `breadcrumb`. The `php artisan make:halogen-cluster Catalog` command writes such a class.
:::

Then tell each resource which cluster it belongs to, using :rust[`cluster`]:go[`Cluster`]:php[`cluster`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-2]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/products.go#panels/navigation/clusters-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Cluster/ProductResource.php#panels/navigation/clusters-2]{meta='title="app/Admin/ProductResource.php"'}

Products are then at `/admin/catalog/products`. You don't register the cluster itself, because it appears with its first member. The members are in the order of their :rust[`navigation_sort`]:go[`NavigationSort`]:php[`navigationSort`]. When someone opens `/admin/catalog`, they go to the first page they may see. If there is none, they get a `403` response.

A member can't have a group, a parent item or an active icon, since its item isn't in the sidebar. :rust[A resource nested under another one can't join a cluster.]:go[A resource nested under another one can't join a cluster.]

### Adding a page to a cluster

:::rust
A [settings page](custom-pages.md) joins with `cluster` in its attribute. A page you draw yourself names the cluster in its `CLUSTER` constant:
:::

:::go
A [page](custom-pages.md) or a dashboard joins with its `Cluster` method as well:
:::

:::php
A [page](custom-pages.md) joins with its `cluster` method as well:
:::

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-3]{meta='title="src/admin/pages/stock_count.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/admin/stock_count.go#panels/navigation/clusters-3]{meta='title="admin/stock_count.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Cluster/StockCountPage.php#panels/navigation/clusters-3]{meta='title="app/Admin/Pages/StockCountPage.php"'}

:rust[The home dashboard can't join, because its address is the panel's own.]:go[The home dashboard can't join, because its address is the panel's own.]

### Letting the application choose

If you write a [plugin](../plugins/build-a-plugin.md), you don't know which cluster the application has. You may let it choose. :rust[Keep a `Placement` on the plugin, and pass it to what you register using `placement`:]:go[Keep a `halogen.Placement` on the plugin, and pass it to what you register using the `Placement` method:]:php[Keep the cluster on the plugin:]

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-4]{meta='title="src/admin/plugins/low_stock.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/plugins/low_stock.go#panels/navigation/clusters-4]{meta='title="admin/plugins/low_stock.go"'}

::include[../../php/examples/shop/docs/app/Plugins/LowStock/LowStock.php#panels/navigation/clusters-4]{meta='title="app/Admin/Plugins/LowStock.php"'}

:::php
What the plugin registers may take the plugin in its constructor, and return the cluster:
:::

::include[../../php/examples/shop/docs/app/Plugins/LowStock/LowStockDashboard.php#panels/navigation/clusters-4]{meta='title="app/Admin/Plugins/LowStockDashboard.php"'}

The application then names its cluster when it adds the plugin:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/plugin-cluster]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/placed/panel.go#panels/navigation/plugin-cluster]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/plugin-cluster]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Placing the cluster's menu

The menu of a cluster is beside the content, at the start. You may move it to the other side, or show it as tabs above the content, using :rust[`sub_navigation_position`]:go[`SubNavigationPosition`]:php[`subNavigationPosition`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-5]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/subnav/panel.go#panels/navigation/clusters-5]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/clusters-5]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Showing a count on a cluster

A cluster has no count of its own. To add one, replace its item in the sidebar. Its members keep their own counts:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/clusters-6]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/clusters/counts/panel.go#panels/navigation/clusters-6]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Counts/AdminPanelProvider.php#panels/navigation/clusters-6]{meta='title="app/Providers/AdminPanelProvider.php"'}

## Breadcrumbs

Above its title, a page shows where the user is. For example, the edit page of an order shows **Orders**, then the order, then **Edit**. In a cluster, the name of the cluster comes first.

To change the cluster's part, use :rust[`breadcrumb`]:go[`Breadcrumb`]:php[`breadcrumb`] on the cluster. To change how a record is named, read [naming individual records](../resources/labels-and-urls.md#name-individual-records). 

:::rust
You may also change the last part of a resource's page, using `page_heading` or `record_heading`. The [same page](../resources/labels-and-urls.md#changing-page-headings) shows how.
:::

:::go
You may also change the last part of a resource's page, using `PageHeadingFunc` or `RecordHeadingFunc`. The [same page](../resources/labels-and-urls.md#changing-page-headings) shows how.
:::

If you don't want breadcrumbs, you may remove them from every page using :rust[`without_breadcrumbs`]:go[`WithoutBreadcrumbs`]:php[`withoutBreadcrumbs`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/breadcrumbs-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/breadcrumbs/admin/panel.go#panels/navigation/breadcrumbs-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/breadcrumbs-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

## The user menu [#user-menu]

The user menu opens from the user's picture. :rust[It holds a link to the [profile page](../users/profile.md) if there is one, the choice between light and dark, the languages and the logout button.]:go[It holds a link to the [profile page](../users/profile.md) if there is one, the choice between light and dark, the languages and the logout button.]:php[It holds a link to the [profile page](../users/profile.md) if there is one, the choice between light and dark, and the logout button.]

You may add links and actions to it using :rust[`user_menu_items`]:go[`UserMenuItems`]:php[`userMenuItems`]. The items of each call form a group of their own:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-1]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/user-menu/admin/panel.go#panels/navigation/user-menu-1]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/UserMenu/AdminPanelProvider.php#panels/navigation/user-menu-1]{meta='title="app/Providers/AdminPanelProvider.php"'}

::include[../../php/examples/shop/docs/app/Navigation/UserMenu/CancelUnpaidOrders.php#panels/navigation/user-menu-1]{meta='title="app/Admin/Actions/CancelUnpaidOrders.php"'}

A link has the same options as one in the sidebar: :rust[`url`]:go[`URL`]:php[`url`], :rust[`open_url_in_new_tab`]:go[`OpenURLInNewTab`]:php[`openUrlInNewTab`], :rust[`icon`]:go[`Icon`]:php[`icon`] and :rust[`visible_for`]:go[`VisibleFor`]:php[`visibleFor`]. You may also give it a :rust[`color`]:go[`Color`]:php[`color`], such as red for something that can't be undone.

:::go
If the address depends on the user, use `URLFunc`.
:::

:::php
If the address depends on the user, use `urlUsing`.
:::

To add an [action](../actions/index.md) instead of a link, use :rust[`MenuItem::action`]:go[`navigation.NewActionMenuItem`]:php[`MenuItem::action`]. It takes its label from the action. An action runs on the server and may ask for confirmation first. Users who may not run it don't see it. Two actions in the menu can't have the same name.

### Offering languages

If your panel speaks more than one language, users may choose theirs from this menu:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-2]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/user-menu/admin/languages.go#panels/navigation/user-menu-2]{meta='title="admin/languages.go"'}

::include[../../php/examples/shop/docs/app/Languages/Snippets.php#panels/navigation/user-menu-2]{meta='title="app/Providers/AdminPanelProvider.php"'}

The [languages page](languages.md) explains how to translate the panel and save the choice.

### Changing the name and picture

:rust[By default, Halogen reads the user's `name`, or the field they log in with if there is no name. For the picture it reads `avatar_url`, and shows the user's initials if it is empty.]:go[By default, Halogen reads the user's `name`, or the field they log in with if there is no name. For the picture it reads `avatar_url`, and shows the user's initials if it is empty.]:php[By default, Halogen reads the user's `name`, or their `email` if there is no name, and shows their initials in place of a picture.] You may change both using :rust[`user_name_with`]:go[`UserNameFunc`]:php[`userNameUsing`] and :rust[`user_avatar_with`]:go[`UserAvatarFunc`]:php[`userAvatarUsing`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-3]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/user-menu/admin/identity.go#panels/navigation/user-menu-3]{meta='title="admin/identity.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/user-menu-3]{meta='title="app/Providers/AdminPanelProvider.php"'}

### Moving or removing the menu

You may move the menu from the top bar to the bottom of the sidebar using :rust[`user_menu_position`]:go[`UserMenuPosition`]:php[`userMenuPosition`]:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/user-menu-position]{meta='title="src/admin/mod.rs"'}

::include[../../go/examples/shop/docs/panels/navigation/options/panel.go#panels/navigation/user-menu-position]{meta='title="admin/panel.go"'}

::include[../../php/examples/shop/docs/app/Navigation/Snippets.php#panels/navigation/user-menu-position]{meta='title="app/Providers/AdminPanelProvider.php"'}

::::rust
To remove it, use `without_user_menu`:

::include[../../rust/examples/shop/docs/panels/src/navigation.rs#panels/navigation/without-user-menu]{meta='title="src/admin/mod.rs"'}

This also removes the theme, the languages and the logout button, so give your team another way to log out.
::::

::::go
To remove it, use `WithoutUserMenu`:

::include[../../go/examples/shop/docs/panels/navigation/options/panel.go#panels/navigation/without-user-menu]{meta='title="admin/panel.go"'}

This also removes the theme, the languages and the logout button, so give your team another way to log out.
::::

## Available methods

These methods belong to the panel:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Groups | `navigation_groups`, `navigation_group` | `NavigationGroups` | `navigationGroups` | Name the groups in their order. |
| Links | `navigation_item` | `NavigationItems` | `navigationItems` | Add a link or replace an item. |
| Whole menu | `navigation_with` | `NavigationFunc` | `navigationUsing` | Build the menu for each user. |
| Position | `top_navigation`, `without_navigation`, `without_topbar` | `TopNavigation`, `WithoutNavigation`, `WithoutTopbar` | `topNavigation`, `withoutNavigation`, `withoutTopbar` | Move the menu to the top, or hide the menu or the top bar. |
| Cluster menu | `sub_navigation_position` | `SubNavigationPosition` | `subNavigationPosition` | Place it at the start, at the end or as tabs. |
| Breadcrumbs | `without_breadcrumbs` | `WithoutBreadcrumbs` | `withoutBreadcrumbs` | Remove them from every page. |
| User menu | `user_menu_items`, `user_menu_position`, `without_user_menu` | `UserMenuItems`, `UserMenuPosition`, `WithoutUserMenu` | `userMenuItems`, `userMenuPosition` | Add items, move the menu or remove it. |
| Identity | `user_name_with`, `user_avatar_with` | `UserNameFunc`, `UserAvatarFunc` | `userNameUsing`, `userAvatarUsing` | Choose the user's name and picture. |

These belong to groups, items and menu links:

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Group | `icon`, `collapsible`, `collapsed` | `Icon`, `Collapsible`, `Collapsed` | `icon`, `collapsible`, `collapsed` | Set its icon and let it fold. |
| Item | `NavigationItem::new`, `resource`, `page`, `cluster`, `activity` | `NewItem`, `NewResourceItem`, `NewPageItem`, `NewClusterItem` | `NavigationItem::make`, `NavigationItem::for` | Make a link, or start from something you registered. |
| Address | `url`, `url_with`, `open_url_in_new_tab` | `URL`, `URLFunc`, `OpenURLInNewTab` | `url`, `urlUsing`, `openUrlInNewTab` | Set where the link leads. |
| Place | `group`, `sort`, `parent_item` | `Group`, `Sort`, `ParentItem` | `group`, `sort`, `parentItem` | Place the item in the menu. |
| Icons | `icon`, `active_icon` | `Icon`, `ActiveIcon` | `icon`, `activeIcon` | Set the icon, and the one for the open page. |
| Access | `visible_for` | `VisibleFor` | `visibleFor` | Show the link to some users. |
| Count | `badge_with` | `BadgeFunc` | `badgeUsing` | Show a badge beside the item. |
| User menu link | `MenuItem::new`, `MenuItem::action`, `color` | `NewMenuItem`, `NewActionMenuItem`, `Color` | `MenuItem::make`, `MenuItem::action`, `color` | Add a link or an action to the user menu. |
| Plugin's place | `Placement`, `placement` | `Placement` | | Let the application choose the cluster or group of a plugin's pages. |
| Your own menu | `items`, `group` | `Items`, `Group` | `items`, `group` | Add items and groups when you build the whole menu. |
