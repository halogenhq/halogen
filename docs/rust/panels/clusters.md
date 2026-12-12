---
title: "Group resources in a cluster"
description: Place related resources, pages and dashboards under one navigation item, URL prefix, breadcrumb and sub-navigation.
type: how-to
related:
  - panels/navigation
  - pages/schema-pages
  - pages/custom-pages
  - widgets/dashboards
  - resources/record-pages
prerequisites:
  - panels
filament: Clusters
---

Group the catalog's work beneath one Catalog item while each member keeps its own policy and pages. The members are registered [resources](../resources/index.md), [schema pages](../pages/schema-pages.md), [custom pages](../pages/custom-pages.md) and [dashboards](../widgets/dashboards.md), your own or a plugin's.

## Declare the cluster

The cluster is a unit struct:

```rust,standalone_crate {title="src/admin/clusters/catalog.rs"}
# use app::*;
use halogen::Icon;

/// The catalog: the products, their categories, and what runs low.
#[halogen::cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
# fn main() {}
```

The macro derives the slug `catalog` and the title **Catalog** from `CatalogCluster`, removing the suffix and applying the contract's naming rule. Explicit `slug`, `title`, `navigation_label` and `breadcrumb` values replace those defaults.

| Argument | Takes | Default |
|---|---|---|
| `slug` | Kebab-case path segment | Derived from the type without `Cluster` |
| `title` | Text | Derived title |
| `navigation_label` | Text | Title |
| `navigation_icon` | `Icon` | None |
| `navigation_group` | A typed group | None |
| `navigation_sort` | `i32` | After the sorted items |
| `breadcrumb` | Text | Title |

`laravel make:halogen-cluster Catalog` writes the declaration and prints how each kind of member joins it. A cluster's slug holds lowercase ASCII letters and digits joined by single dashes, and a literal slug that breaks the rule fails to compile.

## Assign the members

Put the cluster type on each resource and schema page:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::Icon;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
# use halogen::Panel;
# use crate::models::{Category, CategoryPolicy, User};
# use crate::policies::AdminPolicy;

use crate::admin::clusters::CatalogCluster;
use crate::models::{Product, ProductPolicy};
# mod admin {
#     pub mod clusters {
#         #[halogen::cluster(navigation_icon = halogen::Icon::Store, navigation_sort = 2)]
#         pub struct CatalogCluster;
#     }
# }

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    cluster = CatalogCluster,
    navigation_icon = Icon::Package,
    navigation_sort = 1,
    record_title_attribute = Product::name
)]
impl ProductResource {
#     fn form(form: Form<Product>) -> Form<Product> {
#         form.components((TextInput::new(Product::name).required(),))
#     }
#
#     fn table(table: Table<Product>) -> Table<Product> {
#         table.columns((TextColumn::new(Product::name),))
#     }
    // …
}
#
# #[halogen::resource(
#     model = Category,
#     policy = CategoryPolicy,
#     simple,
#     cluster = CatalogCluster,
#     navigation_icon = Icon::FolderTree,
#     navigation_sort = 2,
#     record_title_attribute = Category::name
# )]
# impl CategoryResource {
#     fn form(form: Form<Category>) -> Form<Category> {
#         form.components((TextInput::new(Category::name).required(),))
#     }
#
#     fn table(table: Table<Category>) -> Table<Category> {
#         table.columns((TextColumn::new(Category::name),))
#     }
# }
#
# fn panel() -> Panel<User> {
#     Panel::new(AdminPolicy::view_panel)
#         .resource::<ProductResource>()
#         .resource::<CategoryResource>()
# }
# fn main() {}
```

A schema page joins the same way, with `#[halogen::page(policy = .., cluster = CatalogCluster)]`. The panel registers a cluster when one of its registered members joins it. It serves Products at `/admin/catalog/products`, and the typed URLs carry the prefix. Opening `/admin/catalog` redirects to the first member that the user may open, or answers `403` when they may open none. The sidebar shows one **Catalog** item, active on every member's page, and each member's page starts its breadcrumbs with **Catalog**.

## Add a custom page or a dashboard

A [custom page](../pages/custom-pages.md) joins with its `CLUSTER` constant:

```rust,standalone_crate {title="src/admin/pages/stock_count.rs"}
# use app::*;
use std::future::Future;

use halogen::cluster::ClusterInfo;
use halogen::custom::CustomPage;
use halogen::i18n::Label;
use laravel::auth::{Ability, Access};

use crate::admin::clusters::CatalogCluster;
use crate::models::{ProductPolicy, User};
# mod admin {
#     pub mod clusters {
#         #[halogen::cluster(navigation_icon = halogen::Icon::Store, navigation_sort = 2)]
#         pub struct CatalogCluster;
#     }
# }

/// The count that the team walks the shelves with.
pub struct StockCountPage;

impl CustomPage for StockCountPage {
    type User = User;
    type Props = ();
    type Query = ();

    const COMPONENT: &'static str = "StockCount";
    const SLUG: &'static str = "stock-count";
    const CLUSTER: Option<ClusterInfo> = Some(ClusterInfo::of::<CatalogCluster>());

    fn title() -> Label {
        "Stock count".into()
    }

    fn authorize(user: &User) -> impl Future<Output = laravel::Result<Access>> + Send {
        Ability::check(ProductPolicy::view_any, Some(user), ())
    }

    async fn props(_user: &User, _query: ()) -> laravel::Result<()> {
        Ok(())
    }
}
# fn main() {}
```

`custom_page::<StockCountPage>()` serves the page at `/admin/catalog/stock-count`, where its header actions and handlers answer too, and `StockCountPage::url()` returns that address. The page's props carry the cluster's `breadcrumbs` and `subNavigation`, which the renderer draws around your component; a page whose own `layout` returns breadcrumbs keeps those.

