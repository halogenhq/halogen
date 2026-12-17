---
title: Manage related records
description: Manage a record's orders, products or other related records in a table on its Edit and View pages.
type: how-to
related:
  - resources/record-pages
  - resources/nested-resources
  - actions/built-in-actions
  - testing/resources
prerequisites:
  - resources
filament: RelationManager
---

To manage orders on a customer's Edit page, register [resources](index.md) for customers and orders. The order resource supplies the policy and the scope, and the relation manager decides what the team does from the customer's page.

## Generate a related table

Generate the manager from the `Orders` field of `models.Customer`.

```shell
laravel make:halogen-relation-manager Customer Orders
```

The command writes `admin/customer_orders.go`, whose `CustomerOrders` returns the manager, and tells you to list it with `RelationManagers` on the customer resource. `--dir` names another panel package. It takes a `has_many` or a `belongs_to_many` field, and warns when the related model has no name or title column to show its records by. Write a has-one manager with `panels.NewHasOneRelationManager`.

## Declare and register the manager

`panels.NewRelationManager` takes a function that points at the owner's relation field, and returns a `*halogen.RelationManager[O, R, U]` over the owner, the related model and the panel's user. `OrdersManager` builds an order form and a table with status badges, and `RelationManagers` adds it to the customer resource.

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/customers.go#resources/relation-managers/3]{meta='title="admin/customers.go"'}

The resource refuses a manager of another model's relation, and the panel refuses to boot without a resource of the related model:

```text
halogen: the admin panel's customers resource's orders relation manager: the panel has no resource of Order, whose policy and scope bound the manager's records: register one
```

On Edit, users create, edit and delete orders in modals. The server fills the customer's key on a create, and each write needs the customer's `Update`. View keeps **View** on each row and leaves out the controls that write.

## Choose actions

| Setter | Takes | Default |
|---|---|---|
| `HeaderActions` | `action.NewCreateAction`, `NewAttachAction`, `NewAssociateAction`, `NewExportAction`, `NewImportAction` | Create, with Export and Import when the manager has them |
| `RecordActions` | Your record actions, `action.NewEditAction`, `NewDeleteAction`, `NewViewAction`, `NewDetachAction`, `NewDissociateAction` | Edit and Delete |
| `ToolbarActions` | Your bulk actions, `action.NewDetachBulkAction`, `NewDissociateBulkAction` | None |

The header creates, attaches or associates records. A row's actions work on one related record, and the toolbar's on the selection. **Delete** follows the related resource's [trash settings](soft-deletes.md).

## Attach existing records

For a supplier that delivers many products, keep the delivery's details on the link. `Supplier.Products` is a `belongs_to_many` field over the `product_supplier` table, and `Supply` holds the columns of its join row, the preference and the lead time.

::include[../../../go/examples/shop/docs/resources/relation-managers/models/supplier.go#resources/relation-managers/4]{meta='title="models/supplier.go"'}

The manager preloads the choices of **Attach** and searches them by SKU or name, and the supplier resource registers it.

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/5]{meta='title="admin/suppliers.go"'}

Attach and detach need a `belongs_to_many` relation and the related resource's `Update` on each product. Detach removes the link and leaves the product as it is, and a bulk detach checks each product.

Give the join table a unique index on its two keys, unless the picker allows duplicates. When two people attach the same product at once, the index keeps one link, and the second person gets a `422` with **The selected record is invalid.**, as for a product that is attached already.

| Picker setter | Effect |
|---|---|
| `Preload` | Fetch the choices as the modal opens |
| `SearchColumns` | Match the columns that the user types into |
| `QueryFunc` | Narrow the related query further, for the user |
| `AllowDuplicates` | Allow a pair to be linked more than once |
| `PickFromTable` | Add the related resource's table to the picker |
| `SlideOver`, `ModalWidth` | Set the presentation |

To compare, filter and sort products while picking, give the picker the product resource's table. Its button opens a dialog over the modal, whose rows are the products that the picker offers, and the chosen rows fill the picker.

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/6]{meta='title="admin/suppliers.go"'}

Only `AttachAction` and `AssociateAction` have a picker, and only `AttachAction` takes `AllowDuplicates`, so a picker setter elsewhere doesn't compile.

## Show the join row's columns

