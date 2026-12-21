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

Define a `ProductPhoto` row and a `ProductPhotos` singleton. The file's name is the row's `#[row(key)]`, which names the photo in the resource's URLs. The `photo` helper keeps lookups and deletes to the files directly under `products/` on the public disk.

::include[../../../rust/examples/shop/src/stores/product_photos.rs#resources/record-stores/1]{meta='title="src/stores/product_photos.rs"'}

`records` reads the folder and the sizes, filters by name and sorts as asked before it slices the page, and the name breaks ties. It reads the whole folder on each request. For a large collection, push the sorting and paging into the source of the data.

`SORTABLE`, `SEARCHABLE` and `FILTERABLE` on `TableSource<User>` declare what the list may ask for. The boot check needs a sort by the key's column, `name`, which ends every sort so that no row moves between pages.

Every method receives the user. These photos are shared, but a store of private rows keeps each method, `find` included, to the user's and the tenant's records. A key outside them is a row that the store doesn't find.

## Declare capabilities

`CAPABILITIES` lists what the store does besides listing. The photo store declares `Find` and `Delete` alone.

| Capability | Method | Result |
|---|---|---|
| `Find` | `find(key, user)` | The row that the user reaches, or `None`, which answers `404` |
| `Create` | `create(data, user)` | The created row |
| `Update` | `update(key, version, data, user)` | `Stored::Saved`, or `Stored::Stale` without a write |
| `Delete` | `delete(key, user)` | `Ok(())` once the row is removed |
| `Exists` | `exists(key)` | Whether the store holds a row with that key, whoever may see it |

A method that the capabilities leave out fails when it's called, and the boot check keeps the panel from calling it.

`version(record)` supplies an external revision, such as a file's modification time, which `update` receives and compares as it writes. Without one, Halogen compares a hash of the record as the Edit page shows it before it calls the store, so it can't catch a change during the call. `without_version_check` turns the check off.

`find` answers `None` alike for a row that is gone and for one outside the user's reach. The [activity log](activity-log.md#expose-the-activity-page) asks `exists` about each row that `find` doesn't give its reader. A row that is gone shows its entries, its deletion among them, to the readers who may list the resource, under the tenant that wrote them. A row that exists stays hidden. A store without `Exists` keeps every such entry hidden, since the row may be another user's. Every user finds every photo here, so `exists` would make the same lookup as `find`.

## Register the resource

Export both types from `crate::stores`. `#[halogen::resource(store = ProductPhotos, ..)]` goes on the resource's `impl halogen::StoreHooks`, in place of `model = ..`, and the panel registers `ProductPhotoResource`. The list sorts largest first and offers pages of 25 or 50 files.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/2]{meta='title="src/admin/resources/photos.rs"'}

`ProductPhotoPolicy` lets the team browse. Only admins delete, and only once the photo has left every product. Users add and change images through the product's form.

`StoreHooks` has the hooks of a model's resource that a store serves:

- `table`, which every resource has, and `form`, an infolist and rules
- `record_actions`, `toolbar_actions` and the header actions of each page
- `navigation_badge`, `page_heading`, `record_heading`, `record_title` and `record_sub_navigation`
- `header_widgets` and `footer_widgets`, whose [`table_query`](widgets.md) is the list's search and filters
- the [write hooks](lifecycle-hooks.md), from `mutate_before_fill` to `after_delete`, with `form_locked`
- the redirects and the toasts of a create and a save
- `ai` and `api`, which open the resource to [AI clients](../../integrations/mcp-server.md) and to [scripts](../../integrations/http-api.md)

A write hook takes no extra input, and `page_heading` and `record_heading` no configuration. A redirect names its page by the record, as `ResourcePage::View(photo)`. `ai` opens the records' reads by default, and `api` opens nothing until it says so.

Without `record_actions`, each row offers Edit and Delete as far as the store writes. Without `toolbar_actions`, the list offers a bulk Delete when the store deletes.

A [configuration](labels-and-urls.md#register-a-configured-resource) gives a registration its slug, labels, cluster, navigation group, icon and sort. Each registration lists the same records, since the store narrows them itself. [`simple`](simple-resources.md) creates and edits them in the list's modals.

The store filters, searches and sorts the records itself, so a hook that reads or writes a model's table doesn't exist for it, and an argument that needs a model fails to compile. That covers `query`, lenses, soft deletes, global search, relation managers, exports and imports, reordering, the resource's [replaced writes](replacing-writes.md), discussions and a parent resource. An action's own write still takes the store's place: `DeleteAction::delete_with` on a delete, and `EditAction::save_with` in a [simple](simple-resources.md) resource's edit modal.

```text
`soft_deletes` needs a model's deletion time, which a store-backed resource has none of: remove it
```

Without labels and a slug of its own, Halogen derives them from the row's type. A store that writes receives validated data. Field errors go back to the form, and a stale version opens the merge dialog. A write's [event](../reference/events.md) carries the changes of the form's fields, as a model resource's does, so a field that the store fills itself, such as a new record's key, isn't among them.

## Match exposed pages to storage

The list always exists. `without_create_page`, `without_edit_page` and `without_view_page` remove the Create, Edit and View routes and their default links. The boot check compares the pages and actions with the store's capabilities, and the table's controls with what the source declares. A missing capability names the page or action, the store and the method, as ``the store's capabilities don't name `update`. Implement it, or leave the page out with `without_edit_page` ``.

A resource whose store only lists and finds its records, with `without_create_page` and `without_edit_page`, may leave `fn form` out. The boot refuses a Create or an Edit page whose form has no field.

A store's writes share no database transaction. An error from a hook that runs before the write stops it, and one from a hook that runs after leaves the record as the store wrote it. `form_locked` refuses a save with its reason, but the store has no row to lock, so `update` refuses a record that another process locks in the meantime. A bulk action runs on each record on its own, which the store finds, and an atomic one fails before it writes.

The boot check holds `ai` and `api` to the same rule: each action, bulk action or delete that they open must be one that the resource runs, and a relation manager is refused. An `api` that opens the bulk delete, over a resource whose `toolbar_actions` leave it out, fails the boot:

```text
ProductPhotoResource's `api` opens the bulk action `delete`, which the resource doesn't run: show it in `toolbar_actions`
```

Remove the control that the store can't serve, or implement its method and declare the capability.

## Check the store contract

In the integration test, bring `app::stores` into the crate's root for the `crate::stores` import. Fake the public disk, and put three photos in the folder and a logo outside it.

::include[../../../rust/examples/shop/docs/resources-data/tests/samples/record_stores.rs#resources/record-stores/4]{meta='title="tests/photos.rs"'}

`StoreFixtures` lists the keys that the user reaches, the two matches of **aria**, the size sort and a key out of reach. The two Aria photos are the same size, so the check sees the sort break a tie. `assert_store_conforms` reads the store's pages two rows at a time, and checks the order of the keys, the search, the sort both ways and each lookup. It runs each write that the capabilities declare. A store that deletes removes the row that the check created, or the first key when it creates none. Follow with [page tests](../testing/resources.md) on string keys.

## See also

- How-to: [Handle concurrent edits](stale-saves.md)
- How-to: [Keep an activity log](activity-log.md)
- How-to: [Serve an MCP server](../../integrations/mcp-server.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
