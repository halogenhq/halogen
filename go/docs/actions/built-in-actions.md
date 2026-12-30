# Built-in Actions

Use Halogen's own actions to view, edit, copy, delete, restore, import and export records.

## Introduction

Most resources need the same few actions, so Halogen comes with them. A built-in action already knows how to do its job and which policy to ask. You only have to list it.

For example, this row menu lets your team read an order in a side sheet, edit it or delete it:

```go title="admin/orders.go" preview="An order row with an open menu offering View, Edit and Delete."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderActions reads an order in a wide slide-over, edits it on its page,
// and deletes it.
func OrderActions(orders *halogen.Resource[models.Order, models.User]) *halogen.Resource[models.Order, models.User] {
	return orders.RecordActions(action.NewActionGroup(
		action.NewViewAction().
			InModal().
			SlideOver().
			ModalWidth(schema.WidthLG),
		action.NewEditAction(),
		action.NewDeleteAction(),
	))
}

```

## Choosing a built-in action

You'll find these functions in the `action` package. Each one asks your resource's [policy](../users/authorization.md) and hides when the user may not run it:

| Action | In code | Asks the policy for |
|---|---|---|
| View | `NewViewAction` | `View`, or `Update` if there is no view check |
| Edit | `NewEditAction` | `Update` |
| Copy | `NewReplicateAction` | `View` and `Create`, then `Replicate` if there is one |
| Delete | `NewDeleteAction`, `NewDeleteBulkAction` | `Delete`, for each record |
| Restore | `NewRestoreAction`, `NewRestoreBulkAction` | `Restore`, for each record |
| Delete for good | `NewForceDeleteAction`, `NewForceDeleteBulkAction` | `ForceDelete`, for each record |

The names that contain `Bulk` go in the toolbar and run on the [selected records](bulk-actions.md). The others go in a row, a menu or the header of a record's page.

Some built-in actions belong to one feature. The page of that feature shows how to use them:

