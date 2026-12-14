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

Use a record store to browse and delete product photos on disk. A `RecordStore` extends a [table source](../tables/custom-data.md) with lookup and write operations. Halogen keeps [validation and policy checks](../concepts/writes.md) around those calls.

## Define rows and accessible operations

Define a `ProductPhoto` row and a `ProductPhotos` singleton. The file name is the route key. The shared `photo` helper confines lookups and deletions to files directly under `products/` on the public disk.

::include[../../../rust/examples/shop/src/stores/product_photos.rs#resources/record-stores/1]{meta='title="src/stores/product_photos.rs"'}

`records` collects the directory, reads sizes, filters by name and applies the requested sorts before slicing the page. The name breaks ties. This approach reads the whole folder on each request. For a large collection, push sorting and paging into the data source.

Declare supported filters, search and sorts on `TableSource<User>`. Boot requires sorting by the `#[row(key)]` column. These photos are shared. For private rows, enforce the user's and tenant's boundaries in every method, including direct lookups.

## Declare capabilities

List supported operations in `CAPABILITIES`. The photo store declares only `Find` and `Delete`.

| Capability | Method | Result |
|---|---|---|
| `Find` | `find(key, user)` | Accessible row or `None` |
| `Create` | `create(data, user)` | Created row |
| `Update` | `update(key, version, data, user)` | `Stored::Saved` or `Stored::Stale` without a write |
| `Delete` | `delete(key, user)` | Removal of the accessible row |

Unsupported methods return errors. Supply an external revision with `version(record)` and compare it atomically during `update`. Without a revision, Halogen compares a hash of the Edit values before calling the store. That check can't guard against changes during the call.

## Register the resource

Export both types from `crate::stores`. Set `store = ProductPhotos` and register `ProductPhotoResource` on the panel. The list sorts largest first and offers pages of 25 or 50 files.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs"'}

`ProductPhotoPolicy` lets the team browse. Only admins can delete, and only after removing the photo from every product. Users add and change images through the product form.

Without explicit labels and slug, Halogen derives them from the row type. Writable stores receive validated data. Field errors return to the form and stale versions open the merge dialog.

## Match exposed pages to storage

List always exists. The three `without_*_page` flags remove Create, Edit and View routes and their default links. Boot compares enabled operations and table controls with the store's capabilities.

Store writes have no shared database transaction. Bulk actions process individual records. Atomic runs fail before writing. Stores reject relationship management, replacement writes, resource widgets and soft deletes.

```text
`soft_deletes` needs a model's deletion time, which a store-backed resource has none of: remove it
```

Remove an unsupported control or implement its method and declare the capability.

## Check the store contract

In the integration test, bring `app::stores` into the crate root for the `crate::stores` import. Fake the public disk and put three photos inside the folder and a logo outside it.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/4]{meta='title="tests/photos.rs"'}

`StoreFixtures` lists allowed keys, two expected matches for **aria**, the size sort and an inaccessible key. The two Aria photos are the same size, so the check sees the sort break a tie. `assert_store_conforms` checks key ordering and unsupported operations too. A store with deletion support cleans up rows the checks create. Follow with [page tests](../testing/resources.md) using string keys.

## See also

- How-to: [Handle concurrent edits](stale-saves.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
