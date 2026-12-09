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

Arrange what the panel's users find in its navigation: the order of its resources and pages, the groups they fall into, the counts beside them, and links of your own.

Before you start: the navigation lists what the panel registers, as [Panels](index.md) describes, and each resource names its own place in it, as [Set labels, URLs and navigation](../resources/labels-and-urls.md) describes.

The navigation lists the places of the panel that the user may open: its dashboards, resources, schema pages, custom pages and clusters, and the links you add. Every item shows only to the users who may open what it leads to, so the navigation never offers a page that answers `403`. It sits in the sidebar unless you [move it to the top bar](#move-the-navigation-to-the-top-bar).

## Group the items

A group is a value of a type you own, usually an enum that derives `halogen::HasLabel`, so a misspelt group fails to compile instead of adding a stray heading. Shop has two departments. `navigation_groups` declares the groups in the order they show, each a `NavigationGroup`:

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

A resource joins a group with `#[halogen::resource(navigation_group = Department::Catalog)]`, a schema page with the same argument of `#[halogen::page]`, and a custom page with its `NAVIGATION_GROUP` constant.

- A group with an `icon` shows it beside its heading, and its items then go without theirs. In a sidebar narrowed to its icons, the group becomes one menu of its items.
- `collapsible()` lets the user fold the group under its heading, and `collapsed()` starts it folded. The browser remembers which groups each user folded, and forgets them at logout.
- The items without a group come first, under no heading. The panel's home dashboard is one of them, so the sidebar opens with it.
- A group that a resource names but `navigation_groups` leaves out comes after the declared ones, with no icon.
- A group with no item the user may see is left out.

## Sort the items

Within a group, the items with a `navigation_sort` come first, lowest first, and the rest follow in the order the panel registers them. Shop's Catalog lists Products before Categories with `navigation_sort = 1` and `navigation_sort = 2`.

`navigation = false` keeps a resource or a schema page out of the navigation, and `SHOULD_REGISTER_NAVIGATION = false` a custom page. Their URLs go on working and their policies still decide who opens them. The profile and a tenant's pages have no item, since the [user menu](user-menu.md) and the tenant menu link to them.

## Add a link

`navigation_item` adds an item that is neither a resource nor a page. Shop's staff open a new order from the sidebar, and the storefront in another tab:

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
                .visible(OrderPolicy::create),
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

| Method | Takes | Does |
|---|---|---|
| `url` | `impl Into<Cow<'static, str>>` | Where the item leads, the same for every user |
| `url_using` | `Fn(&User) -> laravel::Result<String>` | Where the item leads for each user, from a typed URL |
| `open_url_in_new_tab` | | Opens the URL in a new tab |
| `icon`, `active_icon` | `Icon` | The item's icon, and another while its page is open |
| `group` | your group type | The item's group |
| `sort` | `i32` | Its place in the group, lowest first |
| `visible` | a policy method without a record | Shows the item only to the users it allows |
| `badge` | `Fn(User) -> impl Future<Output = laravel::Result<Option<Badge>>>` | A count beside the item |
| `parent_item::<T>()` | a resource or page type | Nests the item under another |

A link written as a path, such as `url("/admin/orders/create")`, leads to that path whatever the panel's path or the request's tenant, so a link to one of the panel's own pages takes a typed URL through `url_using`. A guest has no user to work out a URL for, so a guest doesn't see an item with `url_using`. An item without a URL fails the boot with "a navigation item has no URL".

## Show a count beside an item

A badge counts what waits behind an item. A resource's badge comes from its `navigation_badge` function, which may be `async`. Shop's Orders item counts the pending orders:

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

`OrderResource::scoped_query(user)` starts from the records the user reaches on the list, so the badge never counts an order the user can't see, and under a tenant it counts the tenant's. A schema page takes the same `navigation_badge` function, a custom page returns its future from `navigation_badge`, and a link takes `badge`.

Badges load after the page, so a slow count never holds up a visit. `Badge::color` takes a [`Color`](colors.md), `Color::Primary` unless set, and `Badge::tooltip` says what the badge counts, which a tooltip shows and screen readers read with the item. In a sidebar narrowed to its icons, a badge shrinks to a dot. A guest's sidebar shows no badge. In a panel that [broadcasts](../realtime-and-collaboration/live-data.md), a resource's badge reloads as its records change.

## Nest an item under another

An item may stand under another, indented below its parent and always shown. Shop files its products under categories, so its Catalog shows Categories under Products:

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

`NavigationItem::resource::<CategoryResource>()` is the item of a resource the panel registers, and `NavigationItem::page::<SettingsPage>()` that of a page or a dashboard. Added with `navigation_item`, it takes the place of the item the resource or page shows by itself, and keeps that item's label, icon, group, sort and badge unless it sets its own. It still shows only to the users whom the resource's `view_any`, or the page's policy, allows. A user who can't see the parent sees the child in its own place in the group.

A resource or a schema page can name its parent in its own macro instead, with `navigation_parent_item`. Its `navigation_active_icon` gives its item another icon while its page is open, as `active_icon` does for a link:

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

`#[halogen::page]` takes the same two arguments. The parent is a type, so a parent that doesn't exist fails to compile, and the boot checks below apply as they do to `parent_item`.

The navigation nests one level, and a child sits in its parent's group. The boot fails, naming the item, for each of these:

- a parent the panel doesn't register: "the parent of the navigation item `CategoryResource`, `ProductResource`, isn't a resource or a page that the panel registers";
- a parent in another group: "… is in another group than its parent …: put it in its parent's group";
- a parent that is itself a child: "… is itself under another item: the navigation nests one level";
- an item that is its own parent, and two items for one resource or page: "two navigation items name `CategoryResource`: keep one".

On the rail of a narrowed sidebar, the children have no room: the parent shows as current while a child's page is open, and a group's menu lists each parent's children after it.

## Move the navigation to the top bar

`top_navigation()` moves the navigation into the bar above the page, as a row after the brand. The items without a group come first, as links, and each group follows as a button that opens a menu of its items, with a child under its parent. The button of the group that holds the current page shows as current. Under the sidebar's breakpoint, the row gives way to a toggle that opens the sidebar over the page with the same navigation. The breadcrumbs then head the page's content, and the user menu sits at the bar's end.

`without_navigation()` leaves the navigation out: there is no sidebar, and the bar above the page holds the brand, the breadcrumbs, the notifications' bell and the user menu. The pages keep their URLs and their policies. It suits a panel of a few pages that link to each other.

`without_topbar()` leaves out the bar above the page. The breadcrumbs then head the content beside the sidebar's toggle, and the user menu and the bell sit at the sidebar's foot.

Each of these pairs leaves something nowhere to show, so it fails the boot:

| Pair | Boot error |
|---|---|
| `top_navigation()` and `without_topbar()` | "it has `top_navigation` and `without_topbar`, but the top navigation shows in the topbar" |
| `top_navigation()` and `without_navigation()` | "it has `top_navigation` and `without_navigation`: drop one of them" |
| `without_navigation()` and `without_topbar()` | "it has `without_navigation` and `without_topbar`, which leave its user menu no place: keep one of the sidebar and the topbar" |

The sidebar's width, how it collapses and where it opens over the page are in [Set the layout](layout.md#set-how-the-sidebar-collapses).

## Build the navigation for each user

`navigation_using` builds the navigation for each user, in place of the one the panel builds from its resources, pages, groups and items. `builder.items([..])` adds items without a group, which lead, and `builder.group(group, [..])` adds a group with its items, in the order the closure adds them. Shop's staff pack and ship, so they get a short flat list, and admins get both departments:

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

The closure decides what a user's navigation offers, never who may open a page: a member of the staff who types `/admin/categories` still reaches the list, since `CategoryPolicy::view_any` lets them read the catalog. The items of resources and pages keep their policies, and every item keeps its `visible`. An item that names a resource or page the panel doesn't register fails the request that builds the navigation.

The closure runs once for each user, and the browser keeps what it built from page to page, as it keeps the panel's own navigation. A guest has no user to build for, and sees the panel's own navigation.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- How-to: [Set labels, URLs and navigation](../resources/labels-and-urls.md)
- How-to: [Set the layout](layout.md)
- Reference: [`NavigationItem` on docs.rs](https://docs.rs/halogen/latest/halogen/struct.NavigationItem.html)
