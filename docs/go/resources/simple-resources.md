---
title: Manage records in modals
description: Create and edit short records in list modals, with validation, policy checks and conflict handling.
type: how-to
related:
  - resources/create-a-resource
  - actions/modals
  - resources/stale-saves
  - testing/resources
prerequisites:
  - resources
filament: Simple resource
---

Keep users on the category list while they add a category or rename one. [Generate a resource](create-a-resource.md) with `laravel make:halogen-resource Category --simple`, or change its declaration. Use full record pages when the form and the work around a record need more space.

## Declare modal editing

Call `Simple` on the resource. The form derives the slug from the name and leaves the current category out of its parent picker. The list shows both the name and the slug.

::include[../../../go/examples/shop/docs/resources/simple-resources/admin/categories.go#resources/simple-resources/1]{meta='title="admin/categories.go"'}

**New category**, **Edit** and a row click open modals. View keeps its page, while the Create and Edit paths answer `404`.

## Link directly to a form

| Form | List URL |
|---|---|
| Create | `/admin/categories?create=1` |
| Edit | `/admin/categories?edit=12` |

The resource's `CreateURL` and `EditURL` give these URLs for a simple resource, as [Link to pages and actions](linking.md) shows. Closing the form removes its modal parameter and keeps the search, filters and pagination.

A direct visit loads the list and the modal's data together. Opening a form from the list fetches only the modal's data, and loads the form's code when needed.

## Retain the resource checks

Modals save through the resource's write path, with its rules, its hooks and its write events. Edit sends a version for conflicts, as [Handle concurrent edits](stale-saves.md) describes, and a `FormLockedFunc` reason shows the fields read-only and refuses the save.

On success, the modal closes, shows the configured message and reloads the rows without losing the table's state. Invalid input keeps the modal open. Users save with the buttons, and neither autosave nor a page redirect applies, since the list stays the destination.

## Keep record actions in the rows

Give a record's actions to `RecordActions`, which the rows show, and the list's own actions to `IndexHeaderActions`. The modals have no header, so they leave out the edit page's default **View** and **Delete**. The View page keeps its header, which `ViewHeaderActions` declares.

A simple resource with `CreateHeaderActions` or `EditHeaderActions` stops the boot:

```text
laravel: the package *halogen.Panel[shop/models.User]: halogen: the admin panel's categories resource: a simple resource creates and edits its records in its list's modals, which have no header, so it has no EditHeaderActions: remove it, or Simple to give the records their own pages
```

## Use a slide-over

To edit a name in a side panel, give the resource's `RecordActions` an `action.NewEditAction()` with `SlideOver()` and `ModalWidth(schema.WidthLG)`. The row keeps **Delete** beside it.

::include[../../../go/examples/shop/docs/resources/simple-resources/slide/categories.go#resources/simple-resources/2]{meta='title="admin/categories.go"'}

The [modal's layout](../../actions/modals.md#shape-the-modal) leaves authorization and saving unchanged.

## Control repeated creation

By default, **Create & create another** clears the fields for the next entry. Call the table's `WithoutCreateAnother` to close the form after each creation.

::include[../../../go/examples/shop/docs/resources/simple-resources/single/categories.go#resources/simple-resources/3]{meta='title="admin/categories.go"'}

To customize an edit, give the edit action a [`SaveFunc`](replacing-writes.md#replace-one-actions-write), which receives the context, the stored record and the columns that the form writes as `db.Values`. Validation, hooks and version checks still run.

Test both direct URLs and denied submissions, since a hidden button doesn't stop a user from building the URL.

## See also

- How-to: [Ask for input in a modal](../../actions/modals.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
