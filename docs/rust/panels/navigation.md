---
title: "Organize the navigation"
description: Arrange authorized resource and page links using groups, nested items, badges and per-user navigation.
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

Help staff reach the store's catalog and sales work through grouped navigation. Register the [panel](index.md) and its destinations before arranging their items.

## Declare navigation groups

Use values implementing `HasLabel` so resources and pages refer to the same group:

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

Ungrouped items lead, including the home dashboard. Declared groups follow in order; used groups omitted from the list come last. Empty groups disappear. Items sort by `navigation_sort`, then registration order. Resource `view_any` and page policies decide which automatic items are visible.

A group's `icon` replaces its children's icons with one identifying shape. In the collapsed rail the group becomes a menu. `collapsible()` enables folding; `collapsed()` starts it folded. The browser remembers the choice until logout.

`navigation = false` removes a resource or schema-page item while preserving its routes. Custom pages use `SHOULD_REGISTER_NAVIGATION`. Account and tenant lifecycle pages belong in their menus.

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
| `url` | URL | Fixed link |
| `url_with` | `Fn(&User) -> laravel::Result<String>` | User-dependent destination |
| `open_url_in_new_tab` | Flag | Another browser tab |
| `icon`, `active_icon` | `Icon` | Resting and active shapes |
| `group` | Typed group | Group membership |
| `sort` | `i32` | Position within the group |
| `visible_for` | User ability | Item visibility |
| `badge` | Asynchronous user callback | Deferred badge |
| `parent_item::<T>()` | Resource or page type | One-level parent |

`NavigationItem::new` takes the item's label as words or a key of one of your [catalogs](languages.md#label-your-own-fields-from-a-catalog), which resolves in the request's locale each time the navigation is built. Literal URLs stay literal. Use typed URL callbacks for panel destinations so panel paths, clusters and tenants remain part of the generated URL. Guests cannot resolve a callback requiring a user and don't see that item. Missing destinations fail boot. Visibility governs the item; the destination still authorizes its request.

## Show a count beside an item

Compute badges with a scoped query:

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

`navigation_badge` resolves after the page. `Badge::color` defaults to `Primary`; a tooltip explains the number, in words or from a catalog's key. The icon rail displays a dot. Guests receive no badges. Scope counts through the resource so a tenant or query restriction also narrows the count.

## Nest an item under another

Typed items retain their destination's label, authorization and badge unless overridden:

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

The macro can declare the parent and active icon too:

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

Children stay one level deep and share their parent's group. A hidden parent leaves an authorized child in the group. Boot rejects missing parents, self-parenting, nested parents, group mismatches and duplicate items naming one type.

## Choose a navigation position

`top_navigation()` puts links and group menus beside the brand. `without_navigation()` removes the sidebar; `without_topbar()` keeps the sidebar and places the user menu and bell at its foot. Breadcrumbs move above content when necessary.

Boot rejects each pair that removes a location required by the other: top navigation without a top bar, top navigation without navigation, and both navigation and top bar removed. [Content widths and layout](layout.md) covers the sidebar's collapse threshold.

## Build the navigation for each user

Use `navigation_with` when the audience needs a different grouping:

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

`items` adds ungrouped links; `group` adds a group and its items. Typed items keep their policies. An unregistered type fails the request building navigation. Guests use automatic navigation because this closure takes a user.

Omitting Categories from staff navigation doesn't forbid its URL. Enforce that restriction in `CategoryPolicy::view_any` if staff must not open it.


## See also

- How-to: [Group resources in a cluster](clusters.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
- Testing: [Test authorization](../testing/authorization.md)
