---
title: Build a resource over other data
description: Implement a record store for external data with typed rows, declared capabilities, policy checks and versioned writes.
type: how-to
related:
  - tables/client-side
  - resources/replacing-writes
  - resources/stale-saves
  - testing/resources
prerequisites:
  - core-concepts/writes
---

Manage records outside a database model, such as product photos on a storage disk, through a resource.

Before you start: a record store extends [`TableSource`](../tables/client-side.md) with record lookup and writes.

## Describe the records

Derive `halogen::Row` for the record struct. Its typed fields bind to columns, form fields and entries. Mark the URL key with `#[row(key)]`:

```rust,standalone_crate {title="src/stores/product_photos.rs"}
# use app::*;
use std::cmp::Ordering;

use halogen::store::{Capability, RecordStore};
use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
use laravel::container::singleton;
use laravel::storage::{self, Disk};
use laravel::stream::TryStreamExt;
use serde::Serialize;

use crate::models::User;

/// A product photo, named by its file name in the `public` disk's `products/` folder.
#[derive(Debug, Clone, PartialEq, Serialize, halogen::Row)]
pub struct ProductPhoto {
    #[row(key)]
    pub name: String,
    /// The file's size, in bytes.
    pub size: i64,
}

/// The photos that the product form uploads to the `public` disk's `products/` folder.
#[derive(Debug, Default)]
pub struct ProductPhotos;

#[singleton]
async fn product_photos() -> laravel::Result<ProductPhotos> {
    Ok(ProductPhotos)
}

/// The photo named `name`, or `None` when no file of the folder has that name.
async fn photo(disk: &Disk, name: &str) -> laravel::Result<Option<ProductPhoto>> {
    if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
        return Ok(None);
    }
    let path = format!("products/{name}");
    if disk.missing(&path).await? {
        return Ok(None);
    }
    let size = i64::try_from(disk.size(&path).await?)?;
    Ok(Some(ProductPhoto { name: name.to_owned(), size }))
}

impl TableSource<User> for ProductPhotos {
    type Row = ProductPhoto;

    const SORTABLE: &'static [&'static str] = &["name", "size"];
    const SEARCHABLE: bool = true;

    async fn records(
        &self,
        query: &SourceQuery,
        _user: &User,
    ) -> laravel::Result<SourcePage<ProductPhoto>> {
        let disk = storage::disk("public")?;
        let paths: Vec<String> = disk.files("products").try_collect().await?;
        let mut photos = Vec::with_capacity(paths.len());
        for path in &paths {
            let name = path.trim_start_matches("products/");
            if let Some(photo) = photo(&disk, name).await? {
                photos.push(photo);
            }
        }
        if let Some(search) = &query.search {
            let search = search.to_lowercase();
            photos.retain(|photo| photo.name.to_lowercase().contains(&search));
        }
        photos.sort_by(|a, b| {
            let mut order = Ordering::Equal;
            for &(field, direction) in &query.sort {
                let by = match field {
                    "size" => a.size.cmp(&b.size),
                    _ => a.name.cmp(&b.name),
                };
                order = order.then(match direction {
                    SortDirection::Desc => by.reverse(),
                    _ => by,
                });
            }
            order.then_with(|| a.name.cmp(&b.name))
        });
        let total = u64::try_from(photos.len())?;
        let rows = photos
            .into_iter()
            .skip(usize::try_from(query.offset())?)
            .take(usize::try_from(query.per_page)?)
            .collect();
        Ok(SourcePage { rows, total: Some(total) })
    }
}

impl RecordStore<User> for ProductPhotos {
    const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];

    async fn find(
        &self,
        key: &str,
        _user: &User,
    ) -> laravel::Result<Option<ProductPhoto>> {
        photo(&storage::disk("public")?, key).await
    }

    async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
        let disk = storage::disk("public")?;
        if photo(&disk, key).await?.is_none() {
            return Err(laravel::abort(404));
        }
        disk.delete(&format!("products/{key}")).await
    }
}
# fn main() {}
```

