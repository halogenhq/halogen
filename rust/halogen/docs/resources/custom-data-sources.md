# Custom Data Sources

Build a resource over files, an API or any other data that isn't a model in your application.

## Introduction

A resource usually reads a model from your database. But some records are elsewhere, such as product photos on a disk or customers in another system. You may write a record store for them, which tells Halogen how to list, find and change the records.

The resource then works like any other, with a list, pages, actions and a policy. If you only need a read-only table on a page, use a [table with custom data](../tables/custom-data.md).

This page builds a **Photos** list over the files that the product form uploads.

## Writing a record store

A store has a row type and a few functions.

This one lists the photos in the `products/` folder, finds one by its name and deletes it:

```rs title="src/stores/product_photos.rs"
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
    Ok(Some(ProductPhoto {
        name: name.to_owned(),
        size,
    }))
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
        Ok(SourcePage::new(rows).total(total))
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
```

### Choosing the key

Each record needs a key that never changes and that no other record has. Addresses and actions use it to name the record. The photos use their file name.

Mark the key with `#[row(key)]`.

:::warning
The key comes from the address, so check it before you use it. This store refuses a name with a slash. Otherwise, a request could read or delete a file outside the folder.
:::

### Listing the records

`records` returns one page of rows. The query has the search text, the sort, the filters and the page that the user asked for. Your store has to apply them, in this order:

1. Keep the rows that match the search and the filters.
2. Sort them. End with the key, so rows with equal values stay in the same order on every page.
3. Take the page, starting at `query.offset()`.

A date filter asks for a range, such as the last seven days. Use `query.period("taken_at")` to get its first and last moment in the panel's time zone. An end that the user left open is `None`.

Then tell Halogen what the store can do. List the columns it can sort in `SORTABLE` and those it can filter in `FILTERABLE`. Set `SEARCHABLE` to `true` if it can search. If the table asks for more, the panel doesn't start.

Return the total number of matches if you know it. Without a total, your team sees Previous and Next instead of page numbers.

### Finding a record

`find` returns one record by its key. The View page, the Edit page and the actions on a row all need it. If there's no such record, or the user may not see it, return `None`. The response is then `404`.

### Deleting a record

`delete` removes the record with this key. Without it, there are no **Delete** buttons.

:::warning
Halogen can't add a scope to your store. If a user or a [tenant](../users/tenancy.md) may only see some records, check that in every function that reads or writes.
:::

## Adding the resource

Name the store in `#[halogen::resource]` and implement `StoreHooks` instead of `ResourceHooks`. Register the store with the container, as `#[singleton]` does in the first example:

```rs title="src/admin/resources/photos.rs" preview="The Photos list with file names and sizes in bytes, the largest first."
use halogen::Icon;
use halogen::table::{SortDirection, Table, TextColumn};
use laravel::auth::{Access, policy};

use crate::admin::Department;
use crate::models::{Product, User};
use crate::stores::{ProductPhoto, ProductPhotos};

/// The photos that the product form uploads, which arrive and change through that
/// form.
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
impl halogen::StoreHooks for ProductPhotoResource {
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

/// The whole team browses the photos, and an admin deletes those that no product
/// shows.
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

    pub async fn delete(
        user: &User,
        photo: &ProductPhoto,
    ) -> laravel::Result<Access> {
        if !user.is_admin() {
            return Ok(Access::deny("Only an admin deletes a photo."));
        }
        let path = format!("products/{}", photo.name);
        let shown = Product::query()
            .filter(Product::images.json_contains(path.as_str()))
            .exists()
            .await?;
        Ok(if shown {
            Access::deny(
                "A product shows this photo: remove it from the product first.",
            )
        } else {
            Access::allow()
        })
    }
}
```

Your team adds photos on the product form, so this resource only needs a list. Use `without_create_page`, `without_edit_page` and `without_view_page` to leave them out.

By default, each row has a menu with **Edit** and **Delete**, and selected rows have **Delete**. Halogen leaves out what your store or your pages don't support, so this menu only has **Delete**.

If you keep a page, the store must support it. Create and Edit need a form too. Halogen checks this when the panel starts.

