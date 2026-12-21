---
title: Manage related records
description: Manage a record's related records in a table on its Edit and View pages, with modals, attach and associate, join rows, actions and badges.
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

Generate the manager from `Customer::orders`.

```shell
laravel make:halogen-relation-manager Customer orders --generate
```

```text
Created src/admin/relation_managers/orders.rs.
Added OrdersRelationManager to CustomerResource in src/admin/resources/customers.rs.
```

The command writes the manager's file and adds the manager to its owner's `relation_managers`. It takes a `#[has_many]`, `#[has_one]`, `#[has_many_through]`, `#[morph_many]`, `#[belongs_to_many]`, `#[morph_to_many]` or `#[morphed_by_many]` relation. `--generate` fills the form and the table in from the related model's fields, and leaves out what the relation fills: the foreign key, or the type and the key of a morph. A relation with a join table gets **Attach** and **Detach** when the related model has a column to show its records by, and a `#[has_many_through]` relation gets no **Create**.

## Declare and register the manager

`#[halogen::relation_manager]` goes on the manager's `impl halogen::RelationManagerHooks`, whose methods the compiler checks against the trait. `OrdersRelationManager` builds an order form and a table with status badges, and `CustomerResource::relation_managers` adds the manager to the customer.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/3]{meta='title="src/admin/relation_managers/orders.rs"'}

`RelationManagers::add` takes the managers of the resource's own model alone, so a manager of another model's relation doesn't compile. When the generated files stay apart, import the manager in the resource's module. The panel needs a resource of the related model, whose policy and scope bound the manager's records, or the boot check fails:

```text
the `customers` resource's relation manager of `orders` manages records of a model that the panel has no resource for: add that model's resource, whose query scope and policy the manager's records keep to
```

On Edit, users create, edit and delete orders in modals. The server fills the customer's key on a create, and each write needs the customer's `update`. View keeps **View** on each row and leaves out the controls that write.

## Choose actions

| Method | Builder | Default |
|---|---|---|
| `header_actions` | `HeaderActions<Self>`, with `CreateAction`, `AttachAction` and `AssociateAction` | Create, or none over a `#[has_many_through]` relation |
| `record_actions` | `Actions<Self>` | Edit and Delete |
| `toolbar_actions` | `BulkActions<Self>` | None |

The header creates, attaches or associates records. It also shows **Export** and **Import** when the manager's `export` and `import` declare them. A row's actions work on one related record, and the toolbar's on the selection. **Delete** follows the related resource's [trash settings](soft-deletes.md).

The relation decides what **Create** writes and how existing records link to the owner:

| Relation | Create | Links |
|---|---|---|
| `#[has_many]`, `#[has_one]` | Fills the foreign key | `AssociateAction` and `DissociateAction`, with `foreign_key` |
| `#[morph_many]` | Fills the morph's type and key | `AssociateAction` and `DissociateAction`, with `morph_to` |
| `#[belongs_to_many]`, `#[morph_to_many]`, `#[morphed_by_many]` | Attaches the record | `AttachAction` and `DetachAction` |
| `#[has_many_through]` | Only with a replaced create | None |

## Attach existing records

For a supplier that delivers many products, keep the delivery's details on the link. `Supplier::products` names `Supply` as the second type of `BelongsToMany`, and its `#[join_row]` names the table and declares the preference and the lead time.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/4]{meta='title="src/models/supplier.rs"'}

Bring `Supplier`, `Supply` and `SupplierPolicy` into the manager's module. The manager preloads the choices of **Attach** and searches them by SKU or name, and the supplier resource registers it.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/5]{meta='title="src/admin/relation_managers/products.rs"'}

Attach and detach need a relation with a join table and the related resource's `update` on each product. Detach removes the link and leaves the product as it is, and a bulk detach checks each product.

A `#[morph_to_many]` relation and its inverse, `#[morphed_by_many]`, attach and detach the same way over a polymorphic join table. Their `#[join_row]` holds the morph as a `MorphKey`. Each attach writes the owner's type beside its key, and the manager reads only the join rows of the owner's type, so a link of one model's record never shows under another model's record with the same key.

Give the join table a unique index on its keys, unless the picker allows duplicates. When two people attach the same product at once, the index keeps one link, and the second person gets a `422` with **The selected record is invalid.**, as for a product that is attached already.

