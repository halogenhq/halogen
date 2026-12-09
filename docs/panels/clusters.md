---
title: Group resources in a cluster
description: Gather resources and schema pages under one navigation item, one path and one breadcrumb, with a sub-navigation that moves between them.
type: how-to
related:
  - panels/navigation
  - panels/schema-pages
  - resources/record-pages
  - resources/resource-attribute
prerequisites:
  - panels
filament: Clusters
---

Put related resources and schema pages behind one navigation item with a shared path and sub-navigation.

Before you start: declare resources or [schema pages](schema-pages.md) and read [Organize the navigation](navigation.md).

## Declare a cluster and add its members

Declare a unit struct with `#[halogen::cluster]`:

```rust,standalone_crate {title="src/admin/clusters/catalog.rs"}
# use app::*;
use halogen::Icon;

/// The catalog: the products, their categories, and what runs low.
#[halogen::cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
# fn main() {}
```

Add `cluster = CatalogCluster` to each member's resource or page macro:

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

The panel discovers the cluster from its registered members. It needs no separate registration. Add Categories with `navigation_sort = 2` and the [Low stock page](schema-pages.md#show-a-table-under-the-form) with the same cluster argument.

The panel shows one Catalog item instead of individual member items. Its `/admin/catalog` route redirects to the first authorized member or returns `403` if none is accessible. Member routes include the prefix: `/admin/catalog/products`, `/admin/catalog/categories` and `/admin/catalog/low-stock`. Product edit URLs take the form `/admin/catalog/products/aria-headphones/edit`.

Typed resource URLs include that prefix automatically. Members also share a leading Catalog breadcrumb and sub-navigation. A [plugin](../extending/build-a-plugin.md) can place its members in your cluster.

`laravel make:halogen-cluster Catalog` writes `src/admin/clusters/catalog.rs`, declares its module and prints the resource and page arguments for joining it.

## Set the cluster's name and place

Configure the cluster macro:

| Argument | Takes | Default |
|---|---|---|
| `slug` | One lowercase path segment, using letters, digits and dashes | Type name without `Cluster`, kebab case |
| `title` | Display name | Type name without `Cluster`, as words |
| `navigation_label` | Item label | Title |
| `navigation_icon` | `Icon` | None |
| `navigation_group` | Typed group value | None |
| `navigation_sort` | `i32`, lowest first | After sorted items |
| `breadcrumb` | Leading crumb text | Title |

An invalid slug fails compilation: "a cluster's slug is one path segment of lowercase letters, digits and dashes, such as `website`".

## Order the sub-navigation

Members appear by `navigation_sort`, then registration order, with resources before pages. Each carries its navigation label, icon and [badge](navigation.md#show-a-count-beside-an-item). The current member is marked active.

Authorization filters the list: resources require `view_any`; pages require their policy. `navigation = false` removes a member from the list while preserving its routes. Staff in Shop can read all three catalog members.

Set `sub_navigation_position` on the panel for cluster and record sub-navigation:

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

| `SubNavigationPosition` | Placement |
|---|---|
| `Start` | Column before content; default |
| `End` | Column after content |
| `Top` | Row above content |

Below `lg`, every position becomes a horizontally scrolling row above content.

## What can't join a cluster

Custom pages, dashboards and [record pages](../resources/record-pages.md) don't join clusters. A [nested resource](../resources/nested-resources.md) belongs under its parent record; put its parent in the cluster instead.

The boot check rejects duplicate cluster slugs, empty labels or breadcrumbs, a nested resource assigned to a cluster, and slugs that collide with member or reserved panel paths. A duplicate reports "the clusters `CatalogCluster` and `ShelvesCluster` share the slug `catalog`: give one another". Reserved names such as `login` would otherwise shadow routes.

## See also

- Reference: [`#[halogen::resource]`](../resources/resource-attribute.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- Reference: [`Cluster` on docs.rs](https://docs.rs/halogen/latest/halogen/trait.Cluster.html)
