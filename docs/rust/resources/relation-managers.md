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
roadmap: [P9]
---

To manage orders on a customer’s Edit page, register [resources](index.md) for customers and orders. The order resource supplies the policy and scope. The manager defines what the team can do from the customer’s page.

## Generate a related table

Generate the manager from `Customer::orders`.

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The command creates the manager file and adds it to the owner. It supports has-many, has-one and belongs-to-many relations.

## Declare and register the manager

The two declarations below show both sides of registration. `OrdersRelationManager` builds an order form and a table with status badges. `CustomerResource::relation_managers` adds that manager to the customer.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/3]{meta='title="src/admin/relation_managers/orders.rs"'}

If you keep the generated files separate, import the manager in the resource module. Registration checks the owner type. Boot requires a resource for the related model.

On Edit, users can create, edit and delete orders. The server fills the customer key on creation. Writes require customer update access. View keeps **View** on each row and omits write controls. Both layouts respect the form width.

## Choose actions

| Method | Builder | Default |
|---|---|---|
| `header_actions` | `HeaderActions<Self>` | Create |
| `record_actions` | `Actions<Self>` | Edit and Delete |
| `toolbar_actions` | `BulkActions<Self>` | Empty |

Use the header to create, attach or associate records. Row actions operate on one related record. Toolbar actions use the selection. **Delete** follows the related resource's [trash settings](soft-deletes.md).

## Attach existing records

For a supplier that delivers many products, store delivery details on the link. `Supplier::products` names `Supply` as the second type of `BelongsToMany`. Its `#[join_row]` names the table and declares the preference and lead time.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/4]{meta='title="src/models/supplier.rs"'}

Bring `Supplier`, `Supply` and `SupplierPolicy` into the manager module. The manager preloads **Attach** choices and searches by SKU or name. The supplier resource registers it.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/5]{meta='title="src/admin/relation_managers/products.rs"'}

Attach and detach require a belongs-to-many relation and update access to the related record. Detach removes the link and leaves the product intact. Bulk detach checks each product.

| Picker option | Effect |
|---|---|
| `preload()` | Fetch choices on open |
| `search_columns` | Match typed columns |
| `query_with` | Restrict the related query further |
| `allow_duplicates()` | Allow repeated links for the pair |
| `pick_from_table()` | Use the related table's controls |
| `slide_over()`, `modal_width` | Set presentation |

For filtering and sorting, replace the manager's `header_actions` method with a table picker.

::include[../../../rust/examples/shop/samples/roadmap/resources/relation-managers.rs#resources/relation-managers/6]{meta='title="src/admin/relation_managers/products.rs"'}

Boot rejects picker settings on Create and duplicate-link settings outside Attach.

## Show the join row's columns

`IconColumn::join_row` draws the preferred flag. `TextColumn::join_row` adds a days suffix to the lead time. These columns keep the usual formatters. The manager loads each page's join rows with one extra query.

Use `join_row_form` over `Form<Supply>` to collect link values on attachment. Without it, the link uses column defaults.

Join columns can't sort or search. Boot rejects a mismatched join type, a name shared with the product or a join column on a resource table.

## Associate through a foreign key

For a foreign key such as `Order::customer_id`, declare `foreign_key` and use `AssociateAction`. Clearing the link with `DissociateAction` requires an optional key. Both check related update access.

## Run application actions

Import `MarkAsShipped` from `crate::admin::actions` and implement `Action<OrdersRelationManager>` for it. This manager puts it beside **Edit** and **Delete**. The handler sets the status and shipment time.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/7]{meta='title="src/admin/relation_managers/orders.rs"'}

The order must belong to the customer. Both `OrderPolicy::ship` and related update access must allow the write. The table refreshes after the run.

Bulk actions also use the manager type. A [queued action](../actions/queued-actions.md) resolves the owner and manager again in the job.

## Undo from the toast

For [undoable actions](../actions/undo.md), **Undo** restores changed fields in the related resource's form for the original user. Its edit version check applies. Soft deletion offers **Restore** when the policy allows recovery.

Both links use the related resource's slug. Nested resources need a parent in the URL, so neither link appears for them. Write events use the related slug and form changes too.

## Arrange and count managers

One manager appears as a section. Several become tabs selected by the `relation` query parameter. Use `RelationGroup` for a shared tab or `combine_with_form_tabs()` to put the record first. Eager managers load with the page. Others load when shown.

The async `badge` method counts a customer's orders and omits zero.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/8]{meta='title="src/admin/relation_managers/orders.rs"'}

Apply any additional scope to the count yourself. Use the separate synchronous `is_visible` hook to hide a tab. Hidden managers return `404`.

## Choose declarations and placement

Use `title` in `#[halogen::relation_manager]` for the tab text. The title defaults to the relationship name in title case. Use `record_title_attribute` for the column that identifies an individual related record.

Set `Table::model_label` and `Table::plural_model_label` in the manager’s `table` method to change the words used for one record and several records. Supply both when the singular comes from the catalog.

The attribute also takes the relationship, icon, foreign key, user, input, version, projection and transaction settings. The manager can define its own rules, mutations, hooks, locks, notifications and replacement writes.

Keep infolists, scopes, navigation and global search on the related resource. A manager has no redirect hooks. Choose a [relation page](record-pages.md) for a dedicated list or a [nested resource](nested-resources.md) for full child pages.

## See also

- Reference: [Built-in actions](../actions/built-in-actions.md)
- How-to: [Let users undo](../actions/undo.md)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
