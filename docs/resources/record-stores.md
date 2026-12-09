---
title: Build a resource over other data
description: Give records that no model reads, such as a disk's files, a list and pages in the panel through a record store, under the same policy and checks.
type: how-to
related:
  - tables/client-side
  - resources/replacing-writes
  - resources/stale-saves
  - testing/resources
prerequisites:
  - core-concepts/writes
---

List the product photos on the `public` disk, which no table holds, and let an admin delete the ones no product shows, with the panel's policy, events and log around every write.

Before you start: a record store is a [`TableSource`](../tables/client-side.md) that can also find and write its records, so read how a table lists rows that don't come from a model first.

## Describe the records

A store's record is a struct that derives `halogen::Row`, whose fields the table's columns, the form's fields and the infolist's entries bind to, typed as a model's columns are. The field marked `#[row(key)]` names the record in URLs: a string as it is, a number as its text.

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

The store lists the records page by page, as any table source does, and declares what it can sort, search and filter by in `SORTABLE`, `SEARCHABLE` and `FILTERABLE`. It ends every sort with the key, so a record never shows on two pages, or on none: a store that can't sort by its key fails the boot.

Every method receives the user, so a store reaches only the records that the user may see, and a key outside them is a record it doesn't find. In a panel with [tenants](../panels/tenancy.md), a store whose records belong to a tenant reads the request's tenant with `halogen::tenancy::key` in each method, and treats another tenant's record as one it doesn't find. The photos belong to the whole shop, so this store reads no tenant.

## Say what the store can do

Besides listing, a store implements the methods that its `CAPABILITIES` name. A method it doesn't name fails when it's called, and the boot checks that every page and action of the resource has the capability it needs.

| Method | Capability | Does |
|---|---|---|
| `find(key, user)` | `Capability::Find` | The record whose key is `key`, or `None`. A View page, an edit page and every record action need it. |
| `create(data, user)` | `Capability::Create` | Creates a record from the form's valid values, a `FormData` of the record, and returns it |
| `update(key, version, data, user)` | `Capability::Update` | Writes the form's valid values over the record and returns `Stored::Saved` with it, or `Stored::Stale` with the record as it is, writing nothing, when its version differs from `version` |
| `delete(key, user)` | `Capability::Delete` | Deletes the record |

`version(record)` gives a record's version, such as its modification time or a hash of its contents, which an edit page holds and an update receives back, so a save that another save overtook writes nothing, as a model's [stale save](stale-saves.md) does. A store whose records have no version returns `None`, and the resource then compares a hash of the edit page's record.

## Put the store in the panel

`store = ..` in place of `model = ..` makes a resource over the store. The store's record is the resource's model. Each request takes the store from the application's container, so register it once, as the `#[singleton]` above does: a store that holds a client or a disk is built once.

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

Register it as any other resource, with `.resource::<ProductPhotoResource>()` in the panel. Its labels derive from the record's type, so `ProductPhoto`'s records are "product photos" at `product-photos` until `slug` and the labels say otherwise.

## What the resource keeps

The resource keeps what a model's resource guarantees around each read and write:

- the policy authorizes every read and write, with `view_any`, `create`, `update`, `delete`, and `view` with `view = true`;
- the form's fields and the resource's `rules` validate the input before the store's `create` or `update` receives it, and an error the store returns, such as an `InvalidInput`, shows under its fields;
- a save sends the record's version, and a stale one opens the conflict dialog;
- every write dispatches its write event with the changes to the form's fields, and the [activity log](../realtime-and-collaboration/activity-log.md) records it unless the resource sets `without_activity_log`;
- record actions, bulk actions and the header actions run under the policy and their own `authorize`, on the record that the store finds.

A store holds no database transaction, so each of its calls is a write of its own: a bulk action runs on the records one at a time, and an all-or-nothing bulk action fails its run.

## Choose the pages

The resource has a list, and a Create, an edit and a View page unless `without_create_page`, `without_edit_page` or `without_view_page` leaves one out. A page left out answers `404`, and nothing links to it. The default actions follow the pages and the store: each row holds **Edit** when there is an edit page and **Delete** when the store deletes, the selection bar holds the bulk delete when the store deletes, and the record pages' headers hold what exists of **View**, **Edit** and **Delete**.

`ProductPhotoResource::url(ResourcePage::Edit("aria-front.jpg"))` builds a page's URL from the record's key as text (see [Link to a resource's pages](linking.md)).

## What a store's resource can't use

The macro takes the arguments of a model's resource that don't stand on a model, and the three page opt-outs, all listed in [`#[halogen::resource]`](resource-attribute.md#a-resource-over-a-store). Its block declares `form` and `table`, and may declare `infolist`, `rules`, `record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`.

What stands on a model fails to compile, with an error that says what it needs: `model` beside `store`, `version`, `input`, `parent`, `soft_deletes`, `simple`, `database_transactions`, `without_projection`, `discussions`, the global search's arguments, a `query`, the hooks, the replaced writes, an export or an import, relation managers, a sub-navigation, widgets, a navigation badge, the list's and the create page's header actions, a save's redirects and toasts, and a `#[filter]`, `#[search]` or `#[sort]` method:

```text
`soft_deletes` needs a model's deletion time, which a store-backed resource has none of: remove it
```

The panel doesn't boot, and names the resource and the store, when:

- a page or an action needs a capability the store doesn't name, such as an edit page over a store that doesn't update, with the opt-out that leaves the page out;
- `EditAction` or `ViewAction` opens a page that the resource leaves out;
- the store doesn't sort by its key, or the table sorts, searches or filters in a way the store doesn't;
- a field is `unique`, which only a model's table can check, or is named `version` while the version check holds;
- the table has tabs, groups or cursor pagination, which narrow, order and page a model's query.

A store's records aren't another resource's relationship options, and a resource over a store has no relation managers, global search, export, import or navigation badge.

## Check a store against the contract

`halogen::store::store_problems::<User, S>(owner, uses, &table)` lists what a resource that does what `uses` says with the store `S` needs that `S` can't do, each as a sentence. The resource runs the same check as it boots.

In a test, `assert_store_conforms` holds a store to the contract a resource relies on. `StoreFixtures` names, as one user sees the store, the keys of every record it holds for them, and what the test tries:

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

| `StoreFixtures` | What the store must do |
|---|---|
| `new(&user, keys)` | List those records and no others, over pages of two that repeat none and miss none, in the same order on every read, and find each by its key |
| `.search(search, keys)` | Find those records for the search, and no others; a store that searches needs it |
| `.sort(field)` | Order the records by the field both ways, ties by their key; at least two records must tie |
| `.outside(key)` | Neither list nor find the record of a key outside the user's reach |
| `.create(data)` | Create a record that it then finds and lists; a store that creates needs it |
| `.update(key, data)` | Refuse an update with a version that isn't the record's as `Stored::Stale`, writing nothing, then save one with its own |

A store that deletes then deletes the records the test created or updated, and neither finds nor lists them afterwards. The kit panics at the first step the store fails, naming the store and the step. The resource itself is tested as any resource is, by its record's key as text; see [Test resource pages and writes](../testing/resources.md).

## See also

- How-to: [Build a table over other data](../tables/client-side.md)
- How-to: [Replace a write](replacing-writes.md)
- How-to: [Handle concurrent edits](stale-saves.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
