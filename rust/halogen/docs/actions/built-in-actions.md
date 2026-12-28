# Built-in Actions

Use Halogen's own actions to view, edit, copy, delete, restore, import and export records.

## Introduction

Most resources need the same few actions, so Halogen comes with them. A built-in action already knows how to do its job and which policy to ask. You only have to list it.

For example, this row menu lets your team read an order in a side sheet, edit it or delete it:

```rs title="src/admin/resources/orders.rs" preview="An order row with an open menu offering View, Edit and Delete."
use halogen::Width;
use halogen::action::{ActionGroup, Actions, DeleteAction, EditAction, ViewAction};

use crate::admin::resources::OrderResource;

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.group(
        ActionGroup::new()
            .add_with::<ViewAction>(|definition| {
                definition.in_modal().slide_over().modal_width(Width::Large)
            })
            .add::<EditAction>()
            .add::<DeleteAction>(),
    )
}
```

## Choosing a built-in action

You'll find these types in `halogen::action`. Each one asks your resource's [policy](../users/authorization.md) and hides when the user may not run it:

| Action | In code | Asks the policy for |
|---|---|---|
| View | `ViewAction` | `view`, or `update` if there is no view check |
| Edit | `EditAction` | `update` |
| Copy | `ReplicateAction` | `view` and `create`, then `replicate` if there is one |
| Delete | `DeleteAction`, `DeleteBulkAction` | `delete`, for each record |
| Restore | `RestoreAction`, `RestoreBulkAction` | `restore`, for each record |
| Delete for good | `ForceDeleteAction`, `ForceDeleteBulkAction` | `force_delete`, for each record |

The names that contain `Bulk` go in the toolbar and run on the [selected records](bulk-actions.md). The others go in a row, a menu or the header of a record's page.

Some built-in actions belong to one feature. The page of that feature shows how to use them:

