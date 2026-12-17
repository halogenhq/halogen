---
title: Manage related records
description: Manage related records from their owner’s page.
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

To manage orders on a customer’s Edit page, register [resources](index.md) for customers and orders. The order resource supplies the policy and the scope, and the manager decides what the team does from the customer’s page.

## Generate a related table

Generate the manager from `Customer::orders`.

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The command writes the manager's file and adds the manager to its owner's hooks. It takes has-many, has-one and belongs-to-many relations.

## Declare and register the manager

`#[halogen::relation_manager]` goes on the manager's `impl halogen::RelationManagerHooks`, whose methods the compiler checks against the trait. The two declarations below show both sides of the registration. `OrdersRelationManager` builds an order form and a table with status badges, and `CustomerResource::relation_managers` adds the manager to the customer.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/3]{meta='title="src/admin/relation_managers/orders.rs"'}

When the generated files stay apart, import the manager in the resource's module. The registration checks the owner's type, and the boot check needs a resource of the related model.

On Edit, users create, edit and delete orders. The server fills the customer's key on a create, and each write needs the customer's `update`. View keeps **View** on each row and leaves out the controls that write. Both layouts keep to the form's width.

## Choose actions

| Method | Builder | Default |
|---|---|---|
| `header_actions` | `HeaderActions<Self>` | Create |
| `record_actions` | `Actions<Self>` | Edit and Delete |
| `toolbar_actions` | `BulkActions<Self>` | Empty |

The header creates, attaches or associates records. A row's actions work on one related record, and the toolbar's on the selection. **Delete** follows the related resource's [trash settings](soft-deletes.md).

## Attach existing records

For a supplier that delivers many products, keep the delivery's details on the link. `Supplier::products` names `Supply` as the second type of `BelongsToMany`, and its `#[join_row]` names the table and declares the preference and the lead time.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/4]{meta='title="src/models/supplier.rs"'}

Bring `Supplier`, `Supply` and `SupplierPolicy` into the manager's module. The manager preloads the choices of **Attach** and searches them by SKU or name, and the supplier resource registers it.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/5]{meta='title="src/admin/relation_managers/products.rs"'}

Attach and detach need a belongs-to-many relation and update access to the related record. Detach removes the link and leaves the product as it is, and a bulk detach checks each product.

Give the join table a unique index on its two keys, unless the picker allows duplicates. When two people attach the same product at once, the index keeps one link, and the second person gets a `422` with **The selected record is invalid.**, as for a product that is attached already.

| Picker option | Effect |
|---|---|
| `preload()` | Fetch the choices on open |
| `search_columns` | Match typed columns |
| `query_with` | Narrow the related query further |
| `allow_duplicates()` | Allow a pair to be linked more than once |
| `pick_from_table()` | Add the related resource's table to the picker |
| `slide_over()`, `modal_width` | Set the presentation |

To compare, filter and sort products while picking, give the picker the product resource's table. Its button opens a dialog over the modal, whose rows are the products that the picker offers, and the chosen rows fill the picker.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/6]{meta='title="src/admin/relation_managers/products.rs"'}

The boot check refuses picker settings on Create and duplicate links outside Attach.

## Show the join row's columns

`IconColumn::join_row` draws the preferred flag, and `TextColumn::join_row` adds a days suffix to the lead time. These columns keep the usual formatters, and the manager loads each page's join rows with one more query.

The manager's `join_row_form` over `Form<Supply>` lays out the link's values. The attach modal shows its fields below the picker. The Edit and View modals show them in a group below the product's own fields, which the form holds under `join_row`, so one save writes the product and its join row in one transaction. Each field's rules and visibility decide what reaches the join row, as they do for the product's fields, and the product's version covers it, so two saves of one link ask which to keep. The attribute reads the join row and makes it the `JoinRow` of the manager's hooks. Without the form, the link takes the columns' defaults, and the boot refuses a field of the manager's own form named `join_row`.

Join columns don't sort or search. The boot check refuses a join type that doesn't match, a name that the product has too and a join column in a resource's table.

## Associate through a foreign key

For a foreign key such as `Order::customer_id`, declare `foreign_key` and use `AssociateAction`. `DissociateAction` clears the link and needs an optional key. Both check update access to the related record.

## Run application actions

Import `MarkAsShipped` from `crate::admin::actions` and implement `Action<OrdersRelationManager>` for it. This manager puts it beside **Edit** and **Delete**, and its handler sets the status and the shipment time.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/7]{meta='title="src/admin/relation_managers/orders.rs"'}

The order must be the customer's, and both `OrderPolicy::ship` and update access to the order must allow the write. The table refreshes after the run.

Bulk actions take the manager's type too. A [queued action](../actions/queued-actions.md) finds the owner and the manager again in its job.

## Undo from the toast

For [undoable actions](../actions/undo.md), **Undo** restores the changed fields of the related resource's form for the user who ran them, under its edit page's version check. A soft delete offers **Restore** when the policy allows it.

Both links take the related resource's slug. A nested resource needs a parent in the URL, so neither link shows for one. Write events take the related slug and the form's changes too.

## Arrange and count managers

One manager shows as a section, and several as tabs that the `relation` query parameter selects. `RelationGroup` shares a tab, and `combine_with_form_tabs()` puts the record first. An eager manager loads with the page, and the others when they show.

The `async` hook `badge` counts a customer's orders and leaves out zero.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/8]{meta='title="src/admin/relation_managers/orders.rs"'}

Apply any further scope to the count yourself. `is_visible`, which isn't `async`, hides the tab from an owner, and a hidden manager answers `404`.

## Choose declarations and placement

`title` on `#[halogen::relation_manager]` gives the tab's text, the relationship's name in title case by default. `record_title_attribute` names the column that identifies one related record.

`Table::model_label` and `Table::plural_model_label` in the manager's `table` change the words for one record and several. Give both when the singular comes from a catalog.

The attribute also takes the relationship, the icon, the foreign key, the user, the input, the version, the projection and the transaction settings. The manager's hooks hold its own rules, mutations, write hooks, form lock, toasts and replacement writes, with the signatures of a resource's. A relationship select in its form searches its options and opens the table of `table_select`. The boot check refuses the [option forms](../forms/relationship-select.md#create_option_form) there, which the related resource's own form can have.

Keep infolists, scopes, navigation and global search on the related resource: `RelationManagerHooks` has none of them, nor redirects. Choose a [relation page](record-pages.md) for a list of its own, or a [nested resource](nested-resources.md) for full pages of the children.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Let users undo](../actions/undo.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
