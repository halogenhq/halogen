---
title: Organize the navigation
description: Group, sort, badge and nest the panel's navigation items, add links, move the navigation to the top bar, and build it per user.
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
roadmap: [P50]
---

Arrange the resources, pages and links your users reach through panel navigation.

Before you start: register a [panel](index.md) and set each resource's [labels, URLs and navigation](../resources/labels-and-urls.md).

## Group the items

Declare ordered `NavigationGroup` values on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Icon, NavigationGroup, Panel};

use crate::admin::resources::{
    CategoryResource, CustomerResource, OrderResource, ProductResource,
};
use crate::models::User;
use crate::policies::AdminPolicy;

/// A group of the sidebar, which each resource joins by value.
#[derive(Clone, Copy, Debug, PartialEq, Eq, halogen::HasLabel)]
pub enum Department {
    Sales,
    Catalog,
}

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .navigation_groups([
            NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
            NavigationGroup::new(Department::Catalog)
                .icon(Icon::Store)
                .collapsible(),
        ])
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
}
# fn main() {}
```

Resources and schema pages join a group through the macro's `navigation_group`; custom pages use `NAVIGATION_GROUP`. Group values implement `HasLabel`, so names are typed rather than strings. Navigation starts in the sidebar; [move it to the top bar](#move-the-navigation-to-the-top-bar) when the panel needs a horizontal layout.

Ungrouped items lead the navigation, including the home dashboard. Declared groups follow in order; groups used by items but omitted from `navigation_groups` come last. Empty groups disappear after authorization.

An icon group shows its icon beside the heading and suppresses individual item icons. In the collapsed sidebar it becomes a menu. `collapsible()` enables folding; `collapsed()` also starts folded. Browser storage remembers each user's folded groups until logout.

## Sort the items

Set `navigation_sort` to order items within a group, lowest first. Unsorted items follow in registration order. For Shop's Catalog, use 1 for Products and 2 for Categories.

`navigation = false` hides a resource or schema page item; custom pages use `SHOULD_REGISTER_NAVIGATION = false`. Their routes and policies still apply. Profile and tenant pages are reached through their menus rather than ordinary navigation. [Customize the user menu](user-menu.md) covers account links.

## Add a link

Use `navigation_item` for a typed resource URL or an external destination:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Icon, NavigationItem, Panel, ResourcePage};

use crate::admin::Department;
use crate::admin::resources::OrderResource;
use crate::models::{OrderPolicy, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<OrderResource>()
        .navigation_item(
            NavigationItem::new("New order")
                .url_using(|_user: &User| OrderResource::url(ResourcePage::Create))
                .icon(Icon::CirclePlus)
                .group(Department::Sales)
                .sort(0)
                .visible_to(OrderPolicy::create),
        )
        .navigation_item(
            NavigationItem::new("Storefront")
                .url("https://shop.example.com")
                .open_url_in_new_tab()
                .icon(Icon::ExternalLink),
        )
}
# fn main() {}
```

| Method | Takes | Purpose |
|---|---|---|
| `url` | `impl Into<Cow<'static, str>>` | Fixed destination |
| `url_using` | `Fn(&User) -> laravel::Result<String>` | Per-user typed destination |
| `open_url_in_new_tab` | No argument | Open another tab |
| `icon`, `active_icon` | `Icon` | Normal and current-page icons |
| `group` | Typed group value | Group membership |
| `sort` | `i32` | Order within the group |
| `visible` | Policy method without a record | Visibility |
| `badge` | `Fn(User) -> impl Future<Output = laravel::Result<Option<Badge>>>` | Deferred badge |
| `parent_item::<T>()` | Resource or page type | Parent navigation item |

Fixed URLs don't acquire a panel path or tenant segment. Use `url_using` and a typed URL for panel destinations. Guests can't resolve a user-dependent URL and don't see those links. Missing destinations fail boot with "a navigation item has no URL".

Resources and pages retain their policies when shown in navigation. A custom link's visibility rule controls its item; the destination must enforce its own access.

## Show a count beside an item

