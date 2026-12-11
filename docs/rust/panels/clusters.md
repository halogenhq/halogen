---
title: "Group resources in a cluster"
description: Place related resources and schema pages under one navigation item, URL prefix and sub-navigation.
type: how-to
related:
  - panels/navigation
  - pages/schema-pages
  - resources/record-pages
  - resources/definition
prerequisites:
  - panels
filament: Clusters
---

Group catalog work beneath one Catalog item while retaining each member's policy and pages. Start with registered [resources](../resources/index.md) or [schema pages](../pages/schema-pages.md).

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

The macro derives `catalog` and **Catalog** from `CatalogCluster`, removing the suffix and applying the contract's naming rule. Explicit `slug`, `title`, `navigation_label` and `breadcrumb` values override those defaults.

## Assign the members

Put the cluster type on each resource or schema page:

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

The panel discovers clusters from registered members. It serves Products at `/admin/catalog/products`; typed URLs include the prefix. Opening `/admin/catalog` redirects to the first authorized member, or answers `403` when none is accessible.

| Argument | Takes | Default |
|---|---|---|
| `slug` | Kebab-case path segment | Derived from type without `Cluster` |
| `title` | Text | Derived title |
| `navigation_label` | Text | Title |
| `navigation_icon` | `Icon` | None |
| `navigation_group` | A typed group | None |
| `navigation_sort` | `i32` | After explicitly sorted items |
| `breadcrumb` | Text | Title |

`laravel make:halogen-cluster Catalog` creates the declaration and prints the member arguments. A cluster slug contains lowercase ASCII letters and digits joined by single dashes. Invalid literal slugs fail compilation.

## Order the sub-navigation

Members sort by `navigation_sort`, then registration order, with resources before pages. Resource `view_any` and page policies filter them. `navigation = false` removes a member's item while keeping its routes.

Set the panel's sub-navigation position for clusters and record pages:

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

`Start` is the default; `End` places it after content and `Top` above content. Below the large viewport breakpoint all three use a horizontal row.

## Keep the boundary valid

A nested resource belongs below a parent record and cannot join a cluster. Custom pages, dashboards and record pages don't join clusters either.

Boot rejects duplicate cluster slugs, empty labels or breadcrumbs, and collisions with members or reserved routes. A cluster doesn't combine member policies: access to Products grants no additional access to Categories.


## See also

- How-to: [Add pages under a record](../resources/record-pages.md)
- Reference: [Resource definition](../resources/definition.md)
- Testing: [Test pages and widgets](../testing/pages-and-widgets.md)
