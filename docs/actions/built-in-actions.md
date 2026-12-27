---
title: Built-in Actions
description: Use Halogen's own actions to view, edit, copy, delete, restore, import and export records.
type: reference
related:
  - actions/index
  - resources/listing-records
  - resources/deleting-records
  - resources/managing-relationships
  - resources/lifecycle-hooks
filament: Action
api:
  rust: halogen::action
  go: halogenhq.dev/halogen/action
---

## Introduction

Most resources need the same few actions, so Halogen comes with them. A built-in action already knows how to do its job and which policy to ask. You only have to list it.

For example, this row menu lets your team read an order in a side sheet, edit it or delete it:

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/built-in-actions-1]{meta='title="src/admin/resources/orders.rs" preview="An order row with an open menu offering View, Edit and Delete."'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/orders.go#actions/reference/built-in-actions-1]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Actions/BuiltIn/OrderResource.php#actions/reference/built-in-actions-1]{meta='title="app/Admin/OrderResource.php"'}

## Choosing a built-in action [#built-in-actions]

:rust[You'll find these types in `halogen::action`.]:go[You'll find these functions in the `action` package.]:php[You'll find these classes in the `Halogen\Action` namespace.] Each one asks your resource's [policy](../users/authorization.md) and hides when the user may not run it:

| Action | Rust | Go | PHP | Asks the policy for |
|---|---|---|---|---|
| View | `ViewAction` | `NewViewAction` | `ViewAction` | :rust[`view`]:go[`View`]:php[`view`], or :rust[`update`]:go[`Update`]:php[`update`] if there is no view check |
| Edit | `EditAction` | `NewEditAction` | `EditAction` | :rust[`update`]:go[`Update`]:php[`update`] |
| Copy | `ReplicateAction` | `NewReplicateAction` | `ReplicateAction` | :rust[`view`]:go[`View`]:php[`view`] and :rust[`create`]:go[`Create`]:php[`create`], then :rust[`replicate`]:go[`Replicate`]:php[`replicate`] if there is one |
| Delete | `DeleteAction`, `DeleteBulkAction` | `NewDeleteAction`, `NewDeleteBulkAction` | `DeleteAction`, `DeleteBulkAction` | :rust[`delete`]:go[`Delete`]:php[`delete`], for each record |
| Restore | `RestoreAction`, `RestoreBulkAction` | `NewRestoreAction`, `NewRestoreBulkAction` | `RestoreAction`, `RestoreBulkAction` | :rust[`restore`]:go[`Restore`]:php[`restore`], for each record |
| Delete for good | `ForceDeleteAction`, `ForceDeleteBulkAction` | `NewForceDeleteAction`, `NewForceDeleteBulkAction` | `ForceDeleteAction`, `ForceDeleteBulkAction` | :rust[`force_delete`]:go[`ForceDelete`]:php[`forceDelete`], for each record |

The names that contain `Bulk` go in the toolbar and run on the [selected records](bulk-actions.md). The others go in a row, a menu or the header of a record's page.

Some built-in actions belong to one feature. The page of that feature shows how to use them:

| Action | Rust | Go | PHP | Read more |
|---|---|---|---|---|
| Export | `add_export`, `halogen::export::ExportBulkAction` | `NewExportAction`, `NewExportBulkAction` | `ExportAction`, `ExportBulkAction` | [Exporting](../resources/exporting.md) |
| Import | `add_import` | `NewImportAction` | `ImportAction` | [Importing](../resources/importing.md) |
| Save a section | `SaveSectionAction` | `NewSaveSectionAction` | `SaveSectionAction` | [Saving one section](../resources/editing-records.md#saving-one-section) |
| Sign in as a user | `ImpersonateAction` | `accounts.NewImpersonateAction` | `ImpersonateAction` | [Impersonation](../users/impersonation.md) |
| Create a related record | `CreateAction` | `NewCreateAction` | `CreateAction` | [Relationships](../resources/managing-relationships.md) |
| Attach and detach | `AttachAction`, `DetachAction`, `DetachBulkAction` | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | `AttachAction`, `DetachAction`, `DetachBulkAction` | [Relationships](../resources/managing-relationships.md) |
| Associate and dissociate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | `NewAssociateAction`, `NewDissociateAction`, `NewDissociateBulkAction` | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | [Relationships](../resources/managing-relationships.md) |

These actions check access in their own way:

:::rust
- An import asks the policy for `import`, or `create` if you have no import check.
- An export asks whether the user may list the records and export them.
- Signing in as a user needs `can_impersonate` on the person who does it. The other user must be allowed into the panel. Someone who can do it themselves is protected by default.
:::

:::go
- An import asks the policy for `import`, or `create` if you have no import check.
- An export asks whether the user may list the records and export them.
- Signing in as a user needs `CanImpersonate` on the person who does it. The other user must be allowed into the panel. Someone who can do it themselves is protected by default.
:::

:::php
- An import asks the policy for `import`, or `create` if you have no import check.
- An export asks whether the user may list the records and export them.
- Signing in as a user needs `canImpersonate` on the person who does it and `canBeImpersonated` on the other user, who must also be allowed into the panel.
:::

- Saving a section asks for `update`, as the whole edit page does.
- Creating a related record asks the related resource's policy for `create`.
- Attaching, detaching, associating and dissociating ask the related resource's policy for `update`, for each record.

## Viewing and editing

**View** and **Edit** open the record's own page. If your team should read a record without leaving the list, call :rust[`in_modal`]:go[`InModal`]:php[`inModal`] on the view action, as the first example does. You may also change its [side](modals.md#sliding-in-from-the-side) and [width](modals.md#customizing-the-modal), as for any modal.

If your resource [edits in a modal](../resources/listing-records.md#simple-resources), **Edit** opens that modal.

## Copying a record

If your team often adds a product that is almost the same as another, you may let them start from a copy using :rust[`ReplicateAction`]:go[`action.NewReplicateAction`]:php[`ReplicateAction`]. It goes on the product's own list and pages, not in a [relation manager](../resources/managing-relationships.md).

A slug and a product code must be unique, so the copy needs values of its own. Set them using :rust[`mutate_record_data_with`]:go[`MutateRecordDataFunc`]:php[`mutateRecordDataUsing`]. To leave columns out of the copy, use :rust[`excluded_attributes`]:go[`ExcludedAttributes`]:php[`excludedAttributes`]:

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/reference/built-in-actions-2]{meta='title="src/admin/resources/products.rs" preview="A product row with an open menu offering Edit, Duplicate as a variant and Delete."'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/products.go#actions/reference/built-in-actions-2]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/actions/placements.php#actions/reference/built-in-actions-2]{meta='title="app/Admin/ProductResource.php"'}

Halogen creates the copy as if someone had filled in the create form. It validates the values, runs your [create hooks](../resources/lifecycle-hooks.md) and sends the `RecordCreated` event. If a unique value is already taken, the answer is `422` and nothing is saved.

To copy a record, a user must be allowed to read it and to create one. If some records shouldn't be copied, add a :rust[`replicate`]:go[`Replicate`]:php[`replicate`] check to the [policy](../users/policies.md#reading-a-record-its-history-and-the-trash).

Some values don't come along:

- Passwords start empty.
- Uploaded files stay with the original, so the copy starts without them.
- Fields that the user may not see or change aren't copied.

### Copying the items of a repeater

When a customer places the same order again, your team shouldn't have to type every item. By default, the items of a [related repeater](../forms/repeater.md#editing-related-records) stay with the original. To copy them too, pass the relationship to :rust[`copied_items`]:go[`CopiedItems`]:php[`copiedItems`]:

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/built-in-actions/copied-items]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/copies.go#actions/built-in-actions/copied-items]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/placements.php#actions/built-in-actions/copied-items]{meta='title="app/Admin/OrderResource.php"'}

Each item becomes a new record in the same order, along with the items of the repeaters inside it. A repeater that [edits a join table](../forms/repeater.md#editing-a-join-table) copies its links instead, with their values. :rust[For several relationships, pass a tuple.]:go[You may return several relationships.]:php[You may list several relationships.]

The [create form](../forms/index.md) needs a repeater for each relationship you name, or :rust[the panel doesn't start]:go[the panel doesn't start]:php[the panel reports an error].

:::rust
To change the items or leave some out, read them with `data.items(Order::items)` in `mutate_record_data_with`, and write them back with `data.insert_items`.
:::

:::go
To change the items or leave some out, change `data.Record().Items` in `MutateRecordDataFunc`. The links of a many-to-many repeater aren't there.
:::

:::php
To change the items or leave some out, change `$data['items']` in `mutateRecordDataUsing`.
:::

The policy of the items' own resource decides who may create them. If it refuses the user, the copy is made without the items, and the message after it names what stayed behind, such as "10265-2 (not copied: Items)". To refuse the whole copy instead, say so in the :rust[`replicate`]:go[`Replicate`]:php[`replicate`] check of the order's policy.

### Leaving out tags and other choices

If a field lets your team choose several related records, such as the tags of a product, the copy has the same ones. To start without them, pass the relationship to :rust[`excluded_attributes`, as in `Attribute::relationship(Product::tags)`]:go[`ExcludedAttributes`, as in `&p.Tags`]:php[`excludedAttributes`, as in `$product->input('tags')`].

A plugin may add a value that copies itself too, such as a set of files. :rust[Leave it out by its field's name, as in `Attribute::related_value("photos")`.]:go[Leave it out by its field, as in `&p.Photos`.]:php[Leave it out by its field's name, as in `$product->input('photos')`.]

## Deleting and restoring

By default, **Delete** removes the record for good, so it asks for confirmation first. This is also true for a selection.

If your resource [keeps deleted records](../resources/deleting-records.md):php[ and its policy has `restore`], **Delete** runs right away, because the toast offers to restore the record. You may also list actions that restore a record or delete it permanently. Put the ones for a single record in the row and the `Bulk` ones in the toolbar:

::include[../../rust/examples/shop/docs/resources-data/src/soft_deletes.rs#resources/listing-records/restore]{meta='title="src/admin/resources/customers.rs" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."'}

::include[../../go/examples/shop/docs/resources/soft-deletes/admin/customers.go#resources/listing-records/restore]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Trash/CustomerResource.php#resources/listing-records/restore]{meta='title="app/Admin/CustomerResource.php"'}

In a row, both appear only on deleted records, so add the [filter that finds them](../resources/deleting-records.md#trashed-filter).

**Restore** runs right away. A permanent delete always asks for confirmation. If someone selects every record that a list matches, they also have to type how many there are.

## Customizing a built-in action

A built-in action has the same methods as [your own](index.md#customizing-the-button). :rust[Pass a function to `add_with` to call them.]:go[Call them on the value the function returns.]:php[Call them on the listed action.] For example, you may give a delete your own words and icon:

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/built-in-actions/customize]{meta='title="src/admin/resources/orders.rs" preview="A confirmation titled Discard this order, which says that its invoice stays, with a red Yes, discard it button beside Cancel."'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/customize.go#actions/built-in-actions/customize]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/actions/placements.php#actions/built-in-actions/customize]{meta='title="app/Admin/OrderResource.php"'}

What you don't set keeps Halogen's words, in the language of the user. If you only set a label, the modal uses it too, as in “Discard “10265””.

:rust[These words also work for an export and an import. Pass a function to `add_export_with` or `add_import_with` to set them. ]:go[These words also work for an export and an import. Call the methods on `NewExportAction` or `NewImportAction`. ]:php[These words also work for an export and an import. Call the methods on `ExportAction` or `ImportAction`. ]An edit or a view that opens a page has no modal, so only its label and icon show.

To change the words of an action in the whole panel, use its [translations](../panels/languages.md).

### Showing it on some records

A built-in action may suit only some records. For example, your team may delete a product while it's a draft, but keep the ones that were on sale. Pass a check of the record to :rust[`visible_with`]:go[`VisibleFunc`]:php[`visibleUsing`]:

::include[../../rust/examples/shop/docs/actions/src/reference.rs#actions/built-in-actions/visibility]{meta='title="src/admin/resources/products.rs"'}

::include[../../go/examples/shop/docs/actions/reference/builtinactions/customize.go#actions/built-in-actions/visibility]{meta='title="admin/products.go"'}

::include[../../php/examples/shop/docs/actions/placements.php#actions/built-in-actions/visibility]{meta='title="app/Admin/ProductResource.php"'}

The server checks the record again when the action runs. It refuses a hidden action, and a bulk action skips the records you hide it on.

:::warning
**View** and **Edit** open a page, and hiding the button doesn't close that page. To keep someone out of it, answer in the [policy](../users/authorization.md).
:::

:::go
An action that has no record yet has no `VisibleFunc`: creating, attaching, associating, importing and exporting. Your policy decides who sees those. No built-in action has a `DisabledFunc`.
:::

:::php
Your policy decides who sees an action that has no record yet: creating, attaching, associating, importing and exporting.
:::

### Replacing how it saves

Sometimes a row shouldn't be written or deleted in the usual way. You may give one action a function of its own:

- :rust[`CreateAction::create_with`]:go[`CreateFunc`]:php[`CreateAction::createUsing`] creates a related record.
- :rust[`EditAction::save_with`]:go[`SaveFunc`]:php[`EditAction::saveUsing`] saves an edit made in a modal.
- :rust[`DeleteAction::delete_with`]:go[`DeleteFunc`]:php[`DeleteAction::deleteUsing`] deletes the record. Give it to every Delete button of the record's row and pages.

Your policy, hooks and events still run around it. See [Changing one action](../resources/lifecycle-hooks.md#changing-one-action) for an example.

If the edit has a page of its own, use :rust[`save_record`]:go[`SaveRecordFunc`]:php[`saveRecord`] on [the resource](../resources/lifecycle-hooks.md#updating-a-record) instead.

## Available methods

This table lists the methods that only built-in actions have. They also have the [methods every action shares](index.md#available-methods).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Read in a modal | `in_modal` | `InModal` | `inModal` | Open the view action over the list. |
| Copied values | `excluded_attributes` | `ExcludedAttributes` | `excludedAttributes` | Leave columns or related records out of a copy. |
| Copied items | `copied_items` | `CopiedItems` | `copiedItems` | Copy the items of a repeater over a relationship. |
| Changed values | `mutate_record_data_with` | `MutateRecordDataFunc` | `mutateRecordDataUsing` | Change the values of a copy before it's validated. |
| Creation | `CreateAction::create_with` | `CreateFunc` | `CreateAction::createUsing` | Replace how a related record is created. |
| Modal edit | `EditAction::save_with` | `SaveFunc` | `EditAction::saveUsing` | Replace how an edit in a modal is saved. |
| Deletion | `DeleteAction::delete_with` | `DeleteFunc` | `DeleteAction::deleteUsing` | Replace how a record's Delete buttons delete. |