Return an optional `Badge` from a resource's `navigation_badge`:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::{Badge, Color, Icon};
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    navigation_icon = Icon::ShoppingCart,
    navigation_group = Department::Sales,
    navigation_sort = 1,
    record_title_attribute = Order::number
)]
impl OrderResource {
#     fn form(form: Form<Order>) -> Form<Order> {
#         form.components((TextInput::new(Order::number).required(),))
#     }
#
#     fn table(table: Table<Order>) -> Table<Order> {
#         table.columns((TextColumn::new(Order::number),))
#     }
#
    async fn navigation_badge(user: &User) -> laravel::Result<Option<Badge>> {
        let pending = OrderResource::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Pending))
            .count()
            .await?;
        Ok((pending > 0).then(|| {
            Badge::new(pending)
                .color(Color::Warning)
                .tooltip("Pending orders")
        }))
    }
}
# fn main() {}
```

The scoped query counts only pending orders the user may reach, within the current tenant. Schema pages accept the same function. Custom pages return an optional badge future; links use `badge`.

Badges load after the page. `Badge::color` uses a [semantic color](colors.md), defaulting to `Primary`; `tooltip` explains the count both visually and to screen readers. The icon rail reduces badges to dots. Guests receive no badges. With [broadcasting](../realtime-and-collaboration/live-data.md), resource changes reload their navigation badges.

## Nest an item under another

Replace a resource's generated navigation item with a typed item naming its parent:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{NavigationItem, Panel};

use crate::admin::resources::{CategoryResource, ProductResource};
use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
        .navigation_item(
            NavigationItem::resource::<CategoryResource>()
                .parent_item::<ProductResource>(),
        )
}
# fn main() {}
```

`NavigationItem::resource::<T>()` and `NavigationItem::page::<T>()` retain the registered resource or page's label, icon, group, sort, badge and authorization unless an option overrides them. Page items can also name dashboards.

Resource and schema page macros accept `navigation_parent_item` and `navigation_active_icon`:

```rust,ignore {title="src/admin/resources/categories.rs"}
#[halogen::resource(
    model = Category,
    policy = CategoryPolicy,
    simple,
    navigation_group = Department::Catalog,
    navigation_parent_item = ProductResource,
    navigation_icon = Icon::FolderTree,
    navigation_active_icon = Icon::FolderOpen,
    record_title_attribute = Category::name
)]
impl CategoryResource {
    // …
}
```

Children are always visible below their parent, indented one level. They must share its group. If authorization hides the parent, the child keeps its own place in the group. In the collapsed rail, the parent is current while a child is open; group menus list children after their parent.

The boot check rejects an unregistered parent, a parent in another group, a parent that is itself a child, self-parenting and duplicate items for one type. Duplicate items report "two navigation items name `CategoryResource`: keep one".

## Move the navigation to the top bar

`top_navigation()` places ungrouped links after the brand, followed by group menus. The current group's button is marked active. Below the sidebar breakpoint, a toggle opens the same navigation over the page. Breadcrumbs move above the content.

`without_navigation()` removes the sidebar and keeps the brand, breadcrumbs, bell and user menu in the top bar. `without_topbar()` keeps the sidebar, moves breadcrumbs above content and places the user menu and bell at the sidebar's foot.

These options are mutually exclusive in pairs. Boot fails for `top_navigation` with `without_topbar`, `top_navigation` with `without_navigation`, or `without_navigation` with `without_topbar`: each combination removes a place required by the chosen layout.

[Set the layout](layout.md#set-how-the-sidebar-collapses) configures sidebar dimensions and its overlay breakpoint.

## Build the navigation for each user

Use `navigation_using` to replace automatic navigation with a per-user builder:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Icon, NavigationGroup, NavigationItem, Panel};

use crate::admin::Department;
use crate::admin::dashboard::ShopDashboard;
use crate::admin::resources::{
    CategoryResource, CustomerResource, OrderResource, ProductResource,
};
use crate::models::{Role, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .dashboard::<ShopDashboard>()
        .resource::<OrderResource>()
        .resource::<CustomerResource>()
        .resource::<ProductResource>()
        .resource::<CategoryResource>()
        .navigation_using(|builder, user: &User| {
            let builder = builder.items([NavigationItem::page::<ShopDashboard>()]);
            match user.role {
                Role::Admin => builder
                    .group(
                        NavigationGroup::new(Department::Sales).icon(Icon::ShoppingCart),
                        [
                            NavigationItem::resource::<OrderResource>(),
                            NavigationItem::resource::<CustomerResource>(),
                        ],
                    )
                    .group(
                        NavigationGroup::new(Department::Catalog).icon(Icon::Store),
                        [
                            NavigationItem::resource::<ProductResource>(),
                            NavigationItem::resource::<CategoryResource>(),
                        ],
                    ),
                Role::Staff => builder.items([
                    NavigationItem::resource::<OrderResource>(),
                    NavigationItem::resource::<CustomerResource>(),
                    NavigationItem::resource::<ProductResource>(),
                ]),
            }
        })
}
# fn main() {}
```

`items` adds ungrouped items; `group` adds grouped items. The closure controls order and inclusion, while typed items retain their policies and `visible` rules. Naming an unregistered type fails the request that builds navigation.

The browser preserves this navigation between page visits. Guests use automatic navigation because the closure requires a user. Omitting a destination doesn't revoke access: staff can still open Categories directly because `CategoryPolicy::view_any` allows it.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- How-to: [Set the layout](layout.md)
- How-to: [Command palette and keyboard shortcuts](command-palette.md)
- Reference: [`NavigationItem` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.NavigationItem.html)
