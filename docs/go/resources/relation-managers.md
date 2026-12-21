---
title: Manage related records
description: Manage a record's orders, products or other related records in a table on its Edit and View pages, with modals, attach, join rows and actions.
type: how-to
related:
  - resources/record-pages
  - resources/nested-resources
  - actions/reference
  - testing/resources
prerequisites:
  - resources
filament: RelationManager
---

To manage orders on a customer's Edit page, register [resources](index.md) for customers and orders. The order resource supplies the policy and the scope, and the relation manager decides what the team does from the customer's page.

## Generate a related table

Generate the manager from the `Orders` field of `models.Customer`.

```shell
laravel make:halogen-relation-manager Customer Orders --generate
```

The command writes `admin/customer_orders.go`, whose `CustomerOrders` returns the manager, and tells you to list it with `RelationManagers` on the customer resource. `--generate` fills the form, the table and the filters in [from the orders' table](create-a-resource.md#read-what-it-wrote), and leaves out what the relation fills: the foreign key, or the type and the key of a morph. Without it the form is empty. `--dir` names another panel package.

The command takes a `has_many`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` or `morphed_by_many` field, and warns when the related model has no name or title column to show its records by. A relation with a join table gets **Attach** and **Detach** when the related model has such a column. Write a has-one manager with `panels.NewHasOneRelationManager`.

## Declare and register the manager

`panels.NewRelationManager` takes a function that points at the owner's relation field, and returns a `*halogen.RelationManager[O, R, U]` over the owner, the related model and the panel's user. `OrdersManager` builds an order form and a table with status badges, and `RelationManagers` adds it to the customer resource.

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/customers.go#resources/relation-managers/3]{meta='title="admin/customers.go"'}

A resource refuses a manager of another model's relation when the panel registers. The panel needs a resource of the related model, whose policy and scope bound the manager's records, or `Register` fails:

```text
halogen: the admin panel's customers resource's orders relation manager: the panel has no resource of Order, whose policy and scope bound the manager's records: register one
```

On Edit, users create, edit and delete orders in modals. The server fills the customer's key on a create, and each write needs the customer's `Update`. View keeps **View** on each row and leaves out the controls that write.

## Choose actions

| Setter | Takes | Default |
|---|---|---|
| `HeaderActions` | `action.NewCreateAction`, `NewAttachAction`, `NewAssociateAction`, `NewExportAction`, `NewImportAction` | Create, or none over a `has_many_through` relation |
| `RecordActions` | Your record actions, `action.NewEditAction`, `NewDeleteAction`, `NewViewAction`, `NewDetachAction`, `NewDissociateAction` | Edit and Delete |
| `ToolbarActions` | Your bulk actions, `action.NewDetachBulkAction`, `NewDissociateBulkAction` | None |

The header creates, attaches or associates records. Until `HeaderActions` replaces it, it also shows **Export** and **Import** when the manager's `Export` and `Import` declare them. A row's actions work on one related record, and the toolbar's on the selection. **Delete** follows the related resource's [trash settings](soft-deletes.md).

The relation decides what **Create** writes and how existing records link to the owner:

| Relation | Create | Links |
|---|---|---|
| `has_many`, `has_one` | Fills the foreign key | `action.NewAssociateAction` and `NewDissociateAction` |
| `morph_many` | Fills the morph's type and key | `action.NewAssociateAction` and `NewDissociateAction` |
| `belongs_to_many`, `morph_to_many`, `morphed_by_many` | Attaches the record | `action.NewAttachAction` and `NewDetachAction` |
| `has_many_through` | Only with a create of the manager's own | None |

## Attach existing records

For a supplier that delivers many products, keep the delivery's details on the link. `Supplier.Products` is a `belongs_to_many` field over the `product_supplier` table, and `Supply` holds the columns of its join row, the preference and the lead time.

::include[../../../go/examples/shop/docs/resources/relation-managers/models/supplier.go#resources/relation-managers/4]{meta='title="models/supplier.go"'}

The manager preloads the choices of **Attach** and searches them by SKU or name, and the supplier resource registers it.

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/5]{meta='title="admin/suppliers.go"'}

Attach and detach need a relation with a join table and the related resource's `Update` on each product. Detach removes the link and leaves the product as it is, and a bulk detach checks each product.

A `morph_to_many` field and its inverse, `morphed_by_many`, attach and detach the same way over a polymorphic join table, whose type and key columns the tag's `name` prefixes. Each attach writes the owner's morph name into the type column, and the manager reads only the join rows of the owner's type, so a link of one model's record never shows under another model's record with the same key.

Give the join table a unique index on its keys, unless the picker allows duplicates. When two people attach the same product at once, the index keeps one link, and the second person gets a `422` with **The selected record is invalid.**, as for a product that is attached already.

| Picker setter | Effect |
|---|---|
| `Preload` | Fetch the choices as the modal opens |
| `SearchColumns` | Match the named columns, in place of `RecordTitleAttribute` |
| `QueryFunc` | Narrow the related query further, for the user |
| `AllowDuplicates` | Offer the records that the owner has already, for a join table without a unique index |
| `PickFromTable` | Add the related resource's table to the picker |
| `SlideOver`, `ModalWidth` | Set the presentation |

To compare, filter and sort products while picking, give the picker the product resource's table. Its button opens a dialog over the modal, whose rows are the products that the picker offers, and the chosen rows fill the picker.

::include[../../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/6]{meta='title="admin/suppliers.go"'}

Only `AttachAction` and `AssociateAction` have a picker, and only `AttachAction` takes `AllowDuplicates`, so a picker setter elsewhere doesn't compile. `Register` refuses a header that holds an action twice.

## Show and edit the join row [#show-the-join-rows-columns]

`table.NewJoinRowIconColumn` draws the preferred flag, and `table.NewJoinRowTextColumn` adds a days suffix to the lead time. Each takes a function over the join row's struct, as `RecordTitleAttribute` takes one over the related model. These columns keep the usual formatters, and the manager reads each page's join rows with one more query. Join columns don't sort or search.

`JoinRowForm` lays out the link's values over a `*Supply`. **Attach** shows its fields below the picker, validates them, and writes what they hold into the join row of each product that it links. A column that no field writes keeps its default. The edit and View modals show the fields in a group below the product's own, which the form holds under `join_row`. One save writes the product and its join row in one transaction. Each field's rules and visibility decide what reaches the join row, as they do for the product's own fields. The product's version covers the join row too, so two saves of one link ask which to keep.

`Register` refuses:

- A `JoinRowForm` without **Attach** in the header, or over a relation without a join table.
- A join column over another struct than the `JoinRowForm`'s, or whose name the product has too.
- A join column in a resource's own table.
- A field of the manager's form named `join_row`.
- A file field and an `AfterStateUpdated`, since the attach modal uploads no file and sends no state.
- A relationship select, and a select that loads its options from the server. Give it `Options` instead.
- A `Unique` rule, which a join row can't take:

```text
its JoinRowForm checks lead_time_days with Unique, which a join row can't take: give the join table a unique index
```

## Associate through a foreign key

For a `has_many` field such as `Customer.Orders`, whose orders hold `customer_id`, use `action.NewAssociateAction`. Name another column with the tag's `foreign_key`. `action.NewDissociateAction` clears the link. Both check the related resource's `Update` on the order. Dissociating writes `NULL`, so the key needs a pointer field, or `Register` says `it can't dissociate a record: its foreign key customer_id holds no NULL`.

## Associate through a morph

A `morph_many` field's records point at their owner by a type and a key. The team keeps notes on its suppliers: `Supplier.Notes` names `notable`, `Note`'s `morph_to` field, which reads `notable_type` and `notable_id`. Both are pointers, since a note waits unfiled until someone associates it.

::include[../../../go/examples/shop/docs/resources/relation-managers/notes/models/note.go#resources/relation-managers/supplier-notes-models]{meta='title="models/note.go"'}

`action.NewAssociateAction` offers the notes that aren't the supplier's and writes the supplier's morph name and key into each note it links. `action.NewDissociateAction` clears both columns.

::include[../../../go/examples/shop/docs/resources/relation-managers/notes/admin/suppliers.go#resources/relation-managers/supplier-notes]{meta='title="admin/supplier_notes.go"'}

**Create** fills both columns, and so does the manager before its `CreateRecordFunc` or the Create action's `CreateFunc` receives the note. Associate and dissociate check the related resource's `Update` on each note. Dissociating writes `NULL` to both columns, so both fields need pointers, or `Register` fails:

```text
halogen: the admin panel's suppliers resource: a relation manager: it can't dissociate a record: its columns notable_type and notable_id hold no NULL. Make both of Note's fields pointers, or remove action.NewDissociateAction and action.NewDissociateBulkAction
```

## List records through another relation

`Customer.Items` reaches what a customer bought through their orders, with the tag `model:"has_many_through,through=orders.items"`. Its manager lists, searches, sorts and views the items and runs their actions, under the order item resource's policy and scope.

::include[../../../go/examples/shop/docs/resources/relation-managers/purchases/items.go#resources/relation-managers/customer-items]{meta='title="admin/customer_items.go"'}

An item belongs to an order, so nothing relates it to the customer directly. The header has no **Create** by default, and `Register` refuses an attach, a detach, an associate and a dissociate on such a manager. `action.NewCreateAction` needs a create of the manager's own that puts the record where the relation reaches it, the manager's `CreateRecordFunc` or the action's `CreateFunc`:

```text
halogen: the admin panel's customers resource: a relation manager: its create action creates through the items relation, a has_many_through, which only reads: give the action its own create with CreateFunc, or the manager a CreateRecordFunc, or leave the action out of HeaderActions
```

Rows edit and delete the items themselves, as their own resource does, unless `RecordActions` sets others. This manager keeps **View** alone.

## Run application actions

`MarkAsShipped` is the orders resource's own action, and the manager lists it beside **Edit** and **Delete** with `action.NewRecordAction`. Its `Handle` sets the status and the shipment time.

::include[../../../go/examples/shop/docs/resources/relation-managers/shipping/orders.go#resources/relation-managers/7]{meta='title="admin/customer_orders.go"'}

The order must be the customer's, and both the action's `Authorize` and the order policy's `Update` must allow the write. The table refreshes after the run.

Bulk actions go in `ToolbarActions` with `action.NewBulkAction`. A [queued action](../../actions/queued-actions.md) finds the owner and the manager again in its job.

## Undo from the toast

For [undoable actions](../../actions/results.md#undo), **Undo** restores the changed fields of the related resource's form for the user who ran them, under its edit page's version check. A soft delete offers **Restore** when the policy allows it.

Both links take the related resource's slug. A nested resource needs a parent in the URL, so neither link shows for one. Write events take the related slug too.

## Arrange and count managers

One manager shows as a section, and several as tabs that the `relation` query parameter selects, as in `?relation=orders`. `halogen.NewRelationGroup` gathers managers in one tab, and the resource's `CombineRelationManagersWithFormTabs` puts the record's form first, in the same row of tabs. A manager loads its table when its tab first shows. `Eager` sends it with the page. `HiddenOn(schema.OperationEdit)` leaves the manager off the Edit page, for related records that the edit form writes already, and its endpoints answer that page with a `404`. `HiddenOn(schema.OperationView)` does the same for View, and `schema.OperationCreate` stops the boot, since no manager shows there.

`BadgeFunc` counts a customer's orders on the tab and leaves out zero.

::include[../../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/relation-managers/8]{meta='title="admin/customer_orders.go"'}

The badge reads the owner's records itself, outside the related resource's scope, so apply any further scope to the count yourself. `VisibleFunc` hides the tab from an owner, and a hidden manager's endpoints answer `404`.

## Choose declarations and placement

`Title` gives the tab's text, the relation's name in title case by default, and `Icon` its icon. `RecordTitleAttribute` names the column that identifies one related record, which **Attach** and **Associate** show and search. `Register` refuses either action without it.

`ModelLabel` and `PluralModelLabel` on the manager's table change the words for one record and several, as the modal's heading and the Create action's label read them. Words give the plural too, and a catalog's label needs both.

The manager holds its own rules, mutations, write hooks, form lock, toasts and replaced writes, with the signatures of a resource's: `RulesFunc`, `MutateBeforeCreate`, `BeforeSave`, `FormLockedFunc`, `SavedNotificationFunc`, `CreateRecordFunc` and the rest. These run on the manager's writes, and the related resource's own hooks don't.

A relationship select in the manager's form searches its options and opens the table of `TableSelect`. `Register` refuses the [option forms](../../forms/relationship-select.md#manage-records-in-a-modal) there, which the related resource's own form can have.

Keep infolists, scopes, navigation and global search on the related resource: `RelationManager` has none of them, nor redirects. Choose a [relation page](record-pages.md) for a list of its own, or a [nested resource](nested-resources.md) for full pages of the children. `halogen.NewResourceRelationManager` lists a nested resource as a manager too, with the nested list's table, actions and policy: [List the records in a relation manager](nested-resources.md#list-the-records-in-a-relation-manager).

## See also

- Reference: [Built-in actions](../../actions/reference.md#built-in-actions)
- How-to: [Let users undo](../../actions/results.md#undo)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