`table.NewJoinRowIconColumn` draws the preferred flag, and `table.NewJoinRowTextColumn` adds a days suffix to the lead time. Each takes a function over the join row's struct, as `RecordTitleAttribute` takes one over the related model. These columns keep the usual formatters, and the manager reads each page's join rows with one more query. A product that no join row links shows `null`.

`JoinRowForm` lays out its fields over a `*Supply`. **Attach** shows them below its picker, validates them, and writes what they hold into the join row of each product that it links. The edit and View modals show them in a group below the product's own fields, which the form holds under `join_row`, so one save writes the product and its join row in one transaction. Each field's rules and visibility decide what reaches the join row, as they do for the product's fields, and the product's version covers it, so two saves of one link ask which to keep. Without the form, the link takes the columns' defaults, and the boot refuses a field of the manager's own form named `join_row`.

Join columns don't sort or search. The boot refuses a join row of another struct than the manager's, a column name that the product has too, a join column in a resource's own table and a `JoinRowForm` without **Attach** in the header. The modal uploads no file, runs no `AfterStateUpdated` and serves no options, so the boot refuses those fields too, and a `Unique` rule, which a join row can't take:

```text
its JoinRowForm checks lead_time_days with Unique, which a join row can't take: give the join table a unique index
```

## Associate through a foreign key

For a `has_many` field such as `Customer.Orders`, whose orders hold `customer_id`, use `action.NewAssociateAction`. Name another column with the tag's `foreign_key`. `action.NewDissociateAction` clears the link and needs a pointer field for the key, or the boot says `it can't dissociate a record: its foreign key customer_id holds no NULL`. Both check the related resource's `Update` on the order.

## Run application actions

`MarkAsShipped` is the orders resource's own action, and the manager lists it beside **Edit** and **Delete** with `action.NewRecordAction`. Its `Handle` sets the status and the shipment time.

::include[../../../go/examples/shop/docs/resources/relation-managers/shipping/orders.go#resources/relation-managers/7]{meta='title="admin/customer_orders.go"'}

The order must be the customer's, and both the action's `Authorize` and the order policy's `Update` must allow the write. The table refreshes after the run.

Bulk actions go in `ToolbarActions` with `action.NewBulkAction`. A [queued action](../actions/queued-actions.md) finds the owner and the manager again in its job.

## Undo from the toast

For [undoable actions](../actions/undo.md), **Undo** restores the changed fields of the related resource's form for the user who ran them, under its edit page's version check. A soft delete offers **Restore** when the policy allows it.

Both links take the related resource's slug. A nested resource needs a parent in the URL, so neither link shows for one. Write events take the related slug too.

## Arrange and count managers

One manager shows as a section, and several as tabs that the `relation` query parameter selects. `halogen.NewRelationGroup` shares a tab, and the resource's `CombineRelationManagersWithFormTabs` puts the record's form first. An `Eager` manager loads with the page, and the others when they show.

`BadgeFunc` counts a customer's orders on the tab and leaves out zero.

::include[../../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/relation-managers/8]{meta='title="admin/customer_orders.go"'}

The badge reads outside the related resource's scope, so apply any further scope to the count yourself. `VisibleFunc` hides the tab from an owner, and a hidden manager answers `404`.

## Choose declarations and placement

`Title` gives the tab's text, the relation's name in title case by default. `RecordTitleAttribute` names the column that identifies one related record, which **Attach** and **Associate** show and search. `Icon` sets the tab's icon.

`ModelLabel` and `PluralModelLabel` on the manager's table change the words for one record and several, such as the Create action's **New order**. Words give the plural too; a catalog's label needs both.

The manager holds its own form, rules, mutations, write hooks, form lock, toasts and replaced writes, with the signatures of a resource's: `RulesFunc`, `MutateBeforeCreate`, `BeforeSave`, `FormLockedFunc`, `SavedNotificationFunc`, `CreateRecordFunc` and the rest. The related resource's hooks don't run on its writes. A relationship select in its form searches its options and opens the table of `TableSelect`. The boot refuses the [option forms](../forms/relationship-select.md#create_option_form) there, which the related resource's own form can have.

Keep infolists, scopes, navigation and global search on the related resource: `RelationManager` has none of them, nor redirects. Choose a [relation page](record-pages.md) for a list of its own, or a [nested resource](nested-resources.md) for full pages of the children.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Let users undo](../actions/undo.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