| Picker method | Effect |
|---|---|
| `preload()` | Fetch the choices as the modal opens |
| `search_columns([..])` | Match the typed columns, in place of `record_title_attribute` |
| `query_with(..)` | Narrow the related query further, for the user |
| `allow_duplicates()` | Offer the records that the owner has already, for a join table without a unique index |
| `pick_from_table()` | Add the related resource's table to the picker |
| `slide_over()`, `modal_width(..)` | Set the presentation |

To compare, filter and sort products while picking, give the picker the product resource's table. Its button opens a dialog over the modal, whose rows are the products that the picker offers, and the chosen rows fill the picker.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/6]{meta='title="src/admin/relation_managers/products.rs"'}

`add_with` panics at boot when the modal of `CreateAction` sets what to pick, and when a modal other than `AttachAction`'s allows duplicates. Each header action goes in once.

## Show and edit the join row [#show-the-join-rows-columns]

`IconColumn::join_row` draws the preferred flag, and `TextColumn::join_row` adds a days suffix to the lead time. These columns keep the usual formatters, and the manager reads each page's join rows with one more query. Join columns don't sort or search.

The manager's `join_row_form`, over `Form<Supply>`, lays out the link's values. **Attach** shows its fields below the picker, validates them, and writes what they hold into the join row of each product that it links. A column that no field writes keeps its default. The Edit and View modals show the fields in a group below the product's own, which the form holds under `join_row`. One save writes the product and its join row in one transaction. Each field's rules and visibility decide what reaches the join row, as they do for the product's own fields. The product's version covers the join row too, so two saves of one link ask which to keep.

The attribute takes the join row's type from `join_row_form` and makes it the hooks' `JoinRow`. A `join_row_form` without `AttachAction` in `header_actions` doesn't compile. The boot check refuses:

- A join column whose type isn't the relation's join row, or whose name the product has too.
- A join column in a resource's own table.
- A field of the manager's form named `join_row`.
- A file field and an `after_state_updated`, since the attach modal uploads no file and sends no state.
- A relationship select, and a select that loads its options from the server. Give it `options` instead.
- A `unique` rule, which a join row can't take. Give the join table a unique index instead.

## Associate through a foreign key

For a has-many relation such as `Customer::orders`, whose orders hold `customer_id`, declare `foreign_key = Order::customer_id` on the attribute and add `AssociateAction`. `DissociateAction` clears the link. Both check the related resource's `update` on the order, and neither compiles without `foreign_key`. Dissociating writes `NULL`, so the boot check refuses `DissociateAction` over a key that isn't an `Option`.

## Associate through a morph

A `#[morph_many]` relation's records point at their owner by a type and a key. The team keeps notes on its suppliers, and a note holds `notable_type` and `notable_id`, which its `#[morph_to]` relation `Note::notable` reads. Both are `Option`s, since a note waits unfiled until someone associates it.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes-models]{meta='title="src/models/note.rs"'}

Name that relation as `morph_to = Note::notable` on the attribute, and add `AssociateAction` and `DissociateAction`. **Associate** offers the notes that aren't the supplier's and writes the supplier's type and key into each note it links. **Dissociate** clears both columns.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes]{meta='title="src/admin/relation_managers/notes.rs"'}

**Create** fills both columns through the relation, with or without `morph_to`. Associate and dissociate check the related resource's `update` on each note, and neither compiles without `morph_to`, which can't stand beside `foreign_key`. Dissociating writes `NULL` to both columns, so the boot check refuses `DissociateAction` over a morph whose columns aren't `Option`s:

```text
NotesRelationManager can't dissociate a record: the columns `notable_type` and `notable_id` of its `#[morph_to]` relation hold no NULL. Make both `Option`s, or remove `DissociateAction` and `DissociateBulkAction`
```

When `create_record` or `CreateAction::create_with` replaces the create, the manager associates the returned note, unless it points at the supplier already.

## List records through another relation

`Customer::items` reaches what a customer bought through their orders: `#[has_many_through(Customer::orders, Order::items)]` on a `HasManyThrough<OrderItem>` field. Its manager lists, searches, sorts and views the items and runs their actions, under the order item resource's policy and scope.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/customer-items]{meta='title="src/admin/relation_managers/items.rs"'}

