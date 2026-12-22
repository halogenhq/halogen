---
title: Managing Relationships
description: Manage related records from an owner's pages, edit join rows or give children full pages under the parent's URL.
type: how-to
related:
  - resources/pages
  - resources/record-pages
  - resources/labels-and-urls
  - resources/lifecycle-hooks
filament: RelationManager
---

A relation manager puts a table of related records on the owner's Edit and View pages.

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/3]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/customers.go#resources/relation-managers/3]{meta='title="admin/customers.go"'}

## Options

| Option | Rust | Go | Does |
|---|---|---|---|
| Relationship | `relationship` | `NewRelationManager`, `NewHasOneRelationManager` | Select the owner's collection or single related record. |
| Registration | `relation_managers`, `add`, `add_with` | `RelationManagers` | Register managers in tab order. |
| Tab | `title`, `icon` | `Title`, `Icon` | Label the tab and give it an icon. |
| Visibility | `is_visible`, `hidden_on` | `VisibleFunc`, `HiddenOn` | Check the owner or omit the tab on Edit or View. |
| Count | `badge` | `BadgeFunc` | Build a badge from the owner. |
| Loading | `eager` | `Eager` | Send the table with the page instead of waiting for visibility. |
| Grouping | `group`, `RelationGroup` | `NewRelationGroup` | Share a tab across managers. |
| Form tab | `combine_with_form_tabs` | `CombineRelationManagersWithFormTabs` | Put the form first among the tabs. |
| Actions | `header_actions`, `record_actions`, `toolbar_actions` | `HeaderActions`, `RecordActions`, `ToolbarActions` | Choose operations above the table, on a row or on a selection. |
| Transfers | `export`, `import` | `Export`, `Import`, `ImportWithExtra` | Configure [exports and imports](exports.md) for the relation. |

## Generate a related table

:::rust
```sh
laravel make:halogen-relation-manager Customer orders --generate
```

Use `#[halogen::relation_manager]` on the manager's hooks. The table's `model_label` and `plural_model_label` name the related records. The attribute accepts `user`, `input`, `database_transactions`, `version` or `without_version_check` and `without_projection` as on a [resource](definition.md).
:::

:::go
```sh
laravel make:halogen-relation-manager Customer Orders --generate
```

Pass a function pointing to the owner's slice or pointer field. The registered related resource supplies the model labels. Use `FormWithExtra` when the form needs additional input.
:::

Register the related resource so its scope and policy apply. The manager defines its own :rust[`form`]:go[`Form`], :rust[`table`]:go[`Table`] and :rust[`rules`]:go[`RulesFunc`]. Edit requires permission to update the owner. View shows read-only records. To give a manager its own destination, add a [relation page](record-pages.md#show-a-manager-on-its-own-page).

## Attach existing records

Supplier deliveries have their own lead time and preferred flag. Store both on the link between supplier and product.

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/4]{meta='title="src/models/supplier.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/models/supplier.go#resources/relation-managers/4]{meta='title="models/supplier.go"'}

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/5]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/5]{meta='title="admin/suppliers.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Link | `AttachAction`, `DetachAction`, `DetachBulkAction` | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | Insert or remove join rows. |
| Picker title | `record_title_attribute` | `RecordTitleAttribute` | Identify one related record. |
| Choices | `preload`, `search_columns`, `query_with` | `Preload`, `SearchColumns`, `QueryFunc` | Load on open, change the search columns or narrow the query. |
| Repeat links | `allow_duplicates` | `AllowDuplicates` | Offer already attached records when the index permits duplicates. |
| Table picker | `pick_from_table` | `PickFromTable` | Show the related resource's table. |
| Presentation | `slide_over`, `modal_width` | `SlideOver`, `ModalWidth` | Set the panel style and width. |
| Link fields | `join_row_form` | `JoinRowForm` | Collect values on Attach and edit them with the record. |
| Link columns | `IconColumn::join_row`, `TextColumn::join_row` | `NewJoinRowIconColumn`, `NewJoinRowTextColumn` | Display link values without sorting or searching them. |

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/6]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/6]{meta='title="admin/suppliers.go"'}

