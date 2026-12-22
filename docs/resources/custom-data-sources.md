---
title: Custom Data Sources
description: Serve files or external records through a resource with a stable key, a policy and explicit read and write capabilities.
type: how-to
related:
  - resources/definition
  - resources/pages
  - resources/lifecycle-hooks
  - resources/activity-log
  - tables/custom-data
---

A record store gives data outside a model, such as product photos on disk, a resource list and optional writes.

::include[../../rust/examples/shop/src/stores/product_photos.rs#resources/record-stores/1]{meta='title="src/stores/product_photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/stores/product_photos.go#resources/record-stores/1]{meta='title="stores/product_photos.go"'}

## Define rows and accessible operations

Use one stable key per record. Shop uses the file name and limits lookups to files directly under `products/`. Filter and sort before taking the requested page. End every sort with the key so ties stay in the same order between pages.

:::rust
Mark the key with `#[row(key)]`. Implement `TableSource` with `records`, `SORTABLE`, `SEARCHABLE` and `FILTERABLE`. Implement `RecordStore` and list each supported operation in `CAPABILITIES`.
:::

:::go
Give `NewStoreResource` a function pointing to the key. Implement `TableSource` with `Records` and `Capabilities`. Declare `Sortable`, `Searchable` and `Filterable` and implement the interfaces for the operations you offer. A row containing `form.Secret` fails the boot check.
:::

## Declare capabilities

| Option | Rust | Go | Does |
|---|---|---|---|
| Lookup | `Find`, `find` | `StoreFinder.Find` | Look up a record by key for View, Edit and record actions. |
| Create | `Create`, `create` | `StoreCreator.Create` | Return the record created from validated data. |
| Update | `Update`, `update` | `StoreUpdater.Update` | Apply validated values to a record you can find. |
| Delete | `Delete`, `delete` | `StoreDeleter.Delete` | Remove a record you can find. |
| Revision | `version` | `StoreVersioner.Version` | Compare an external revision during an update. |
| Existence | `Exists`, `exists` | `StoreExister.Exists` | Distinguish deletion from an inaccessible record in the [activity log](activity-log.md). |

Enforce user and tenant scope inside the store on every read and write. Return :rust[`None`]:go[`nil`] from lookup for an inaccessible record, as for a missing one. Existence checks answer whether the key exists regardless of visibility. Without that check, the log hides entries for records the user can't find.

## Register the resource

::include[../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/admin/photos.go#resources/record-stores/2]{meta='title="admin/photos.go"'}

:::rust
Use `store` in `#[halogen::resource]` and implement `StoreHooks`. Register the store with the container.
:::

:::go
Build a `StoreResource` with the store value and register it on the panel.
:::

| Option | Rust | Go | Does |
|---|---|---|---|
| No creation | `without_create_page` | `WithoutCreatePage` | Omit Create when uploads arrive through the product form. |
| No editing | `without_edit_page` | `WithoutEditPage` | Omit Edit when the store can't update. |
| No detail page | `without_view_page` | `WithoutViewPage` | Keep the list as the only place to read a photo. |

Boot checks compare pages, actions and controls with the store's capabilities. Create and Edit need a form. Shop's policy lets admins delete only unused photos.

The [page settings](pages.md), [write hooks](lifecycle-hooks.md) and [client access](definition.md#set-client-access) apply. Lenses, soft deletes, relation managers, global search, transfers and replacement resource writes require a model.

### Handle write failures

Stores write outside the panel's database transaction. A before hook can stop a write. An after hook can't undo it. Bulk operations handle each record separately.

:::go
Registration rejects an `Atomic` action on a store. An `Undoable` action requires `StoreUpdater` to put the values back.
:::

## Detect competing writes

Compare the supplied revision atomically with the write.

:::rust
Return `Stored::Saved` with the saved record. On a mismatch, return `Stored::Stale` with the current record without writing.
:::

:::go
Return the current record in `Stored.Record`. On a mismatch, set `Stale` to true and leave the record unchanged.
:::

Without an external revision, Halogen checks a hash of the edit values before calling the store. That check can't detect a race inside the call. :rust[`without_version_check`]:go[`WithoutVersionCheck`] opts out of [conflict detection](lifecycle-hooks.md#stale-saves).

## Check the store contract

Check known keys with :rust[`assert_store_conforms`]:go[`AssertStoreConforms`]. :go[Prepare the files with `laraveltest.FakeDisk` and pass the keys to `NewStoreFixtures`.]

::include[../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/4]{meta='title="tests/photos.rs"'}

::include[../../go/examples/shop/docs/resources/record-stores/tests/photos_test.go#resources/record-stores/4]{meta='title="tests/photos_test.go"'}