| Action | In code | Read more |
|---|---|---|
| Export | `NewExportAction`, `NewExportBulkAction` | [Exporting](../resources/exporting.md) |
| Import | `NewImportAction` | [Importing](../resources/importing.md) |
| Save a section | `NewSaveSectionAction` | [Saving one section](../resources/editing-records.md#saving-one-section) |
| Sign in as a user | `accounts.NewImpersonateAction` | [Impersonation](../users/impersonation.md) |
| Create a related record | `NewCreateAction` | [Relationships](../resources/managing-relationships.md) |
| Attach and detach | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | [Relationships](../resources/managing-relationships.md) |
| Associate and dissociate | `NewAssociateAction`, `NewDissociateAction`, `NewDissociateBulkAction` | [Relationships](../resources/managing-relationships.md) |

These actions check access in their own way:

- An import asks the policy for `import`, or `create` if you have no import check.
- An export asks whether the user may list the records and export them.
- Signing in as a user needs `CanImpersonate` on the person who does it. The other user must be allowed into the panel. Someone who can do it themselves is protected by default.

- Saving a section asks for `update`, as the whole edit page does.
- Creating a related record asks the related resource's policy for `create`.
- Attaching, detaching, associating and dissociating ask the related resource's policy for `update`, for each record.

## Viewing and editing

**View** and **Edit** open the record's own page. If your team should read a record without leaving the list, call `InModal` on the view action, as the first example does. You may also change its [side](modals.md#sliding-in-from-the-side) and [width](modals.md#customizing-the-modal), as for any modal.

If your resource [edits in a modal](../resources/listing-records.md#simple-resources), **Edit** opens that modal.

## Copying a record

If your team often adds a product that is almost the same as another, you may let them start from a copy using `action.NewReplicateAction`. It goes on the product's own list and pages, not in a [relation manager](../resources/managing-relationships.md).

A slug and a product code must be unique, so the copy needs values of its own. Set them using `MutateRecordDataFunc`. To leave columns out of the copy, use `ExcludedAttributes`:

```go title="admin/products.go" preview="A product row with an open menu offering Edit, Duplicate as a variant and Delete."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ProductActions copies a product into a draft variant, with a slug and a
// SKU of its own and none of the original's photos.
func ProductActions(products *halogen.Resource[models.Product, models.User]) *halogen.Resource[models.Product, models.User] {
	return products.RecordActions(action.NewActionGroup(
		action.NewEditAction(),
		action.NewReplicateAction().
			Label("Duplicate as a variant").
			ExcludedAttributes(func(p *models.Product) []any { return []any{&p.Images} }).
			MutateRecordDataFunc(func(data *form.FormData[models.Product], product *models.Product) {
				data.Set(&data.Record().Slug, product.Slug+"-variant")
				data.Set(&data.Record().SKU, product.SKU+"-V")
				data.Set(&data.Record().Status, models.ProductStatusDraft)
			}),
		action.NewDeleteAction(),
	))
}

```

Halogen creates the copy as if someone had filled in the create form. It validates the values, runs your [create hooks](../resources/lifecycle-hooks.md) and sends the `RecordCreated` event. If a unique value is already taken, the answer is `422` and nothing is saved.

To copy a record, a user must be allowed to read it and to create one. If some records shouldn't be copied, add a `Replicate` check to the [policy](../users/policies.md#reading-a-record-its-history-and-the-trash).

Some values don't come along:

- Passwords start empty.
- Uploaded files stay with the original, so the copy starts without them.
- Fields that the user may not see or change aren't copied.

### Copying the items of a repeater

When a customer places the same order again, your team shouldn't have to type every item. By default, the items of a [related repeater](../forms/repeater.md#editing-related-records) stay with the original. To copy them too, pass the relationship to `CopiedItems`:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// OrderAgain copies an order with its items, under a number of its own.
func OrderAgain() action.Item {
	return action.NewReplicateAction().
		Label("Order again").
		CopiedItems(func(o *models.Order) []any { return []any{&o.Items} }).
		MutateRecordDataFunc(func(data *form.FormData[models.Order], order *models.Order) {
			data.Set(&data.Record().Number, order.Number+"-2")
			data.Set(&data.Record().Status, models.OrderStatusPending)
		})
}

```

Each item becomes a new record in the same order, along with the items of the repeaters inside it. A repeater that [edits a join table](../forms/repeater.md#editing-a-join-table) copies its links instead, with their values. You may return several relationships.

The [create form](../forms/index.md) needs a repeater for each relationship you name, or the panel doesn't start.

To change the items or leave some out, change `data.Record().Items` in `MutateRecordDataFunc`. The links of a many-to-many repeater aren't there.

The policy of the items' own resource decides who may create them. If it refuses the user, the copy is made without the items, and the message after it names what stayed behind, such as "10265-2 (not copied: Items)". To refuse the whole copy instead, say so in the `Replicate` check of the order's policy.

### Leaving out tags and other choices

If a field lets your team choose several related records, such as the tags of a product, the copy has the same ones. To start without them, pass the relationship to `ExcludedAttributes`, as in `&p.Tags`.

A plugin may add a value that copies itself too, such as a set of files. Leave it out by its field, as in `&p.Photos`.

## Deleting and restoring

By default, **Delete** removes the record for good, so it asks for confirmation first. This is also true for a selection.

If your resource [keeps deleted records](../resources/deleting-records.md), **Delete** runs right away, because the toast offers to restore the record. You may also list actions that restore a record or delete it permanently. Put the ones for a single record in the row and the `Bulk` ones in the toolbar:

```go title="admin/customers.go" preview="The Customers list with Ethan Carter selected and Restore, Delete and Delete permanently buttons above the table."
customers.
	RecordActions(action.NewActionGroup(
		action.NewEditAction(),
		action.NewDeleteAction(),
		action.NewRestoreAction(),
		action.NewForceDeleteAction(),
	)).
	ToolbarActions(
		action.NewDeleteBulkAction(),
		action.NewRestoreBulkAction(),
		action.NewForceDeleteBulkAction(),
	)
```

In a row, both appear only on deleted records, so add the [filter that finds them](../resources/deleting-records.md#trashed-filter).

**Restore** runs right away. A permanent delete always asks for confirmation. If someone selects every record that a list matches, they also have to type how many there are.

## Customizing a built-in action

A built-in action has the same methods as [your own](index.md#customizing-the-button). Call them on the value the function returns. For example, you may give a delete your own words and icon:

```go title="admin/orders.go" preview="A confirmation titled Discard this order, which says that its invoice stays, with a red Yes, discard it button beside Cancel."

// DiscardOrder is Delete in the shop's own words.
func DiscardOrder() action.Item {
	return action.NewDeleteAction().
		Label("Discard").
		Icon(schema.IconPackageX).
		ModalHeading("Discard this order?").
		ModalDescription("Its invoice stays with your accountant.").
		ModalSubmitActionLabel("Yes, discard it")
}

```

What you don't set keeps Halogen's words, in the language of the user. If you only set a label, the modal uses it too, as in “Discard “10265””.

These words also work for an export and an import. Call the methods on `NewExportAction` or `NewImportAction`. An edit or a view that opens a page has no modal, so only its label and icon show.

To change the words of an action in the whole panel, use its [translations](../panels/languages.md).

### Showing it on some records

A built-in action may suit only some records. For example, your team may delete a product while it's a draft, but keep the ones that were on sale. Pass a check of the record to `VisibleFunc`:

```go title="admin/products.go"

// DeleteDraft is Delete on the products that were never on sale.
func DeleteDraft() action.Item {
	return action.NewDeleteAction().
		VisibleFunc(func(p *models.Product) bool { return p.Status == models.ProductStatusDraft })
}

```

The server checks the record again when the action runs. It refuses a hidden action, and a bulk action skips the records you hide it on.

:::warning
**View** and **Edit** open a page, and hiding the button doesn't close that page. To keep someone out of it, answer in the [policy](../users/authorization.md).
:::

An action that has no record yet has no `VisibleFunc`: creating, attaching, associating, importing and exporting. Your policy decides who sees those. No built-in action has a `DisabledFunc`.

### Replacing how it saves

Sometimes a row shouldn't be written or deleted in the usual way. You may give one action a function of its own:

- `CreateFunc` creates a related record.
- `SaveFunc` saves an edit made in a modal.
- `DeleteFunc` deletes the record. Give it to every Delete button of the record's row and pages.

Your policy, hooks and events still run around it. See [Changing one action](../resources/lifecycle-hooks.md#changing-one-action) for an example.

If the edit has a page of its own, use `SaveRecordFunc` on [the resource](../resources/lifecycle-hooks.md#updating-a-record) instead.

## Available methods

This table lists the methods that only built-in actions have. They also have the [methods every action shares](index.md#available-methods).

| Option | Method | Does |
|---|---|---|
| Read in a modal | `InModal` | Open the view action over the list. |
| Copied values | `ExcludedAttributes` | Leave columns or related records out of a copy. |
| Copied items | `CopiedItems` | Copy the items of a repeater over a relationship. |
| Changed values | `MutateRecordDataFunc` | Change the values of a copy before it's validated. |
| Creation | `CreateFunc` | Replace how a related record is created. |
| Modal edit | `SaveFunc` | Replace how an edit in a modal is saved. |
| Deletion | `DeleteFunc` | Replace how a record's Delete buttons delete. |