| Action | In code | Read more |
|---|---|---|
| Export | `add_export`, `halogen::export::ExportBulkAction` | [Exporting](../resources/exporting.md) |
| Import | `add_import` | [Importing](../resources/importing.md) |
| Save a section | `SaveSectionAction` | [Saving one section](../resources/editing-records.md#saving-one-section) |
| Sign in as a user | `ImpersonateAction` | [Impersonation](../users/impersonation.md) |
| Create a related record | `CreateAction` | [Relationships](../resources/managing-relationships.md) |
| Attach and detach | `AttachAction`, `DetachAction`, `DetachBulkAction` | [Relationships](../resources/managing-relationships.md) |
| Associate and dissociate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | [Relationships](../resources/managing-relationships.md) |

These actions check access in their own way:

- An import asks the policy for `import`, or `create` if you have no import check.
- An export asks whether the user may list the records and export them.
- Signing in as a user needs `can_impersonate` on the person who does it. The other user must be allowed into the panel. Someone who can do it themselves is protected by default.

- Saving a section asks for `update`, as the whole edit page does.
- Creating a related record asks the related resource's policy for `create`.
- Attaching, detaching, associating and dissociating ask the related resource's policy for `update`, for each record.

## Viewing and editing

**View** and **Edit** open the record's own page. If your team should read a record without leaving the list, call `in_modal` on the view action, as the first example does. You may also change its [side](modals.md#sliding-in-from-the-side) and [width](modals.md#customizing-the-modal), as for any modal.

If your resource [edits in a modal](../resources/listing-records.md#simple-resources), **Edit** opens that modal.

## Copying a record

If your team often adds a product that is almost the same as another, you may let them start from a copy using `ReplicateAction`. It goes on the product's own list and pages, not in a [relation manager](../resources/managing-relationships.md).

A slug and a product code must be unique, so the copy needs values of its own. Set them using `mutate_record_data_with`. To leave columns out of the copy, use `excluded_attributes`:

```rs title="src/admin/resources/products.rs" preview="A product row with an open menu offering Edit, Duplicate as a variant and Delete."
use halogen::action::{
    ActionGroup, Actions, DeleteAction, EditAction, ReplicateAction,
};

use crate::admin::resources::ProductResource;
use crate::models::{Product, ProductStatus};

pub fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
    actions.group(
        ActionGroup::new()
            .add::<EditAction>()
            .add_with::<ReplicateAction>(|definition| {
                definition
                    .label("Duplicate as a variant")
                    .excluded_attributes([Product::images])
                    .mutate_record_data_with(|data, product: &Product| {
                        data.insert(
                            Product::slug,
                            format!("{}-variant", product.slug),
                        );
                        data.insert(Product::sku, format!("{}-V", product.sku));
                        data.insert(Product::status, ProductStatus::Draft);
                    })
            })
            .add::<DeleteAction>(),
    )
}
```

Halogen creates the copy as if someone had filled in the create form. It validates the values, runs your [create hooks](../resources/lifecycle-hooks.md) and sends the `RecordCreated` event. If a unique value is already taken, the answer is `422` and nothing is saved.

To copy a record, a user must be allowed to read it and to create one. If some records shouldn't be copied, add a `replicate` check to the [policy](../users/policies.md#reading-a-record-its-history-and-the-trash).

Some values don't come along:

- Passwords start empty.
- Uploaded files stay with the original, so the copy starts without them.
- Fields that the user may not see or change aren't copied.

### Copying the items of a repeater

When a customer places the same order again, your team shouldn't have to type every item. By default, the items of a [related repeater](../forms/repeater.md#editing-related-records) stay with the original. To copy them too, pass the relationship to `copied_items`:

```rs title="src/admin/resources/orders.rs"
use halogen::action::{Actions, ReplicateAction};

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderStatus};

pub fn record_actions(actions: Actions<OrderResource>) -> Actions<OrderResource> {
    actions.add_with::<ReplicateAction>(|definition| {
        definition
            .label("Order again")
            .copied_items(Order::items)
            .mutate_record_data_with(|data, order: &Order| {
                data.insert(Order::number, format!("{}-2", order.number));
                data.insert(Order::status, OrderStatus::Pending);
            })
    })
}
```

Each item becomes a new record in the same order, along with the items of the repeaters inside it. A repeater that [edits a join table](../forms/repeater.md#editing-a-join-table) copies its links instead, with their values. For several relationships, pass a tuple.

The [create form](../forms/index.md) needs a repeater for each relationship you name, or the panel doesn't start.

To change the items or leave some out, read them with `data.items(Order::items)` in `mutate_record_data_with`, and write them back with `data.insert_items`.

The policy of the items' own resource decides who may create them. If it refuses the user, the copy is made without the items, and the message after it names what stayed behind, such as "10265-2 (not copied: Items)". To refuse the whole copy instead, say so in the `replicate` check of the order's policy.

### Leaving out tags and other choices

If a field lets your team choose several related records, such as the tags of a product, the copy has the same ones. To start without them, pass the relationship to `excluded_attributes`, as in `Attribute::relationship(Product::tags)`.

A plugin may add a value that copies itself too, such as a set of files. Leave it out by its field's name, as in `Attribute::related_value("photos")`.

## Deleting and restoring

By default, **Delete** removes the record for good, so it asks for confirmation first. This is also true for a selection.

If your resource [keeps deleted records](../resources/deleting-records.md), **Delete** runs right away, because the toast offers to restore the record. You may also list actions that restore a record or delete it permanently. Put the ones for a single record in the row and the `Bulk` ones in the toolbar:

```rs title="src/admin/resources/customers.rs" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."
fn record_actions(actions: Actions<Self>) -> Actions<Self> {
    actions.group(
        ActionGroup::new()
            .add::<EditAction>()
            .add::<DeleteAction>()
            .add::<RestoreAction>()
            .add::<ForceDeleteAction>(),
    )
}

fn toolbar_actions(actions: BulkActions<Self>) -> BulkActions<Self> {
    actions
        .add::<DeleteBulkAction>()
        .add::<RestoreBulkAction>()
        .add::<ForceDeleteBulkAction>()
}
```

In a row, both appear only on deleted records, so add the [filter that finds them](../resources/deleting-records.md#trashed-filter).

**Restore** runs right away. A permanent delete always asks for confirmation. If someone selects every record that a list matches, they also have to type how many there are.

## Customizing a built-in action

A built-in action has the same methods as [your own](index.md#customizing-the-button). Pass a function to `add_with` to call them. For example, you may give a delete your own words and icon:

```rs title="src/admin/resources/orders.rs" preview="A confirmation titled Discard this order, which says that its invoice stays, with a red Yes, discard it button beside Cancel."
use halogen::Icon;
use halogen::action::{Actions, DeleteAction};

use crate::admin::resources::OrderResource;

pub fn edit_header_actions(
    actions: Actions<OrderResource>,
) -> Actions<OrderResource> {
    actions.add_with::<DeleteAction>(|action| {
        action
            .label("Discard")
            .icon(Icon::PackageX)
            .modal_heading("Discard this order?")
            .modal_description("Its invoice stays with your accountant.")
            .modal_submit_action_label("Yes, discard it")
    })
}
```

What you don't set keeps Halogen's words, in the language of the user. If you only set a label, the modal uses it too, as in “Discard “10265””.

These words also work for an export and an import. Pass a function to `add_export_with` or `add_import_with` to set them. An edit or a view that opens a page has no modal, so only its label and icon show.

To change the words of an action in the whole panel, use its [translations](../panels/languages.md).

### Showing it on some records

A built-in action may suit only some records. For example, your team may delete a product while it's a draft, but keep the ones that were on sale. Pass a check of the record to `visible_with`:

```rs title="src/admin/resources/products.rs"
use halogen::action::{Actions, DeleteAction};

use crate::admin::resources::ProductResource;
use crate::models::ProductStatus;

pub fn record_actions(actions: Actions<ProductResource>) -> Actions<ProductResource> {
    actions.add_with::<DeleteAction>(|action| {
        action.visible_with(|product| product.status == ProductStatus::Draft)
    })
}
```

The server checks the record again when the action runs. It refuses a hidden action, and a bulk action skips the records you hide it on.

:::warning
**View** and **Edit** open a page, and hiding the button doesn't close that page. To keep someone out of it, answer in the [policy](../users/authorization.md).
:::

### Replacing how it saves

Sometimes a row shouldn't be written or deleted in the usual way. You may give one action a function of its own:

- `CreateAction::create_with` creates a related record.
- `EditAction::save_with` saves an edit made in a modal.
- `DeleteAction::delete_with` deletes the record. Give it to every Delete button of the record's row and pages.

Your policy, hooks and events still run around it. See [Changing one action](../resources/lifecycle-hooks.md#changing-one-action) for an example.

If the edit has a page of its own, use `save_record` on [the resource](../resources/lifecycle-hooks.md#updating-a-record) instead.

## Available methods

This table lists the methods that only built-in actions have. They also have the [methods every action shares](index.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Read in a modal | `in_modal` | Open the view action over the list. |
| Copied values | `excluded_attributes` | Leave columns or related records out of a copy. |
| Copied items | `copied_items` | Copy the items of a repeater over a relationship. |
| Changed values | `mutate_record_data_with` | Change the values of a copy before it's validated. |
| Creation | `CreateAction::create_with` | Replace how a related record is created. |
| Modal edit | `EditAction::save_with` | Replace how an edit in a modal is saved. |
| Deletion | `DeleteAction::delete_with` | Replace how a record's Delete buttons delete. |
