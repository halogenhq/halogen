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

Browse and delete product photos on disk through a record store. A `RecordStore` extends a [table source](../tables/custom-data.md) with lookups and writes, and Halogen keeps [validation and the policy's checks](../concepts/writes.md) around those calls.

## Define rows and accessible operations

Define a `ProductPhoto` row and a `ProductPhotos` singleton. The file's name is the route key. The shared `photo` helper keeps lookups and deletes to the files directly under `products/` on the public disk.

::include[../../../rust/examples/shop/src/stores/product_photos.rs#resources/record-stores/1]{meta='title="src/stores/product_photos.rs"'}

`records` collects the directory, reads the sizes, filters by name and sorts as asked before it slices the page, and the name breaks ties. It reads the whole folder on each request, so a large collection pushes the sorting and paging into the source of the data.

Declare the supported filters, search and sorts on `TableSource<User>`. The boot check needs a sort by the `#[row(key)]` column. These photos are shared. For private rows, keep each method, direct lookups included, to the user's and the tenant's records.

## Declare capabilities

`CAPABILITIES` lists the operations that the store supports. The photo store declares `Find` and `Delete` alone.

| Capability | Method | Result |
|---|---|---|
| `Find` | `find(key, user)` | The row that the user reaches, or `None` |
| `Create` | `create(data, user)` | The created row |
| `Update` | `update(key, version, data, user)` | `Stored::Saved`, or `Stored::Stale` without a write |
| `Delete` | `delete(key, user)` | The row that the user reaches, removed |

A method that the store doesn't support returns an error. `version(record)` supplies an external revision, which `update` compares atomically. Without one, Halogen compares a hash of the Edit values before it calls the store, which can't catch a change during the call.

## Register the resource

Export both types from `crate::stores`. `#[halogen::resource(store = ProductPhotos, ..)]` goes on the resource's `impl halogen::StoreHooks`, and the panel registers `ProductPhotoResource`. The list sorts largest first and offers pages of 25 or 50 files.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs"'}

`StoreHooks` takes the form, the table, an infolist, rules, the action lists (`record_actions`, `toolbar_actions`, `edit_header_actions` and `view_header_actions`), and `mcp` and `api`, which open the resource to the [MCP server](../integrations/mcp-server.md) and the [HTTP API](../integrations/http-api.md) as a model resource's do. The MCP server reads a store's records by default, and the HTTP API opens nothing until `api` says so. The store filters, searches and sorts the records itself, so a model resource's other hooks, `query` among them, aren't the trait's and fail to compile.

`ProductPhotoPolicy` lets the team browse. Only admins delete, and only after the photo leaves every product. Users add and change images through the product's form.

Without labels and a slug of its own, Halogen derives them from the row's type. A store that writes receives validated data. Field errors go back to the form, and a stale version opens the merge dialog.

## Match exposed pages to storage

The list always exists. The three `without_*_page` flags remove the Create, Edit and View routes and their default links. The boot check compares the enabled operations and the table's controls with the store's capabilities.

A store's writes share no database transaction. Bulk actions process each record on its own, and atomic runs fail before writing. A store resource has no relationship management, replacement writes, resource widgets or soft deletes.

```text
`soft_deletes` needs a model's deletion time, which a store-backed resource has none of: remove it
```

The boot check holds `mcp` and `api` to the same rule: each action, bulk action or delete that they open must be one that the resource runs, and a relation manager is refused.

```text
ProductPhotoResource's `api` opens the bulk action `delete`, which the resource doesn't run: show it in `toolbar_actions`
```

Remove the control that the store can't serve, or implement its method and declare the capability.

## Check the store contract

In the integration test, bring `app::stores` into the crate's root for the `crate::stores` import. Fake the public disk and put three photos in the folder and a logo outside it.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/4]{meta='title="tests/photos.rs"'}

`StoreFixtures` lists the allowed keys, the two matches of **aria**, the size sort and a key out of reach. The two Aria photos are the same size, so the check sees the sort break a tie. `assert_store_conforms` checks the order of the keys and the unsupported operations too. A store that deletes cleans up the rows that the checks create. Follow with [page tests](../testing/resources.md) on string keys.

## See also

- How-to: [Handle concurrent edits](stale-saves.md)
- How-to: [Serve an MCP server](../integrations/mcp-server.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