### Show and edit the join row [#show-the-join-rows-columns]

Include **Attach** when declaring a join row form. Keep `join_row` free in the main form. Enforce uniqueness with a database index. A save writes both parts together and includes the link in the version check.

The same attach and detach actions work on polymorphic join tables. Each link includes the owner's type as well as its key.

## Associate through a foreign key

Use :rust[`AssociateAction`]:go[`NewAssociateAction`] to assign an existing record to the owner. :rust[`DissociateAction`]:go[`NewDissociateAction`] and :rust[`DissociateBulkAction`]:go[`NewDissociateBulkAction`] clear the link, so its columns must accept null.

:::rust
Name the related record's `foreign_key` for a direct relationship. For a polymorphic relationship, name `morph_to` instead.
:::

## Associate through a morph

A supplier note stores the owner's type and key together. Dissociating clears both.

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes-models]{meta='title="src/models/note.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/notes/models/note.go#resources/relation-managers/supplier-notes-models]{meta='title="models/note.go"'}

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes]{meta='title="src/admin/relation_managers/notes.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/notes/admin/suppliers.go#resources/relation-managers/supplier-notes]{meta='title="admin/supplier_notes.go"'}

## List records through another relation

Customers reach items through orders. To create an item here, supply :rust[`create_record`]:go[`CreateRecordFunc`] or :rust[`CreateAction::create_with`]:go[`CreateFunc`] so the write chooses an order.

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/customer-items]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/purchases/items.go#resources/relation-managers/customer-items]{meta='title="admin/customer_items.go"'}

## Run application actions

Register the action on the manager itself. Use :rust[`CreateAction`]:go[`NewCreateAction`] in the header or :rust[`EditAction`]:go[`NewEditAction`], :rust[`ViewAction`]:go[`NewViewAction`] and :rust[`DeleteAction`]:go[`NewDeleteAction`] on a row. Its authorization applies to each related record.

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/7]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/shipping/orders.go#resources/relation-managers/7]{meta='title="admin/customer_orders.go"'}

Use the manager's [write hooks](lifecycle-hooks.md) for its form. :rust[`form_locked`]:go[`FormLockedFunc`] guards edits and :rust[`saved_notification`]:go[`SavedNotificationFunc`] sets the toast. A relationship select can open a table with :rust[`table_select`]:go[`TableSelect`]. Option forms belong on the related resource.

## Arrange and count managers

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/8]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/relation-managers/8]{meta='title="admin/customer_orders.go"'}

## Nested resources

For a longer task, put full pages under the parent, such as `/admin/orders/10263/order-items`.

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/nested-resources-1]{meta='title="src/admin/resources/order_items.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/admin/order_items.go#resources/relation-managers/nested-resources-1]{meta='title="admin/order_items.go"'}

| Option | Rust | Go | Does |
|---|---|---|---|
| Parent | `parent`, `parent_relationship` | `ParentResource` | Bind the child to its parent through the child's relationship. |
| Links | `url` | `Under` | Supply the parent when building a child URL. |
| Count | `navigation_badge` | `ParentNavigationBadgeFunc` | Count items for this parent. |
| Manager | `resource`, `resource_with` | `NewResourceRelationManager` | Reuse the nested table, actions and policy on the parent. |

Halogen checks View access to the scoped parent before the child operation. A child under another parent returns `404`. Creation fills the parent key on the server.

For example, `/admin/orders/10263/order-items` only lists items for order 10263. [Global search](global-search.md#include-nested-records) can find an item across accessible orders.

Keep nesting one level deep. The child has no sidebar item. Leave out simple mode, clusters, soft deletes and lenses.

### List the records in a relation manager

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/nested-resources-relation-manager]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/nested-resources/manager/orders.go#resources/relation-managers/nested-resources-relation-manager]{meta='title="admin/orders.go"'}
