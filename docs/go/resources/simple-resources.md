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

Keep the list visible while users create and edit short records in modals.

Start with a [resource](index.md), or generate one with `laravel make:halogen-resource Category --simple`. Use full record pages when the form and the work around a record need more space.

## Declare modal editing

Call `Simple` on the resource:

::include[../../../go/examples/shop/docs/resources/simple-resources/admin/categories.go#resources/simple-resources/1]{meta='title="admin/categories.go"'}

**New category**, **Edit** and row clicks open the modal. The View page remains available, while the Create and Edit paths return `404`.

## Link directly to a form

| Destination | URL |
|---|---|
| Create | `/admin/categories?create=1` |
| Edit | `/admin/categories?edit=12` |

Search, filters and pagination may remain in the URL. Closing the form removes its modal query value. The resource's `CreateURL` and `EditURL` give these URLs for a simple resource, as [Link to pages and actions](linking.md) shows.

A direct visit loads the list and the modal's data together. Opening a form from the list requests only the modal's data and loads the form's code when needed.

## Retain the resource checks

Modals save through the resource's write path, with its rules, its hooks and its write events. Edit carries a version for conflicts, as [Handle concurrent edits](stale-saves.md) describes. A `FormLockedFunc` reason makes the fields read-only and refuses the save.

A successful save closes the modal, flashes the configured message and reloads the rows without losing the table's state. Invalid input keeps the modal open. Modals save through their buttons and don't autosave. Page redirect preferences don't apply, because the list remains the destination.

## Keep record actions in the rows

The create and edit modals have no header, so a simple resource shows no create or edit page header, and the edit page's default View and Delete actions aren't offered either. Give a record's actions to `RecordActions`, which the rows show, and the list's own actions to `IndexHeaderActions`. The View page keeps its header, which `ViewHeaderActions` declares.

## Use a slide-over

Configure the edit action's presentation in the resource's `RecordActions`:

::include[../../../go/examples/shop/docs/resources/simple-resources/slide/categories.go#resources/simple-resources/2]{meta='title="admin/categories.go"'}

The same policy and write path protect either presentation.

## Control repeated creation

Remove **Create & create another** from the resource table when each successful creation should close the form:

::include[../../../go/examples/shop/docs/resources/simple-resources/single/categories.go#resources/simple-resources/3]{meta='title="admin/categories.go"'}

Otherwise the control clears the form for another entry. `action.NewEditAction().SaveFunc` replaces the modal's write while keeping validation, hooks and version checks: it receives the context, the stored record and the columns that the form writes as `db.Values`.

Test both modal query links and denied submissions. A hidden trigger doesn't prevent a user from constructing a URL.

## See also

- How-to: [Link to pages and actions](linking.md)
- Explanation: [Declarations, the schema and the renderer](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