An item belongs to an order, so nothing relates it to the customer directly. The header has no **Create** by default, and `foreign_key` and `morph_to` don't compile on such a manager, nor do `AssociateAction` and `DissociateAction`. A `CreateAction` needs a replaced create that puts the record where the relation reaches it, through `create_record` or `CreateAction::create_with`, or the boot check refuses:

```text
ItemsRelationManager can't create through `items`, a `#[has_many_through]` relation, which only reads: replace the create with `CreateAction::create_with` or `create_record`, or leave `CreateAction` out of `header_actions`
```

Rows edit and delete the items themselves, as their own resource does, unless `record_actions` sets others. This manager keeps **View** alone.

## Run application actions

Import `MarkAsShipped` from `crate::admin::actions` and implement `Action<OrdersRelationManager>` for it. This manager puts it beside **Edit** and **Delete**, and its handler sets the status and the shipment time.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/7]{meta='title="src/admin/relation_managers/orders.rs"'}

The order must be the customer's, and both `OrderPolicy::ship` and the order's `update` must allow the write. The table refreshes after the run.

Bulk actions go in `toolbar_actions` and take the manager's type too. A [queued action](../../actions/queued-actions.md) finds the owner and the manager again in its job.

## Undo from the toast

For [undoable actions](../../actions/results.md#undo), **Undo** restores the changed fields of the related resource's form for the user who ran them, under its edit page's version check. A soft delete offers **Restore** when the policy allows it.

Both links take the related resource's slug. A nested resource needs a parent in the URL, so neither link shows for one. Write events take the related slug and the form's changes too.

## Arrange and count managers

One manager shows as a section, and several as tabs that the `relation` query parameter selects, as in `?relation=orders`. `RelationGroup::new` gathers managers in one tab, and `combine_with_form_tabs()` puts the record's form first, in the same row of tabs. A manager loads its table when its tab first shows. `add_with::<M>(|manager| manager.eager())` sends it with the page. `manager.hidden_on(Operation::Edit)` leaves the manager off the Edit page, for related records that the edit form writes already, and its endpoints answer that page with a `404`. `hidden_on(Operation::View)` does the same for View, and `Operation::Create` panics, since no manager shows there.

The `async` hook `badge` counts a customer's orders on the tab and leaves out zero.

::include[../../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/8]{meta='title="src/admin/relation_managers/orders.rs"'}

The badge reads the owner's records itself, outside the related resource's scope, so apply any further scope to the count yourself. `is_visible`, which isn't `async`, hides the tab from an owner, and a hidden manager's endpoints answer `404`.

## Choose declarations and placement

`title` on `#[halogen::relation_manager]` gives the tab's text, the relationship's name in title case by default, and `icon` its icon. `record_title_attribute` names the column that identifies one related record, which **Attach** and **Associate** show and search. Neither action compiles without it.

`Table::model_label` and `Table::plural_model_label` in the manager's `table` change the words for one record and several. Give both when the singular comes from a catalog.

The attribute also takes `foreign_key` or `morph_to`, `user`, `input`, `version`, `without_version_check`, `without_projection` and `database_transactions`. The manager's hooks hold its own rules, mutations, write hooks, form lock, toasts and replaced writes, with the signatures of a resource's: `rules`, `mutate_before_create`, `before_save`, `form_locked`, `saved_notification`, `create_record` and the rest. These run on the manager's writes.

A relationship select in the manager's form searches its options and opens the table of `table_select`. The boot check refuses the [option forms](../../forms/relationship-select.md#manage-records-in-a-modal) there, which the related resource's own form can have.

Keep infolists, scopes, navigation and global search on the related resource: `RelationManagerHooks` has none of them, nor redirects. Choose a [relation page](record-pages.md) for a list of its own, or a [nested resource](nested-resources.md) for full pages of the children. `RelationManagers::resource` lists a nested resource as a manager too, with the nested list's table, actions and policy: [List the records in a relation manager](nested-resources.md#list-the-records-in-a-relation-manager).

## See also

- Reference: [Built-in actions](../../actions/reference.md#built-in-actions)
- How-to: [Let users undo](../../actions/results.md#undo)
- Explanation: [The schema and its renderers](../concepts/schema-and-renderers.md)
- Testing: [Test resource pages and writes](../testing/resources.md)
