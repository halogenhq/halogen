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

Keep users on the category list while they add a category or rename one. Generate a [resource](create-a-resource.md) with `make:halogen-resource Category --simple` or change its declaration.

## Declare modal editing

Add `simple` to `CategoryResource`. The form derives the slug from the name and excludes the current category from its parent picker. The list shows both name and slug.

::include[../../../rust/examples/shop/docs/resources-structure/src/simple_resources.rs#resources/simple-resources/1]{meta='title="src/admin/resources/categories.rs" preview="A Categories list showing Headphones and its headphones slug, with a New category button."'}

The create button, **Edit** and a row click open modals. View keeps its page. Separate Create and Edit paths return `404`.

## Link directly to a form

| Form | List URL |
|---|---|
| Create | `/admin/categories?create=1` |
| Edit | `/admin/categories?edit=12` |

[Typed links](linking.md) pick the modal URL automatically. Closing removes the modal parameter and preserves search, filters and pagination.

A direct visit loads both list and form data. Opening a modal from the list fetches only the form data and loads the form code on demand.

## Retain the resource checks

Modals use the manager form path with the resource's validation, hooks and events. Edit sends a [version](stale-saves.md) and displays locked forms read-only.

On success, the modal closes, shows the configured message and refreshes the rows in place. Validation errors keep the form open. Users save with the buttons. Autosave and page redirects don't apply.

## Keep record actions in the rows

Use `record_actions` for row operations and `index_header_actions` for the list. Modals omit Edit's default **View** and **Delete** header actions. View still accepts `view_header_actions`.

Declaring `create_header_actions` or `edit_header_actions` fails compilation. Remove the method or drop `simple` to give the form its own page.

## Use a slide-over

To edit a name in a side panel, configure `EditAction` with `slide_over()` and `modal_width(Width::Large)`. The row keeps **Delete** beside it.

::include[../../../rust/examples/shop/docs/resources-structure/src/simple_resources.rs#resources/simple-resources/2]{meta='title="src/admin/resources/categories.rs"'}

The [modal layout](../../actions/modals.md) leaves authorization and saving unchanged.

## Control repeated creation

By default, **Create & create another** clears the fields for the next entry. Replace the resource's `table` method with this version to remove that choice.

::include[../../../rust/examples/shop/docs/resources-structure/src/simple_resources.rs#resources/simple-resources/3]{meta='title="src/admin/resources/categories.rs"'}

To customize an edit, use [`EditAction::save_with`](replacing-writes.md). Validation, hooks and version checks still run. Test both direct URLs and denied submissions.

## See also

- Reference: [Resource definition](definition.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
