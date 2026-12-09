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

Put the resources and pages that users work through as one task under a single item of the navigation, with a sub-navigation that moves between them.

Before you start: a cluster's members are resources and [schema pages](schema-pages.md), placed in the navigation as [Organize the navigation](navigation.md) describes.

A cluster gives its members four things:

- **One item.** The cluster's item stands for its members, which have no items of their own. It shows to a user who may open at least one member, and is current on each member's pages.
- **One path.** The cluster's path, `/admin/catalog`, leads to the first member the user may open, and answers `403` to a user who may open none. Each member lives under it, as `/admin/catalog/products`.
- **One breadcrumb.** Each member's pages start their breadcrumbs with the cluster's crumb, which leads to the cluster's path.
- **One sub-navigation.** Each member's pages show the cluster's members beside their content.

## Declare a cluster and add its members

`#[halogen::cluster]` turns a unit struct into a cluster. Shop's catalog team moves between products, categories and the products that run low as one task, so the three share a Catalog item:

```rust,standalone_crate {title="src/admin/clusters/catalog.rs"}
# use app::*;
use halogen::Icon;

/// The catalog: the products, their categories, and what runs low.
#[halogen::cluster(navigation_icon = Icon::Store, navigation_sort = 2)]
pub struct CatalogCluster;
# fn main() {}
```

A resource joins the cluster with `cluster = CatalogCluster` in `#[halogen::resource]`, and a schema page with the same argument in `#[halogen::page]`. The cluster needs no registration of its own: the panel adds it with the first member it registers.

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

`CategoryResource` joins the same way with `cluster = CatalogCluster, navigation_sort = 2`, and the [Low stock page](schema-pages.md#show-a-table-under-the-form) with `#[halogen::page(policy = ProductPolicy::view_any, cluster = CatalogCluster)]`. The sidebar then shows one Catalog item, and its pages live at `/admin/catalog/products`, `/admin/catalog/categories` and `/admin/catalog/low-stock`. A product's edit page is at `/admin/catalog/products/aria-headphones/edit`.

A member resource's slug becomes the whole path, `catalog/products`, and every URL the resource builds of itself follows it, so `ProductResource::url(ResourcePage::Index)` leads to `/admin/catalog/products` with no change in your code. A [plugin](../extending/build-a-plugin.md) may put its resources and pages in one of your clusters the same way.

`laravel make:halogen-cluster Catalog` writes `CatalogCluster` into `src/admin/clusters/catalog.rs`, declares the module, and prints the arguments that join a resource or a page to it.

## Set the cluster's name and place

The macro takes these arguments:

| Argument | Takes | Default |
|---|---|---|
| `slug` | One path segment of lowercase letters, digits and dashes | The type's name without `Cluster`, in kebab case: `catalog` |
| `title` | The cluster's name | The type's name without `Cluster`, as words: "Catalog" |
| `navigation_label` | The item's label | The title |
| `navigation_icon` | An `Icon` | None |
| `navigation_group` | A value of your group type, such as `Department::Catalog` | No group |
| `navigation_sort` | An `i32`, lowest first | After the sorted items |
| `breadcrumb` | The crumb that the members' pages start with | The title |

The cluster's item takes its place in the navigation as a resource's item does, in its group and by its sort. A slug that isn't one lowercase path segment fails to compile with "a cluster's slug is one path segment of lowercase letters, digits and dashes, such as `website`".

## Order the sub-navigation

The cluster's sub-navigation lists the members the user may open: a resource under its policy's `view_any`, and a page under its `policy`. They come in the order of their `navigation_sort`, lowest first, then in the order the panel registers them, the resources before the pages. Each shows its navigation label and icon, and the open page is marked as current. A member with `navigation = false` stays out of the list, and its URLs go on working.

Shop's staff read the catalog, so they see all three members. A user whose policy denies `view_any` on categories would find Products and Low stock alone under the Catalog item.

`sub_navigation_position` sets where every sub-navigation of the panel shows, a cluster's and a record's alike:

| `SubNavigationPosition` | Shows the links |
|---|---|
| `Start` (default) | In a column at the start of the content, beside it |
| `End` | In a column at the end of the content |
| `Top` | In a row above the content |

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

Under the `lg` breakpoint, a sub-navigation is always a row above the content, which scrolls sideways when its links don't fit.

## What can't join a cluster

- A custom page or a dashboard joins none.
- A [record page](../resources/record-pages.md) shows in its record's sub-navigation, and joins none.
- A [nested resource](../resources/nested-resources.md) lives under its parent's record, so it joins none. Let its parent join the cluster instead.
- A member's navigation badge doesn't show, since the member has no item of its own.

The panel won't boot in these cases, and names the types:

| Case | Boot error |
|---|---|
| Two clusters share a slug | "the clusters `CatalogCluster` and `ShelvesCluster` share the slug `catalog`: give one another" |
| A cluster's label or breadcrumb is empty | "the cluster `CatalogCluster` has an empty label: give it a title" |
| A nested resource joins a cluster | "the resource `…` is nested under a parent's records and joins the cluster `CatalogCluster`: its pages live under its parent record, so let its parent join the cluster instead" |
| A resource or a page takes the cluster's slug | "…, … share the slug `catalog`, so only the first would be reachable: give each its own" |
| The slug is one of the panel's own paths, such as `login` | "…'s slug `login` is one of the panel's own paths, whose routes would shadow it: give it another" |

## See also

- How-to: [Organize the navigation](navigation.md)
- How-to: [Add pages under a record](../resources/record-pages.md)
- Reference: [`#[halogen::resource]`](../resources/resource-attribute.md)
- [`Cluster` on docs.rs](https://docs.rs/halogen/latest/halogen/trait.Cluster.html)