A [dashboard](../widgets/dashboards.md) sets the same constant on its `PanelPage`, beside its `SLUG`, and opens at `/admin/catalog/<slug>` with the cluster's breadcrumbs and sub-navigation around its widgets. The home dashboard, whose slug is empty, lives at the panel's own path and joins no cluster: the boot refuses one that names a cluster.

## File a registration in a cluster

A resource or page whose declaration can't name your cluster, such as a [plugin's](../plugins/reference.md), joins it through its registration in your panel.

A page's registration takes the cluster in `page_with` or `custom_page_with`, as `page_with::<CheckLinkPage>(|page| page.cluster(ClusterInfo::of::<CatalogCluster>()))`. It then lives under the cluster's path and in its sub-navigation, as if it named the cluster itself.

A resource's registration takes it from its [configuration](../resources/labels-and-urls.md#register-a-configured-resource): a `ResourceConfiguration` whose `cluster` returns one files the registration in it, under the cluster's path, in place of any cluster that the resource declares. `navigation_group`, `navigation_icon` and `navigation_sort` place a registration outside a cluster the same way. A plugin keeps such a configuration and fills it from its own builder:

```rust,standalone_crate {title="src/placement.rs"}
# use app::*;
use halogen::ResourceConfiguration;
use halogen::cluster::ClusterInfo;

/// Where the application files the plugin's resource: the cluster that it gives the plugin.
#[derive(Default)]
pub struct Placement {
    cluster: Option<ClusterInfo>,
}

impl ResourceConfiguration for Placement {
    fn cluster(&self) -> Option<ClusterInfo> {
        self.cluster
    }
}
# fn main() {}
```

The plugin's builder takes the cluster as a type, as `cluster::<C: Cluster>()`, keeps `ClusterInfo::of::<C>()`, and registers its resource with `configured_resource(Resource::with_configuration(placement))`. In tests, `app.halogen().in_cluster::<CatalogCluster>()` sends the requests of the resources and pages that declare no cluster to their pages under the cluster's path.

## Order the sub-navigation

Members sort by their navigation sort, then in the panel's order, resources before pages. The sub-navigation lists the resources whose `view_any` allows the user and the pages and dashboards whose policy does. `navigation = false` on a resource or a schema page, and `SHOULD_REGISTER_NAVIGATION = false` on a custom page or a dashboard, leave out the member's item and keep its routes.

Set where the sub-navigation shows, for clusters and record pages alike:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Panel, SubNavigationPosition};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .sub_navigation_position(SubNavigationPosition::Top)
}
# fn main() {}
```

`Start` is the default; `End` places it after the content and `Top` above it. Below the large viewport breakpoint all three draw a row above the content.

## Show counts in the cluster

A member's [navigation badge](navigation.md#show-a-count-beside-an-item), such as a resource's `navigation_badge`, shows beside its item in the cluster's sub-navigation. The badges load after the page shows, so a slow count never holds up the visit, and a user sees the badges of the members they may open alone. In a panel that [broadcasts](../realtime/live-data.md), a write of a member resource's records reloads them on every page of the cluster, as it reloads the sidebar's badges.

The cluster's own item takes a badge of its own when the panel places it with `NavigationItem::cluster`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{Badge, Color, NavigationItem, Panel};

use crate::admin::clusters::CatalogCluster;
use crate::admin::resources::ProductResource;
use crate::models::{Product, User};
use crate::policies::AdminPolicy;
# mod admin {
#     pub use app::admin::*;
#     pub mod clusters {
#         #[halogen::cluster(navigation_icon = halogen::Icon::Store, navigation_sort = 2)]
#         pub struct CatalogCluster;
#     }
# }

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .resource::<ProductResource>()
        .navigation_item(NavigationItem::cluster::<CatalogCluster>().badge_with(
            |user: User| async move {
                let low = ProductResource::scoped_query(&user)?
                    .filter(Product::stock.le(5))
                    .count()
                    .await?;
                Ok((low > 0).then(|| {
                    Badge::new(low)
                        .color(Color::Danger)
                        .tooltip("Products low on stock")
                }))
            },
        ))
}
# fn main() {}
```

The item keeps the cluster's label, icon, group and sort unless it sets its own, and shows to the users who may open one of the members. Its badge counts what you count: the cluster adds up none of its members' badges. A user who opens no member sees neither the item nor its badge. `navigation_with` places a cluster the same way, as `NavigationItem::cluster::<CatalogCluster>()` among a builder's items.

## Keep the boundary valid

A nested resource lives below its parent record, and a record page in its record's sub-navigation, so neither joins a cluster. The sub-navigation doesn't nest, and its items keep their icon on the open page: the macros refuse `navigation_parent_item` and `navigation_active_icon` beside `cluster`.

A cluster doesn't combine its members' policies: access to Products grants no access to Categories. The boot refuses:

- two clusters at one slug, an empty label or breadcrumb, and a member whose path collides with another route;
- the home dashboard in a cluster;
- a member that takes a navigation group, from its registration or its configuration, since the cluster's item holds the group;
- a navigation item that names a member, which shows in the cluster's sub-navigation rather than the sidebar;
- `NavigationItem::cluster` for a cluster that none of the panel's resources and pages joins.

[Panel and integration boot errors](../reference/boot-configuration.md#navigation-and-clusters) lists each message.

## See also

- How-to: [Organize the navigation](navigation.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- How-to: [Register a configured resource](../resources/labels-and-urls.md#register-a-configured-resource)
- How-to: [Keep lists, records and widgets live](../realtime/live-data.md)
- Reference: [Resource definition](../resources/definition.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
