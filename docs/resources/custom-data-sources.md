---
title: Custom Data Sources
description: Build a resource over files, an API or any other data that isn't a model in your application.
type: how-to
related:
  - resources/index
  - resources/lifecycle-hooks
  - resources/activity-log
  - tables/custom-data
---

## Introduction

A resource usually reads a model. Some records live elsewhere, such as product photos on a disk or customers in another system. You may write a record store for them. It tells Halogen how to list and find the records, and how to change them if that's possible.

The resource then works like any other, with a list, pages, actions and a policy. If you only need a read-only table on a page, use a [table with custom data](../tables/custom-data.md).

This page builds a **Photos** list over the files that the product form uploads.

## Writing a record store

A store has a row type and a few functions. This one lists the photos in the `products/` folder, finds one by its name and deletes it:

::include[../../rust/examples/shop/src/stores/product_photos.rs#resources/record-stores/1]{meta='title="src/stores/product_photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/stores/product_photos.go#resources/record-stores/1]{meta='title="stores/product_photos.go"'}

### Choosing the key

Each record needs a key that never changes and that no other record has. It identifies the record in URLs and actions. The photos use their file name.

:::rust
Mark the key with `#[row(key)]`.
:::

:::go
You name the key later, when you create the resource.
:::

:::warning
The key comes from the URL, so check it before you use it. This store refuses a name with a slash. Otherwise, a request could read or delete a file outside the folder.
:::

### Listing the records

:rust[`records`]:go[`Records`] returns one page of rows. The query has the search text, the sort, the filters and the page that the user asked for. Your store has to apply them, in this order:

1. Keep the rows that match the search and the filters.
2. Sort them. End with the key, so rows with equal values stay in the same order on every page.
3. Take the page, starting at :rust[`query.offset()`]:go[`q.Offset()`].

Tell Halogen what the store can do:go[ by returning it from `Capabilities`]. List the columns it can sort in :rust[`SORTABLE`]:go[`Sortable`] and those it can filter in :rust[`FILTERABLE`]:go[`Filterable`]. Set :rust[`SEARCHABLE`]:go[`Searchable`] to `true` if it can search. If the table asks for more, the panel doesn't start.

Return the total number of matches if you know it. Without a total, your team sees Previous and Next in place of page numbers.

:::go
In that case, return up to `q.Limit()` rows. The extra row tells Halogen that there's another page.
:::

### Finding a record

:rust[`find`]:go[`Find`] returns one record by its key. The View page, the Edit page and the actions on a row all need it. If there's no such record, or the user may not see it, return :rust[`None`]:go[`nil`]. The response is then `404`.

### Deleting a record

:rust[`delete`]:go[`Delete`] removes the record with this key. Add it if your team may delete records, because the **Delete** buttons need it.

:::warning
Halogen can't add a scope to your store. If a user or a [tenant](../users/tenancy.md) may only see some records, check that in every function that reads or writes.
:::

## Adding the resource

:::rust
Name the store in `#[halogen::resource]` and implement `StoreHooks` in place of `ResourceHooks`. Register the store with the container, as `#[singleton]` does in the first example:
:::

:::go
Pass the store and its key to `NewStoreResource`, and register the result on the panel:
:::

::include[../../rust/examples/shop/docs/resources-data/src/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs" preview="The Photos list with file names and sizes in bytes, the largest first."'}

::include[../../go/examples/shop/docs/resources/record-stores/admin/photos.go#resources/record-stores/2]{meta='title="admin/photos.go"'}

By default, each row has a menu with **Edit** and **Delete**, and selected rows have **Delete**. Halogen leaves out what your store or your pages don't support. This resource has no Edit page, so its menu holds **Delete** alone.

A photo arrives through the product form, so this resource has no pages of its own. Use :rust[`without_create_page`]:go[`WithoutCreatePage`], :rust[`without_edit_page`]:go[`WithoutEditPage`] and :rust[`without_view_page`]:go[`WithoutViewPage`] to leave them out.

If you keep a page, the store must support it. Create and Edit need a form too. Halogen checks this when the panel starts.

The [navigation](index.md), [lifecycle hooks](lifecycle-hooks.md), widgets and notifications work as they do for a model. You may also open the resource to [AI clients](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). They read and write through your store, like the panel's pages.

## Creating and updating records

If the data can change, the store may write it too. This store keeps the notices of a website in a table that belongs to another application:

::include[../../rust/examples/shop/docs/resources-data/src/record_stores.rs#resources/custom-data-sources/write]{meta='title="src/stores/notices.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/notices/notices.go#resources/custom-data-sources/write]{meta='title="stores/notices.go"'}

:::rust
Name what the store supports in `CAPABILITIES`. The values are `Find`, `Create`, `Update`, `Delete` and `Exists`. A `version` needs no entry.
:::

:::go
Halogen sees which functions the store has, so you don't list them.
:::

Both functions receive data that the form has validated. They return the record as it is after the write.

### Refusing a stale save

Two people may edit the same notice at once. Without a check, the second save would replace the first one unnoticed.

If your records have a revision or a modification time, return it from :rust[`version`]:go[`Version`]. The Edit page sends it back with the save. Compare it in the same step as the write, as the example does with a condition on the update. If it doesn't match, or it isn't a version that your store could have given, write nothing and return :rust[`Stored::Stale` with the current record]:go[the current record with `Stale` set to `true`]. Your team then sees [what changed](editing-records.md#stale-saves).

If the store has no version, Halogen compares the form's values before it calls your function. That catches most cases, but not a change made during the call. You may turn the check off using :rust[`without_version_check`]:go[`WithoutVersionCheck`].

### Handling a failed write

A store writes outside the panel's database transaction. This changes two things:

- An error in a hook that runs after the write doesn't undo it. Check what you need in a hook that runs before it.
- A bulk action writes each record on its own. If one fails, the others stay written.

:::go
For the same reason, an action on a store can't be `Atomic`. An `Undoable` action needs a store that can update, so that Halogen can put the values back.
:::

### Telling a deleted record from a private one

If the panel has an [activity log](activity-log.md), add :rust[`exists`]:go[`Exists`]. It says whether the key exists, whoever may see it. The log can then show the entries of a deleted record. Without it, the log leaves out every entry whose record the reader can't find.

## Testing the store

Halogen has a test that checks a store against these rules. Give it a few keys that exist and tell it what a search should find:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/4]{meta='title="tests/photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/tests/photos_test.go#resources/record-stores/4]{meta='title="tests/photos_test.go"'}

It checks that every key can be found and that each page has the right rows in a steady order. :rust[`search`]:go[`Search`] takes a text and the keys it should find. :rust[`sort`]:go[`Sort`] takes a column in which at least two records have the same value. :rust[`outside`]:go[`Outside`] names a key that the store must refuse. If the store writes, add :rust[`create` and `update`]:go[`Create` and `Update`] with the values to save.

:::warning
If the store can delete, the test deletes a record. It takes the one it wrote, or the first key you gave when it wrote none. Run it on test data only.
:::

## What a custom source can't do

These features read or write a model, so a resource over a store doesn't have them:

- a query scope, a tenant's ownership and a version column, which the store handles itself
- [lenses](lenses.md), [soft deletes](deleting-records.md) and reordering
- [relation managers](managing-relationships.md) and [nesting under a parent](nested-resources.md)
- [global search](global-search.md)
- [imports](importing.md) and [exports](exporting.md)
- tabs, groups and cursor pagination in the table
- a plugin's field that keeps its value outside the record

:::rust
The panel also refuses a column search, a filter or a named sort that changes a model's query, and a `unique` rule. Check a unique value in `create` and `update` instead. A field can't be called `version` while the check for stale saves is on.
:::

:::go
The form can't edit a related record either, or repeat related records. A repeater over a list in the record itself works.

A row type with a `form.Secret` field isn't allowed either, because the store would send the secret to the browser.
:::

## Available methods

These functions make up a record store and connect it to a resource.

| Option | Rust | Go | Does |
|---|---|---|---|
| List | `TableSource::records` | `Records` | Return one page of rows. |
| List options | `SORTABLE`, `SEARCHABLE`, `FILTERABLE` | `Capabilities` | Say what the list can sort, search and filter. |
| Key | `#[row(key)]` | `NewStoreResource` | Name the field that identifies a record. |
| Find | `find` | `StoreFinder.Find` | Return a record by its key. |
| Create | `create` | `StoreCreator.Create` | Add a record. |
| Update | `update`, `Stored` | `StoreUpdater.Update`, `Stored` | Write a record or report a stale save. |
| Delete | `delete` | `StoreDeleter.Delete` | Remove a record. |
| Version | `version` | `StoreVersioner.Version` | Return a record's revision. |
| Existence | `exists` | `StoreExister.Exists` | Say whether a key exists for anyone. |
| Supported writes | `CAPABILITIES` | Read from the store's functions | Say which functions the store has. |
| Resource | `store`, `StoreHooks` | `NewStoreResource` | Build a resource over the store. |
| Pages | `without_create_page`, `without_edit_page`, `without_view_page` | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | Leave out a page. |
| Stale saves | `without_version_check` | `WithoutVersionCheck` | Save without comparing versions. |
| Clients | `ai`, `api` | `AI`, `API` | Open the resource to AI clients and scripts. |
| Test | `assert_store_conforms`, `StoreFixtures` | `AssertStoreConforms`, `NewStoreFixtures` | Check the store against these rules. |
