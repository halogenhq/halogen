---
title: Build a resource over other data
description: Implement a record store for external data with typed rows, declared capabilities, policy checks and versioned writes.
type: how-to
related:
  - tables/custom-data
  - resources/replacing-writes
  - resources/stale-saves
  - testing/resources
prerequisites:
  - concepts/writes
---

Use a record store to give external data a resource workflow with typed rows, form validation and policy checks.

Start with [custom table data](../tables/custom-data.md). A `RecordStore` extends `TableSource` with explicit lookup and write capabilities. [The life of a write](../concepts/writes.md) explains the resource behaviour retained around those calls.

## Define rows and accessible operations

This store manages product photos under one storage folder:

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

Derive `Row` and mark the route key with `#[row(key)]`. Declare sorting, search and filtering support on the source. Include the key in supported sorts and use it to break ties; boot rejects stores unable to sort by their key.

Every operation receives the user and must enforce its own record boundary, including direct key lookups. Tenant-aware stores must use the identified tenant in every operation. This example's photos are shared across the shop.

## Declare capabilities

| Capability | Method | Contract |
|---|---|---|
| `Find` | `find(key, user)` | Accessible row or `None`. |
| `Create` | `create(data, user)` | Created row from validated data. |
| `Update` | `update(key, version, data, user)` | `Stored::Saved` or `Stored::Stale` without writing. |
| `Delete` | `delete(key, user)` | Deletes the accessible row. |

List implemented operations in `CAPABILITIES`. Unsupported methods return errors if called; boot checks exposed pages and actions against the declared set.

`version(record)` supplies an external revision. Compare it atomically with the write in `update`; a preflight read alone can't prevent races. Without a token, Halogen checks an edit-projection hash before invoking update.

## Register the resource

Use `store` in place of `model` and make the store available through the container:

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

Register `ProductPhotoResource` on the panel. Row names derive default slugs and labels under the same naming rule as models. A singleton can retain a client or disk handle.

Policies protect pages and writes. Field and resource rules validate data before the store call. Store field errors return to the form. Versions use the normal merge dialog, and record/bulk/header actions retain authorization.

## Match exposed pages to storage

The list always exists. `without_create_page`, `without_edit_page` and `without_view_page` remove routes and default links. Default row actions follow the remaining pages and capabilities.

Stores don't share a database transaction. Bulk operations process individual records; all-or-nothing bulk mode fails its run. Store resources reject model-specific operations such as soft deletes, relationship management, replacement writes and resource widget hooks. The macro reports invalid declarations:

```text
`soft_deletes` needs a model's deletion time, which a store-backed resource has none of: remove it
```

Boot also checks source capabilities against table controls and enabled operations. Remove the unsupported control or implement and declare the capability.

## Check the store contract

Use fixtures containing accessible and inaccessible keys, search expectations and sort columns:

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

`assert_store_conforms` checks the declared source and store behaviour, including key ordering and unsupported operations. A store with delete support cleans up records written by contract checks. [Resource assertions](../testing/resources.md) then exercise the pages using text keys.


## See also

- How-to: [Handle concurrent edits](stale-saves.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