The [navigation](index.md), [lifecycle hooks](lifecycle-hooks.md), [table widgets](../widgets/dashboards.md#table-widgets) and notifications work as they do for a model. Only a widget's `scope` doesn't, because it changes a model's query. You may also open the resource to [AI clients](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). They read and write through your store too.

## Creating and updating records

If the data can change, the store may write it too. This store keeps the notices of a website in a table that belongs to another application:

```rs title="src/stores/notices.rs"
impl RecordStore<User> for Notices {
    const CAPABILITIES: &'static [Capability] = &[
        Capability::Find,
        Capability::Create,
        Capability::Update,
        Capability::Exists,
    ];

    async fn find(&self, key: &str, _user: &User) -> laravel::Result<Option<Notice>> {
        let row = db::table("storefront_notices")
            .select(["key", "body", "revision"])
            .filter(col("key").eq(key))
            .first::<(String, String, i64)>()
            .await?;
        Ok(row.map(notice))
    }

    async fn create(
        &self,
        data: FormData<Notice>,
        _user: &User,
    ) -> laravel::Result<Notice> {
        let created = Notice {
            key: str::ulid().to_string(),
            body: data.get(Notice::body).unwrap_or_default(),
            revision: 1,
        };
        db::table("storefront_notices")
            .insert(values! {
                key: &created.key,
                body: &created.body,
                revision: created.revision,
            })
            .await?;
        Ok(created)
    }

    fn version(&self, notice: &Notice) -> Option<String> {
        Some(notice.revision.to_string())
    }

    async fn update(
        &self,
        key: &str,
        version: Option<&str>,
        data: FormData<Notice>,
        user: &User,
    ) -> laravel::Result<Stored<Notice>> {
        // Revisions start at 1, so a version that isn't one matches none.
        let revision: i64 = version
            .and_then(|version| version.parse().ok())
            .unwrap_or_default();
        let body: String = data.get(Notice::body).unwrap_or_default();
        let written = db::table("storefront_notices")
            .filter(col("key").eq(key))
            .filter(col("revision").eq(revision))
            .update(values! { body: body, revision: revision + 1 })
            .await?;
        let current = self
            .find(key, user)
            .await?
            .ok_or_else(|| laravel::abort(404))?;
        Ok(if written == 0 {
            Stored::Stale(current)
        } else {
            Stored::Saved(current)
        })
    }

    async fn exists(&self, key: &str) -> laravel::Result<bool> {
        db::table("storefront_notices")
            .filter(col("key").eq(key))
            .exists()
            .await
    }
}
```

Name what the store supports in `CAPABILITIES`. The values are `Find`, `Create`, `Update`, `Delete` and `Exists`. A `version` needs no entry.

The functions that create and update receive data that the form has validated. They return the record as it is after the write.

### Refusing a stale save

Two people may edit the same notice at once. Without a check, the second save would replace the first one, and nobody would notice.

If your records have a revision or a modification time, return it from `version`. The Edit page sends it back with the save. Compare it in the same step as the write, as the example does with a condition on the update.

If it doesn't match, or it isn't a version that your store could have given, write nothing and return `Stored::Stale` with the current record. Your team then sees [what changed](editing-records.md#stale-saves).

If the store has no version, Halogen compares the form's values before it calls your function. That catches most cases, but not a change made during the call. To turn the check off, use `without_version_check`. The last save then wins.

### Handling a failed write

A store writes outside the panel's database transaction. This changes two things:

- An error in a hook that runs after the write doesn't undo it. Check what you need in a hook that runs before it.
- A bulk action writes each record on its own. If one fails, the others stay written.

### Telling a deleted record from a private one

If the panel has an [activity log](activity-log.md), add `exists`. It says whether the key exists, whoever may see it. The log can then show the entries of a deleted record. Without it, the log leaves out every entry whose record the reader can't find.

## Testing the store

Halogen has a test that checks a store against these rules. Give it a few keys that exist and tell it what a search should find:

```rs title="tests/photos.rs"
use app::models::User;
use halogen::testing::{StoreFixtures, assert_store_conforms};
use laravel::storage;
use laravel::testing::prelude::*;

use crate::stores::{ProductPhoto, ProductPhotos};

#[laravel::test]
async fn the_photo_store_conforms(app: Application) -> laravel::Result<()> {
    let public = storage::fake("public")?;
    public.put("products/aria-front.jpg", "the front").await?;
    public.put("products/aria-side.jpg", "the right").await?;
    public.put("products/nova-front.jpg", "the speaker").await?;
    public.put("logo.svg", "the shop's logo").await?;
    let admin = User::factory().create().await?;

    let fixtures = StoreFixtures::new(
        &admin,
        ["aria-front.jpg", "aria-side.jpg", "nova-front.jpg"],
    )
    .search("aria", ["aria-front.jpg", "aria-side.jpg"])
    .sort(ProductPhoto::size)
    .outside("../logo.svg");
    assert_store_conforms::<ProductPhotos, _>(&app, fixtures).await
}
```

It checks that every key can be found and that each page has the right rows in a steady order. You may tell it more about your store:

- `search` takes a text and the keys it should find.
- `sort` takes a column in which at least two records have the same value.
- `outside` names a key that the store must refuse.
- `create` and `update` take the values to save, if the store writes.

:::warning
If the store can delete, the test deletes a record. It takes the one it wrote, or the first key you gave when it wrote none. Only run it on test data.
:::

## What a custom source can't do

These features read or write a model's table, so a resource over a store doesn't have them:

- a query scope, a tenant's ownership and a version column, which the store handles itself
- [lenses](lenses.md), [soft deletes](deleting-records.md) and reordering
- [relation managers](managing-relationships.md) and [nesting under a parent](nested-resources.md)
- [global search](global-search.md)
- [imports](importing.md) and [exports](exporting.md)
- tabs, groups and cursor pagination in the table
- a plugin's field that keeps its value outside the record

The panel also refuses a column search, a filter or a named sort that changes a model's query, and a `unique` rule. Check a unique value in `create` and `update` instead. A field can't be called `version` while the check for stale saves is on.

## Available methods

These functions make up a record store and connect it to a resource.

| Option | Method | Does |
|---|---|---|
| List | `TableSource::records` | Return one page of rows. |
| List options | `SORTABLE`, `SEARCHABLE`, `FILTERABLE` | Say what the list can sort, search and filter. |
| Date filter | `SourceQuery::period` | Read the range that a date filter asks for. |
| Key | `#[row(key)]` | Name the field that identifies a record. |
| Find | `find` | Return a record by its key. |
| Create | `create` | Add a record. |
| Update | `update`, `Stored` | Write a record or report a stale save. |
| Delete | `delete` | Remove a record. |
| Version | `version` | Return a record's revision. |
| Existence | `exists` | Say whether a key exists for anyone. |
| Supported writes | `CAPABILITIES` | Say which functions the store has. |
| Resource | `store`, `StoreHooks` | Build a resource over the store. |
| Pages | `without_create_page`, `without_edit_page`, `without_view_page` | Leave out a page. |
| Stale saves | `without_version_check` | Save without comparing versions. |
| Clients | `ai`, `api` | Open the resource to AI clients and scripts. |
| Test | `assert_store_conforms`, `StoreFixtures` | Check the store against these rules. |
