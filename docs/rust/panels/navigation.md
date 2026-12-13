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

Help staff reach the store's catalog and sales work through grouped navigation. Register the [panel](index.md) and its destinations before you arrange their items.

## Declare navigation groups

Name groups with values that implement `HasLabel`, so that resources and pages name the same group:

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

The items without a group lead, the home dashboard among them. The declared groups follow in their order, and the groups that items name without a declaration come last. A group without an item that the user may see is left out. Items sort by their navigation sort, then in the panel's order. A resource's `view_any` and a page's policy decide who sees its item.

Each item shows its own icon, inside a group too, and an item without one shows a document icon, so the labels line up down the sidebar. A group's heading is its label alone. The group's `icon` stands for the group in the sidebar collapsed to its rail, where the group becomes one menu of its items. `collapsible()` lets the user fold the group, and `collapsed()` starts it folded. The browser keeps each choice until the user logs out.

`navigation = false` leaves out a resource's or a schema page's item and keeps its routes; a custom page or a dashboard sets `SHOULD_REGISTER_NAVIGATION = false`. The account and tenant pages live in their menus rather than the sidebar.

A plugin's resource or page can't name your groups in its declaration, so its registration takes them. A page's `page_with` or `custom_page_with` sets `navigation_group`, `navigation_label` and `navigation_sort`, and a resource's [configuration](../resources/labels-and-urls.md#register-a-configured-resource) answers `navigation_group`, `navigation_icon` and `navigation_sort`. A plugin's builder usually takes the group and passes it on.

## Add application links

Add links with `NavigationItem`:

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
                .url_with(|_user: &User| OrderResource::url(ResourcePage::Create))
                .icon(Icon::CirclePlus)
                .group(Department::Sales)
                .sort(0)
                .visible_for(OrderPolicy::create),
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

| Method | Takes | Result |
|---|---|---|
| `url` | URL | A fixed link |
| `url_with` | `Fn(&User) -> laravel::Result<String>` | A destination that depends on the user |
| `open_url_in_new_tab` | Flag | Opens in another browser tab |
| `icon` | `Icon` | The item's icon |
| `active_icon` | `Icon` | The icon while the item's page is open |
| `group` | Typed group | The group it joins |
| `sort` | `i32` | Its position within the group |
| `visible_for` | User ability | Who sees the item |
| `badge_with` | `Fn(User) -> impl Future<Output = laravel::Result<Option<Badge>>>` | A badge that loads after the page |
| `parent_item::<T>()` | Resource or page type | The item that it nests under |

`NavigationItem::new` takes the item's label as words or a key of one of your [catalogs](languages.md#label-your-own-fields-from-a-catalog), which resolves in the request's locale each time the navigation is built. A literal URL stays as written. Give a panel destination a typed URL callback, so that its URL follows the panel's path, a cluster and a tenant. A guest can't resolve a callback that takes a user, so a guest doesn't see that item. Visibility governs the item; the destination still authorizes its own requests.

`NavigationItem::resource::<R>()`, `NavigationItem::page::<P>()` and `NavigationItem::cluster::<C>()` stand for a registered resource, page or [cluster](clusters.md#show-counts-in-the-cluster). The item takes the place of the one that the panel adds for it, and keeps its label, icon, group, sort, parent, active icon and badge unless it sets its own. A destination that the panel doesn't register fails the boot.

## Show a count beside an item

Compute a badge with a scoped query:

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

`navigation_badge` runs after the page shows, so a slow count never holds it up. The count shows as a plain number at the end of the item. `Badge::color` defaults to `Primary`, which keeps the number in the sidebar's muted tone, as `Gray` does; a status colour such as `Warning`, or a custom colour, tints the number, so the pending orders above show in the warning colour. A tooltip says what the number counts, in words or from a catalog's key. The sidebar collapsed to its rail shows a dot in place of the count. A guest receives no badges. Count through the resource's `scoped_query`, so that a tenant or the resource's query scope narrows the count as it narrows the list.

In a panel that [broadcasts](../realtime/live-data.md#keep-navigation-counts-current), a write of the resource's records reloads the badges, from any browser or job, and so does each event that its list follows.

A `NavigationItem`'s `badge_with` replaces the badge of the resource or page that it stands for. Halogen runs it only for a user who sees the item: a user whom the destination's policy turns away gets neither the item nor its badge. A member of a cluster shows its badge in the cluster's sub-navigation.

## Nest an item under another

Declare the item that a resource's item nests under with `navigation_parent_item`:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::Icon;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};

use crate::admin::Department;
use crate::admin::resources::ProductResource;
use crate::models::{Category, CategoryPolicy};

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
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name).required(),))
#     }
#
#     fn table(table: Table<Category>) -> Table<Category> {
#         table.columns((TextColumn::new(Category::name),))
#     }
    // …
}
# fn main() {}
```

Categories show under Products in the Catalog group. A child shows its label without an icon, in line with its parent's label, and the sidebar collapsed to its rail, which has no room for children, marks the parent current while a child's page is open. `#[halogen::page]` takes the same argument, and a custom page or a dashboard declares `const NAVIGATION_PARENT_ITEM: Option<NavigationParent> = Some(NavigationParent::of::<ProductResource>());`. The parent is a resource's or a page's type, so a misspelt parent doesn't compile.

A panel's item for the same resource or page sets its own parent instead:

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

Children stay one level deep and share their parent's group. A user who doesn't see the parent sees the child in its place in the group. A member of a [cluster](clusters.md) shows in the cluster's sub-navigation, which doesn't nest, so the macros refuse `navigation_parent_item` beside `cluster`, and beside `navigation = false`, which leaves out the item. The boot refuses a parent that the panel doesn't register, an item that is its own parent, a parent under another item, a parent in another group, a parent in a cluster and two items that name one type.

## Mark the open page with another icon

`navigation_active_icon = Icon::FolderOpen` replaces the item's icon while one of the resource's pages is open, as the Categories sample above shows. `#[halogen::page]` takes the argument too, a custom page or a dashboard declares `const NAVIGATION_ACTIVE_ICON: Option<Icon>`, and a `NavigationItem`'s `active_icon` replaces the declared one. A cluster's sub-navigation keeps each member's icon, so the macros refuse the argument beside `cluster`.

## Choose a navigation position

`top_navigation()` puts the links and the group menus in the topbar, beside the brand. `without_navigation()` removes the sidebar. `without_topbar()` keeps the sidebar and puts the user menu and the bell at its foot, and the breadcrumbs move above the content.

The boot refuses each pair that removes a place the other needs: top navigation without a topbar, top navigation without navigation, and neither a sidebar nor a topbar. [Content widths and layout](layout.md) covers the width at which the sidebar collapses.

## Build the navigation for each user

Use `navigation_with` when an audience needs a different grouping:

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
        .navigation_with(|builder, user: &User| {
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

`items` adds links without a group and `group` adds a group with its items. Typed items keep their policies, and a cluster joins as `NavigationItem::cluster::<C>()`. A type that the panel doesn't register fails the request that builds the navigation. A guest gets the panel's own navigation, since the closure takes a user.

Leaving Categories out of the staff's navigation doesn't forbid its URL. Enforce that restriction in `CategoryPolicy::view_any` when the staff must not open it.

## See also

- How-to: [Group resources in a cluster](clusters.md)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Reference: [Panel and integration boot errors](../reference/boot-configuration.md#navigation-and-clusters)
- Testing: [Test authorization](../testing/authorization.md)
