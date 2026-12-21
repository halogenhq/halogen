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

Browse and delete product photos on disk through a record store. A record store is a [table source](../tables/custom-data.md) whose type also implements Halogen's capability interfaces for lookups and writes, and Halogen keeps [validation and the policy's checks](../concepts/writes.md) around those calls.

## Define rows and accessible operations

Define a `ProductPhoto` record and a `ProductPhotos` store, an empty struct. The file's name is the record's key, which names the photo in the resource's URLs. The `photo` helper keeps lookups and deletes to the files directly under `products/` on the public disk, which `storage.Use` resolves from each call's context.

::include[../../../go/examples/shop/docs/resources/record-stores/stores/product_photos.go#resources/record-stores/1]{meta='title="stores/product_photos.go"'}

`Records` reads the folder and the sizes, filters by name and sorts as asked before it slices the page, and the name breaks ties. It reads the whole folder on each request. For a large collection, push the sorting and paging into the source of the data.

`Capabilities` declares what the list may ask for, in `Sortable`, `Searchable` and `Filterable`. The boot check needs a sort by the key's column, `name`, which ends every sort so that no record moves between pages. A record that holds a `form.Secret` fails the boot, since the lists, the API and MCP read it.

Every method receives the user. These photos are shared, but a store of private records keeps each method, `Find` included, to the user's and the tenant's records. A key outside them is a record that the store doesn't find.

## Declare capabilities

A store's methods are its capabilities. Each is an interface of package `halogen`, and the photo store implements `StoreFinder` and `StoreDeleter` alone.

| Interface | Method | Result |
|---|---|---|
| `StoreFinder` | `Find(ctx, key, user)` | The record that the user reaches, or `nil`, which answers `404` |
| `StoreCreator` | `Create(ctx, data, user)` | The created record |
| `StoreUpdater` | `Update(ctx, key, version, data, user)` | `Stored{Record: r}`, or `Stored{Record: r, Stale: true}` without a write |
| `StoreDeleter` | `Delete(ctx, key, user)` | `nil` once the record is removed |
| `StoreVersioner` | `Version(record)` | The record's version |
| `StoreExister` | `Exists(ctx, key)` | Whether the store holds a record with that key, whoever may see it |

`StoreVersioner` supplies an external revision, such as a file's modification time and size, which `Update` receives and compares as it writes. Without one, Halogen compares a hash of the record as the Edit page shows it before it calls the store, so it can't catch a change during the call. `WithoutVersionCheck` turns the check off.

`Find` answers `nil` alike for a record that is gone and for one outside the user's reach. The [activity log](activity-log.md#expose-the-activity-page) asks `Exists` about each record that `Find` doesn't give its reader. A record that is gone shows its entries, its deletion among them, to the readers who may list the resource, under the tenant that wrote them. A record that exists stays hidden. A store without `Exists` keeps every such entry hidden, since the record may be another user's. Every user finds every photo here, so `Exists` would make the same lookup as `Find`.

## Register the resource

`halogen.NewStoreResource` takes the store and a pointer to the key's field, and returns a `*halogen.StoreResource`, which the panel registers as any resource. The list sorts largest first and offers pages of 25 or 50 files.

::include[../../../go/examples/shop/docs/resources/record-stores/admin/photos.go#resources/record-stores/2]{meta='title="admin/photos.go"'}

The policy needs `ViewAny`, and then only the abilities that its pages and actions call, here `Delete` for the default Delete action. `ViewAnyProducts` lets the team browse. `DeletePhoto` lets only admins delete a photo, once it has left every product. Users add and change images through the product's form.

`StoreResource` takes the setters of a model's resource that a store serves:

- `Table`, and `Form`, `Infolist` and `RulesFunc`
- `RecordActions`, `ToolbarActions` and the pages' header actions
- the policy, navigation, labels and widgets
- the [write hooks](lifecycle-hooks.md), from `MutateBeforeFill` to `AfterDelete`, with `FormLockedFunc`
- the redirects and the toasts of a create and a save
- `AI` and `API`, which open the resource to [AI clients](../../integrations/mcp-server.md) and to [scripts](../../integrations/http-api.md)

`AI` opens the records' reads by default, and `API` opens nothing until it says so. The list's toolbar holds only the bulk actions that you give it.

The store filters, searches and sorts the records itself, so what reads or writes a model's table has no setter, and the code fails to compile. That covers a query function, lenses, soft deletes, global search, relation managers, exports and imports, tenant ownership, reordering, [replacing a write](replacing-writes.md), discussions, a parent resource and a version column.

Without a slug and labels of its own, Halogen derives them from the record's type. A store that writes receives the validated data as a `*form.FormData`. Field errors go back to the form, and a stale version opens the merge dialog.

## Match exposed pages to storage

The list always exists. `WithoutCreatePage`, `WithoutEditPage` and `WithoutViewPage` remove the Create, Edit and View routes and their default links. The boot check compares the pages and actions with the store's methods, and the table's controls with what `Capabilities` declares.

A resource whose store only lists and finds its records, with `WithoutCreatePage` and `WithoutEditPage`, sets no `Form`. The boot refuses a Create or an Edit page whose form has no field. Without `WithoutEditPage` above, the panel refuses to boot, since the store has no `Update`, the resource has no `Form` and the policy has no `Update`:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's photos resource: it has an Edit page, which its store stores.ProductPhotos can't serve: the store has no Update method, of StoreUpdater. Implement it, or leave the page out with WithoutEditPage
it has an Edit page, whose form has no field: give the resource a Form, or leave the page out with WithoutEditPage
its policy leaves out Update: set each to the application's ability, such as Delete: policies.DeletePost, or to an ability that returns nil to allow every user whom the panel lets in
```

A store's writes share no database transaction of the panel's. An error from a hook that runs before the write stops it, and one from a hook that runs after leaves the record as the store wrote it. `FormLockedFunc` refuses a save with its reason, but the store has no row to lock, so `Update` refuses a record that another process locks in the meantime.

A bulk action runs on each record on its own, which the store finds. An `Atomic` one fails the boot, since the store has no transaction to write every record or none in. An `Undoable` action's undo puts the record's fields back through the store's `Update`, so the boot refuses one over a store without it. A table control that the source can't serve, such as a sort by a column outside `Sortable`, tabs or groups, fails the boot too.

The boot check holds `AI` and `API` to the same rule: each action, bulk action or delete that they open must be one that the resource runs.

Remove the page or the control that the store can't serve, or implement its method.

## Check the store contract

In a test beside the store, fake the public disk with `laraveltest.FakeDisk`, and put three photos in the folder and a logo outside it.

::include[../../../go/examples/shop/docs/resources/record-stores/tests/photos_test.go#resources/record-stores/4]{meta='title="tests/photos_test.go"'}

`halogentest.NewStoreFixtures` lists the keys that the user reaches, the two matches of **aria**, the size sort and a key out of reach. The two Aria photos are the same size, so the check sees the sort break a tie. `AssertStoreConforms` reads the store's pages two records at a time, and checks the order of the keys, the search, the sort both ways and each lookup. It runs each write that the store's methods offer. A store that deletes removes the record that the check created, or the first key when it creates none. Follow with [page tests](../testing/resources.md) on string keys.

## See also

- How-to: [Handle concurrent edits](stale-saves.md)
- How-to: [Keep an activity log](activity-log.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