The store lists pages and declares supported sorting, searching and filtering through `SORTABLE`, `SEARCHABLE` and `FILTERABLE`. Include the key in sorting support and use it to break ties. Boot rejects stores that can't sort by their key.

Each method receives the acting user and must enforce the record boundary, including lookups by key. For tenant-owned data, read the request's [tenant](../panels/tenancy.md) through `halogen::tenancy::key` in each operation. The example's photos belong to the whole shop.

## Say what the store can do

Declare supported operations in `CAPABILITIES` and implement their methods:

| Method | Capability | Contract |
|---|---|---|
| `find(key, user)` | `Find` | Accessible record or `None` |
| `create(data, user)` | `Create` | Create from validated `FormData` and return the record |
| `update(key, version, data, user)` | `Update` | Return `Stored::Saved`, or `Stored::Stale` without writing |
| `delete(key, user)` | `Delete` | Delete the accessible record |

`version(record)` supplies a token such as an external revision or content hash. The store must compare it during update to prevent [stale saves](stale-saves.md). Without a store token, Halogen compares a hash of the edit projection before calling update.

## Put the store in the panel

Use `store` instead of `model` and resolve the store through the application container:

```rust,standalone_crate {title="src/admin/resources/photos.rs"}
# use app::*;
# mod stores {
#     use std::cmp::Ordering;
#
#     use halogen::store::{Capability, RecordStore};
#     use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
#     use laravel::container::singleton;
#     use laravel::storage::{self, Disk};
#     use laravel::stream::TryStreamExt;
#     use serde::Serialize;
#
#     use crate::models::User;
#
#     /// A product photo, named by its file name in the `public` disk's `products/` folder.
#     #[derive(Debug, Clone, PartialEq, Serialize, halogen::Row)]
#     pub struct ProductPhoto {
#         #[row(key)]
#         pub name: String,
#         /// The file's size, in bytes.
#         pub size: i64,
#     }
#
#     /// The photos that the product form's uploads keep in the `public` disk's `products/` folder.
#     #[derive(Debug, Default)]
#     pub struct ProductPhotos;
#
#     #[singleton]
#     async fn product_photos() -> laravel::Result<ProductPhotos> {
#         Ok(ProductPhotos)
#     }
#
#     /// The photo named `name`, or `None` when no file of the folder has that name.
#     async fn photo(disk: &Disk, name: &str) -> laravel::Result<Option<ProductPhoto>> {
#         if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
#             return Ok(None);
#         }
#         let path = format!("products/{name}");
#         if disk.missing(&path).await? {
#             return Ok(None);
#         }
#         let size = i64::try_from(disk.size(&path).await?)?;
#         Ok(Some(ProductPhoto { name: name.to_owned(), size }))
#     }
#
#     impl TableSource<User> for ProductPhotos {
#         type Row = ProductPhoto;
#
#         const SORTABLE: &'static [&'static str] = &["name", "size"];
#         const SEARCHABLE: bool = true;
#
#         async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<ProductPhoto>> {
#             let disk = storage::disk("public")?;
#             let paths: Vec<String> = disk.files("products").try_collect().await?;
#             let mut photos = Vec::with_capacity(paths.len());
#             for path in &paths {
#                 if let Some(photo) = photo(&disk, path.trim_start_matches("products/")).await? {
#                     photos.push(photo);
#                 }
#             }
#             if let Some(search) = &query.search {
#                 let search = search.to_lowercase();
#                 photos.retain(|photo| photo.name.to_lowercase().contains(&search));
#             }
#             photos.sort_by(|a, b| {
#                 let by_levels = query.sort.iter().fold(Ordering::Equal, |order, &(field, direction)| {
#                     let by = match field {
#                         "size" => a.size.cmp(&b.size),
#                         _ => a.name.cmp(&b.name),
#                     };
#                     order.then(if direction == SortDirection::Desc { by.reverse() } else { by })
#                 });
#                 by_levels.then_with(|| a.name.cmp(&b.name))
#             });
#             let total = u64::try_from(photos.len())?;
#             let rows = photos
#                 .into_iter()
#                 .skip(usize::try_from(query.offset())?)
#                 .take(usize::try_from(query.per_page)?)
#                 .collect();
#             Ok(SourcePage { rows, total: Some(total) })
#         }
#     }
#
#     impl RecordStore<User> for ProductPhotos {
#         const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];
#
#         async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<ProductPhoto>> {
#             photo(&storage::disk("public")?, key).await
#         }
#
#         async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
#             let disk = storage::disk("public")?;
#             if photo(&disk, key).await?.is_none() {
#                 return Err(laravel::abort(404));
#             }
#             disk.delete(&format!("products/{key}")).await
#         }
#     }
# }
use halogen::Icon;
use halogen::form::{Form, TextInput};
use halogen::table::{SortDirection, Table, TextColumn};
use laravel::auth::{Access, policy};

use crate::admin::Department;
use crate::models::{Product, User};
use crate::stores::{ProductPhoto, ProductPhotos};

/// The photos that the product form uploads, which arrive and change through that form.
#[halogen::resource(
    store = ProductPhotos,
    policy = ProductPhotoPolicy,
    slug = "photos",
    model_label = "photo",
    navigation_icon = Icon::Images,
    navigation_group = Department::Catalog,
    navigation_sort = 3,
    record_title_attribute = ProductPhoto::name,
    without_create_page,
    without_edit_page,
    without_view_page
)]
impl ProductPhotoResource {
    fn form(form: Form<ProductPhoto>) -> Form<ProductPhoto> {
        form.components((TextInput::new(ProductPhoto::name).required(),))
    }

    fn table(table: Table<ProductPhoto>) -> Table<ProductPhoto> {
        table
            .columns((
                TextColumn::new(ProductPhoto::name)
                    .label("File name")
                    .sortable()
                    .searchable(),
                TextColumn::new(ProductPhoto::size)
                    .numeric(0)
                    .suffix(" bytes")
                    .sortable(),
            ))
            .default_sort(ProductPhoto::size, SortDirection::Desc)
            .paginated([25, 50])
    }
}

/// The whole team browses the photos, and an admin deletes those that no product shows.
pub struct ProductPhotoPolicy;

#[policy]
impl ProductPhotoPolicy {
    pub fn view_any(_user: &User) -> bool {
        true
    }

    pub fn create(_user: &User) -> Access {
        Access::deny("Add a photo from its product's form.")
    }

    pub fn update(_user: &User, _photo: &ProductPhoto) -> Access {
        Access::deny("Change a photo from its product's form.")
    }

    pub async fn delete(user: &User, photo: &ProductPhoto) -> laravel::Result<Access> {
        if !user.is_admin() {
            return Ok(Access::deny("Only an admin deletes a photo."));
        }
        let path = format!("products/{}", photo.name);
        let shown = Product::query()
            .filter(Product::images.json_contains(path.as_str()))
            .exists()
            .await?;
        Ok(match shown {
            true => Access::deny(
                "A product shows this photo: remove it from the product first.",
            ),
            false => Access::allow(),
        })
    }
}
# fn main() {}
```

