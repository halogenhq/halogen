---
title: Custom Data Sources
description: Build a resource over files, an API or any other data that isn't a model in your application.
---

## Introduction

A resource usually reads a model from your database. But some records are elsewhere, such as product photos on a disk or customers in another system. You may write a record store for them, which tells Halogen how to list, find and change the records.

The resource then works like any other, with a list, pages, actions and a policy. If you only need a read-only table on a page, use a [table with custom data](../tables/custom-data.md).

This page builds a **Photos** list over the files that the product form uploads.

## Writing a record store

:rust[A store has a row type and a few functions.]:go[A store has a row type and a few functions.]:php[A store gives its records as instances of a model that has no table. The model names the key, and may cast its values:]

:::php
::include[../../php/examples/shop/docs/models/ProductPhoto.php#resources/record-stores/1]{meta='title="app/Models/ProductPhoto.php"'}

The store extends `RecordStore`. The interfaces that it implements say what else it can do.
:::

This one lists the photos in the `products/` folder, finds one by its name and deletes it:

::include[../../rust/examples/shop/src/stores/product_photos.rs#resources/record-stores/1]{meta='title="src/stores/product_photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/stores/product_photos.go#resources/record-stores/1]{meta='title="stores/product_photos.go"'}

::include[../../php/examples/shop/docs/stores/ProductPhotos.php#resources/record-stores/1]{meta='title="app/Stores/ProductPhotos.php"'}

:::php
Laravel's container builds the store, so its constructor may ask for a client of another service.
:::

### Choosing the key

Each record needs a key that never changes and that no other record has. Addresses and actions use it to name the record. The photos use their file name.

:::rust
Mark the key with `#[row(key)]`.
:::

:::go
You name the key later, when you create the resource.
:::

:::php
The key is the model's `$primaryKey`. If it's text, set `$keyType` and `$incrementing` too.
:::

:::warning
The key comes from the address, so check it before you use it. This store refuses a name with a slash. Otherwise, a request could read or delete a file outside the folder.
:::

### Listing the records

:rust[`records`]:go[`Records`]:php[`records`] returns one page of rows. The query has the search text, the sort, the filters and the page that the user asked for. Your store has to apply them, in this order:

1. Keep the rows that match the search and the filters.
2. Sort them. :rust[End with the key, so rows with equal values stay in the same order on every page.]:go[End with the key, so rows with equal values stay in the same order on every page.]:php[The query's sort always ends with the key, so rows with equal values stay in the same order on every page.]
3. Take the page, starting at :rust[`query.offset()`]:go[`q.Offset()`]:php[`$query->offset()`].

A date filter asks for a range, such as the last seven days. Use :rust[`query.period("taken_at")`]:go[`table.Period(ctx, q.Filters["taken_at"])`]:php[`$query->period('taken_at')`] to get its first and last moment in the panel's time zone. An end that the user left open is :rust[`None`]:go[`nil`]:php[`null`].

Then tell Halogen what the store can do:go[ by returning it from `Capabilities`]. List the columns it can sort in :rust[`SORTABLE`]:go[`Sortable`]:php[`sortable`, with the key among them,] and those it can filter in :rust[`FILTERABLE`]:go[`Filterable`]:php[`filterable`]. :rust[Set `SEARCHABLE` to `true` if it can search.]:go[Set `Searchable` to `true` if it can search.]:php[Return `true` from `isSearchable` if it can search.] If the table asks for more, :rust[the panel doesn't start]:go[the panel doesn't start]:php[the panel's test fails].

Return the total number of matches if you know it. Without a total, your team sees Previous and Next instead of page numbers.

:::go
In that case, return up to `q.Limit()` rows. The extra row tells Halogen that there's another page.
:::

:::php
In that case, return up to `$query->limit()` rows. The extra row tells Halogen that there's another page.
:::

### Finding a record

:rust[`find`]:go[`Find`]:php[`find`, of the `FindsRecords` interface,] returns one record by its key. The View page, the Edit page and the actions on a row all need it. If there's no such record, or the user may not see it, return :rust[`None`]:go[`nil`]:php[`null`]. The response is then `404`.

### Deleting a record

:rust[`delete`]:go[`Delete`]:php[`delete`, of the `DeletesRecords` interface,] removes the record with this key. Without it, there are no **Delete** buttons.

:::warning
Halogen can't add a scope to your store. If a user or a [tenant](../users/tenancy.md) may only see some records, check that in every function that reads or writes.
:::

## Adding the resource

:::rust
Name the store in `#[halogen::resource]` and implement `StoreHooks` instead of `ResourceHooks`. Register the store with the container, as `#[singleton]` does in the first example:
:::

:::go
Pass the store and its key to `NewStoreResource`, and register the result on the panel:
:::

:::php
Write a policy for the model, as for any other. It receives the record that the store found:

::include[../../php/examples/shop/docs/app/Stores/ProductPhotoPolicy.php#resources/record-stores/2]{meta='title="app/Policies/ProductPhotoPolicy.php"'}

Then name the store in the resource's `$recordStore`, beside the model, and [register the resource](index.md#registering-the-resource) on the panel:
:::

::include[../../rust/examples/shop/docs/resources-data/src/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs" preview="The Photos list with file names and sizes in bytes, the largest first."'}

::include[../../go/examples/shop/docs/resources/record-stores/admin/photos.go#resources/record-stores/2]{meta='title="admin/photos.go"'}

::include[../../php/examples/shop/docs/app/Stores/PhotoResource.php#resources/record-stores/2]{meta='title="app/Admin/PhotoResource.php"'}

Your team adds photos on the product form, so this resource only needs a list. :rust[Use `without_create_page`, `without_edit_page` and `without_view_page` to leave them out.]:go[Use `WithoutCreatePage`, `WithoutEditPage` and `WithoutViewPage` to leave them out.]:php[Return `false` from `hasCreatePage`, `hasEditPage` and `hasViewPage` to leave them out.]

By default, each row has a menu with **Edit** and **Delete**, and selected rows have **Delete**. Halogen leaves out what your store or your pages don't support, so this menu only has **Delete**.

If you keep a page, the store must support it. Create and Edit need a form too. :rust[Halogen checks this when the panel starts.]:go[Halogen checks this when the panel starts.]:php[The panel's test checks this.]

The [navigation](index.md), [lifecycle hooks](lifecycle-hooks.md), [table widgets](../widgets/dashboards.md#table-widgets) and notifications work as they do for a model. Only a widget's :rust[`scope`]:go[`Scope`]:php[`queryUsing`] doesn't, because it changes a model's query. You may also open the resource to [AI clients](../ai-and-api/resource-access.md) and to the [HTTP API](../ai-and-api/http-api.md). They read and write through your store too.

## Creating and updating records

If the data can change, the store may write it too. This store keeps the notices of a website in a table that belongs to another application:

::include[../../rust/examples/shop/docs/resources-data/src/record_stores.rs#resources/custom-data-sources/write]{meta='title="src/stores/notices.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/notices/notices.go#resources/custom-data-sources/write]{meta='title="stores/notices.go"'}

::include[../../php/examples/shop/docs/stores/Notices.php#resources/custom-data-sources/write]{meta='title="app/Stores/Notices.php"'}

:::rust
Name what the store supports in `CAPABILITIES`. The values are `Find`, `Create`, `Update`, `Delete` and `Exists`. A `version` needs no entry.
:::

:::go
Halogen sees which functions the store has, so you don't list them.
:::

:::php
The interfaces are `FindsRecords`, `CreatesRecords`, `UpdatesRecords`, `DeletesRecords`, `VersionsRecords` and `ChecksExistence`. Each has one method.
:::

The functions that create and update receive :rust[data that the form has validated]:go[data that the form has validated]:php[a model that holds the form's validated values]. They return the record as it is after the write.

:::php
In `update`, `getOriginal` tells you what the record held before the form changed it. To refuse a value, throw a `ValidationException`. Its message appears under the field.
:::

### Refusing a stale save

Two people may edit the same notice at once. Without a check, the second save would replace the first one, and nobody would notice.

If your records have a revision or a modification time, return it from :rust[`version`]:go[`Version`]:php[`version`]. The Edit page sends it back with the save. Compare it in the same step as the write, as the example does with a condition on the update.

If it doesn't match, or it isn't a version that your store could have given, write nothing and :rust[return `Stored::Stale` with the current record]:go[return the current record with `Stale` set to `true`]:php[throw a `StaleSave` with the current record]. Your team then sees [what changed](editing-records.md#stale-saves).

If the store has no version, Halogen compares the form's values before it calls your function. That catches most cases, but not a change made during the call. To turn the check off, :rust[use `without_version_check`]:go[use `WithoutVersionCheck`]:php[return `false` from `hasVersionCheck` on the resource]. The last save then wins.

### Handling a failed write

A store writes outside the panel's database transaction. This changes two things:

- An error in a hook that runs after the write doesn't undo it. Check what you need in a hook that runs before it.
- A bulk action writes each record on its own. If one fails, the others stay written.

:::go
For the same reason, an action on a store can't be `Atomic`. An `Undoable` action needs a store that can update, so that Halogen can put the values back.
:::

:::php
For the same reason, an action on a store can't be `atomic`. An `undoable` action needs a store that can update, so that Halogen can put the values back.
:::

### Telling a deleted record from a private one

If the panel has an [activity log](activity-log.md), add :rust[`exists`]:go[`Exists`]:php[`exists`]. It says whether the key exists, whoever may see it. The log can then show the entries of a deleted record. Without it, the log leaves out every entry whose record the reader can't find.

## Testing the store

Halogen has a test that checks a store against these rules. Give it a few keys that exist and tell it what a search should find:

::include[../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/4]{meta='title="tests/photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/tests/photos_test.go#resources/record-stores/4]{meta='title="tests/photos_test.go"'}

::include[../../php/examples/shop/tests/Samples/ProductPhotosTest.php#resources/record-stores/4]{meta='title="tests/Feature/ProductPhotosTest.php"'}

It checks that every key can be found and that each page has the right rows in a steady order. You may tell it more about your store:

- :rust[`search`]:go[`Search`]:php[`search`] takes a text and the keys it should find.
- :rust[`sort`]:go[`Sort`]:php[`sort`] takes a column in which at least two records have the same value.
- :rust[`outside`]:go[`Outside`]:php[`outside`] names a key that the store must refuse.
- :rust[`create` and `update`]:go[`Create` and `Update`]:php[`create` and `update`] take the values to save, if the store writes.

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

:::rust
The panel also refuses a column search, a filter or a named sort that changes a model's query, and a `unique` rule. Check a unique value in `create` and `update` instead. A field can't be called `version` while the check for stale saves is on.
:::

:::go
The form can't edit a related record or repeat related records. A repeater over a list in the record itself works.

A row type with a `form.Secret` field isn't allowed either, because the store would send the secret to the browser.
:::

:::php
A column or a field can't name a relation of the model, and `unique` isn't allowed. Check a unique value in `create` and `update` instead. A repeater over a list in the record itself works.

The records can't have [discussions or shared rich text](../panels/collaboration.md).
:::

## Available methods

These functions make up a record store and connect it to a resource.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| List | `TableSource::records` | `Records` | `RecordStore::records` | Return one page of rows. |
| List options | `SORTABLE`, `SEARCHABLE`, `FILTERABLE` | `Capabilities` | `sortable`, `isSearchable`, `filterable` | Say what the list can sort, search and filter. |
| Date filter | `SourceQuery::period` | `table.Period` | `SourceQuery::period` | Read the range that a date filter asks for. |
| Key | `#[row(key)]` | `NewStoreResource` | The model's `$primaryKey` | Name the field that identifies a record. |
| Find | `find` | `StoreFinder.Find` | `FindsRecords::find` | Return a record by its key. |
| Create | `create` | `StoreCreator.Create` | `CreatesRecords::create` | Add a record. |
| Update | `update`, `Stored` | `StoreUpdater.Update`, `Stored` | `UpdatesRecords::update`, `StaleSave` | Write a record or report a stale save. |
| Delete | `delete` | `StoreDeleter.Delete` | `DeletesRecords::delete` | Remove a record. |
| Version | `version` | `StoreVersioner.Version` | `VersionsRecords::version` | Return a record's revision. |
| Existence | `exists` | `StoreExister.Exists` | `ChecksExistence::exists` | Say whether a key exists for anyone. |
| Supported writes | `CAPABILITIES` | Read from the store's functions | The store's interfaces | Say which functions the store has. |
| Resource | `store`, `StoreHooks` | `NewStoreResource` | `$recordStore` | Build a resource over the store. |
| Pages | `without_create_page`, `without_edit_page`, `without_view_page` | `WithoutCreatePage`, `WithoutEditPage`, `WithoutViewPage` | `hasCreatePage`, `hasEditPage`, `hasViewPage` | Leave out a page. |
| Stale saves | `without_version_check` | `WithoutVersionCheck` | `hasVersionCheck` | Save without comparing versions. |
| Clients | `ai`, `api` | `AI`, `API` | `ai`, `api` | Open the resource to AI clients and scripts. |
| Test | `assert_store_conforms`, `StoreFixtures` | `AssertStoreConforms`, `NewStoreFixtures` | `assertStoreConforms`, `StoreFixtures` | Check the store against these rules. |