Register with `.resource::<ProductPhotoResource>()`. The store's row type supplies default names: `ProductPhoto` gives **Product photos** at `product-photos`, unless overridden. A singleton registration can retain a client or disk across requests.

## What the resource keeps

Policies guard reads and writes through `view_any`, `create`, `update`, `delete` and, with `view = true`, `view`. Field and resource rules validate values before the store receives them. Field errors returned by the store display on the form.

Edits carry versions and use the conflict dialog. Record, bulk and header actions retain their authorization. Writes dispatch record events with form-field changes; the [activity log](../realtime-and-collaboration/activity-log.md) records them unless `without_activity_log` is set.

Store calls don't share a database transaction. Bulk operations process records individually, and an all-or-nothing bulk action fails its run.

## Choose the pages

The list is always present. Omit other pages with `without_create_page`, `without_edit_page` and `without_view_page`. Omitted pages answer `404` and disappear from page links and default actions.

Defaults follow capabilities: rows offer Edit when its page exists and Delete when supported; bulk delete is available when the store deletes. Record headers include the available View, Edit and Delete actions.

Keys are text in URL helpers: `ProductPhotoResource::url(ResourcePage::Edit("aria-front.jpg"))`. [Link to a resource's pages](linking.md) covers page variants.

## What a store's resource can't use

The supported macro arguments are listed in [`#[halogen::resource]`](resource-attribute.md#a-resource-over-a-store). Declare `form` and `table`; optional functions are `infolist`, `rules`, `record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`.

Model-dependent options and functions fail compilation. They include tenancy declarations, nested or simple resources, soft deletes, explicit model version columns, extra inputs, database transactions, projection opt-outs, discussions, query hooks, lifecycle hooks, replacements, imports, exports, managers, sub-navigation and widgets. A rejected declaration reports its dependency:

```text
`soft_deletes` needs a model's deletion time, which a store-backed resource has none of: remove it
```

List and Create header functions, navigation badges, custom query methods, save redirects and notifications are also excluded. Store records don't serve as relationship options.

Boot checks page and action capabilities, links to omitted pages, unsupported sort/search/filter choices, and stable key sorting. Unique fields require a model table and are rejected. A field named `version` conflicts with the enabled version check. Tables can't use model-query features such as tabs, groups or cursor pagination.

## Check a store against the contract

`store_problems::<User, S>(owner, uses, &table)` returns the same configuration problems the resource checks at boot.

Use `assert_store_conforms` to exercise the store's behavior. Supply all keys visible to a user and fixtures for its supported operations:

```rust,no_run,test_harness {title="tests/photos.rs"}
# use app::*;
# mod stores {
#     use std::cmp::Ordering;
#
#     use halogen::store::{Capability, RecordStore};
#     use halogen::table::{SortDirection, SourcePage, SourceQuery, TableSource};
#     use laravel::container::singleton;
#     use laravel::storage::{self, Disk};
#     use laravel::stream::TryStreamExt;
#     use serde::Serialize;
#
#     use crate::models::User;
#
#     /// A product photo, named by its file name in the `public` disk's `products/` folder.
#     #[derive(Debug, Clone, PartialEq, Serialize, halogen::Row)]
#     pub struct ProductPhoto {
#         #[row(key)]
#         pub name: String,
#         /// The file's size, in bytes.
#         pub size: i64,
#     }
#
#     /// The photos that the product form's uploads keep in the `public` disk's `products/` folder.
#     #[derive(Debug, Default)]
#     pub struct ProductPhotos;
#
#     #[singleton]
#     async fn product_photos() -> laravel::Result<ProductPhotos> {
#         Ok(ProductPhotos)
#     }
#
#     /// The photo named `name`, or `None` when no file of the folder has that name.
#     async fn photo(disk: &Disk, name: &str) -> laravel::Result<Option<ProductPhoto>> {
#         if name.is_empty() || name.starts_with('.') || name.contains(['/', '\\']) {
#             return Ok(None);
#         }
#         let path = format!("products/{name}");
#         if disk.missing(&path).await? {
#             return Ok(None);
#         }
#         let size = i64::try_from(disk.size(&path).await?)?;
#         Ok(Some(ProductPhoto { name: name.to_owned(), size }))
#     }
#
#     impl TableSource<User> for ProductPhotos {
#         type Row = ProductPhoto;
#
#         const SORTABLE: &'static [&'static str] = &["name", "size"];
#         const SEARCHABLE: bool = true;
#
#         async fn records(&self, query: &SourceQuery, _user: &User) -> laravel::Result<SourcePage<ProductPhoto>> {
#             let disk = storage::disk("public")?;
#             let paths: Vec<String> = disk.files("products").try_collect().await?;
#             let mut photos = Vec::with_capacity(paths.len());
#             for path in &paths {
#                 if let Some(photo) = photo(&disk, path.trim_start_matches("products/")).await? {
#                     photos.push(photo);
#                 }
#             }
#             if let Some(search) = &query.search {
#                 let search = search.to_lowercase();
#                 photos.retain(|photo| photo.name.to_lowercase().contains(&search));
#             }
#             photos.sort_by(|a, b| {
#                 let by_levels = query.sort.iter().fold(Ordering::Equal, |order, &(field, direction)| {
#                     let by = match field {
#                         "size" => a.size.cmp(&b.size),
#                         _ => a.name.cmp(&b.name),
#                     };
#                     order.then(if direction == SortDirection::Desc { by.reverse() } else { by })
#                 });
#                 by_levels.then_with(|| a.name.cmp(&b.name))
#             });
#             let total = u64::try_from(photos.len())?;
#             let rows = photos
#                 .into_iter()
#                 .skip(usize::try_from(query.offset())?)
#                 .take(usize::try_from(query.per_page)?)
#                 .collect();
#             Ok(SourcePage { rows, total: Some(total) })
#         }
#     }
#
#     impl RecordStore<User> for ProductPhotos {
#         const CAPABILITIES: &'static [Capability] = &[Capability::Find, Capability::Delete];
#
#         async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<ProductPhoto>> {
#             photo(&storage::disk("public")?, key).await
#         }
#
#         async fn delete(&self, key: &str, _user: &User) -> laravel::Result<()> {
#             let disk = storage::disk("public")?;
#             if photo(&disk, key).await?.is_none() {
#                 return Err(laravel::abort(404));
#             }
#             disk.delete(&format!("products/{key}")).await
#         }
#     }
# }
use app::models::User;
use halogen::testing::prelude::*;
use laravel::storage;
use laravel::testing::prelude::*;

use crate::stores::{ProductPhoto, ProductPhotos};

#[laravel::test]
async fn the_photo_store_conforms(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    public.put("products/aria-front.jpg", "the front").await?;
    public.put("products/aria-side.jpg", "the left").await?;
    public.put("products/nova-front.jpg", "the speaker").await?;
    public.put("logo.svg", "the shop's logo").await?;
    let admin = User::factory().create().await?;

    let fixtures =
        StoreFixtures::new(&admin, ["aria-front.jpg", "aria-side.jpg", "nova-front.jpg"])
            .search("aria", ["aria-front.jpg", "aria-side.jpg"])
            .sort(ProductPhoto::size)
            .outside("../logo.svg");
    assert_store_conforms::<ProductPhotos, _>(&app, fixtures).await
}
```

| Fixture | Check |
|---|---|
| `new(&user, keys)` | Stable pages of two; no missing or duplicate records; lookup by key |
| `search(search, keys)` | Exact expected search results |
| `sort(field)` | Both directions with stable key tie-breaking; fixtures must include a tie |
| `outside(key)` | Neither list nor find an inaccessible key |
| `create(data)` | Create, find and list the result |
| `update(key, data)` | Refuse a stale version, then accept the current version |

Provide search, create and update fixtures when the store supports those operations. Stores with deletion support then remove the records created or updated by the test. Failures identify the store and contract step.

[Test resource pages and writes](../testing/resources.md) covers the resource itself, using row keys as text.

## See also

- How-to: [Build a table over other data](../tables/client-side.md)
- How-to: [Replace a write](replacing-writes.md)
- How-to: [Handle concurrent edits](stale-saves.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
