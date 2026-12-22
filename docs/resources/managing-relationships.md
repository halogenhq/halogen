---
title: Managing Relationships
description: List, create, attach and associate related records on the pages of the record that owns them.
type: how-to
related:
  - resources/nested-resources
  - resources/record-pages
  - resources/lifecycle-hooks
  - forms/relationship-select
  - forms/repeater
filament: RelationManager
---

## Introduction

A relation manager is a table of related records on the Edit and View pages of their owner. Your team opens a customer and finds that customer's orders below the form. They can add, edit and delete orders there without leaving the page.

Other tools handle smaller jobs. To choose one related record in a form, use a [relationship select](../forms/relationship-select.md). To edit a few short rows with their owner, use a [repeater](../forms/repeater.md). If each related record needs full pages, use a [nested resource](nested-resources.md).

## Creating a relation manager

The `make:halogen-relation-manager` command writes a manager for a relationship. Give it the owner's model and the relationship's name:

:::rust
```sh
laravel make:halogen-relation-manager Customer orders --generate
```
:::

:::go
```sh
laravel make:halogen-relation-manager Customer Orders --generate
```
:::

The `--generate` option reads the related table and fills in the form and the columns. Without it, you start with :rust[an empty manager]:go[an ID column].

A manager has its own :rust[`form`]:go[`Form`] and :rust[`table`]:go[`Table`]. They work like those of a resource. Add the manager to its owner :rust[by calling `add` in `relation_managers`]:go[using `RelationManagers`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/3]{meta='title="src/admin/relation_managers/orders.rs" preview="The orders of a customer with their number, status, total and date, under a New order button."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/customers.go#resources/relation-managers/3]{meta='title="admin/customers.go"'}

:::rust
The `relationship` argument names the relationship on the owner's model. It may be `has_many`, `has_one`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` or `morphed_by_many`.
:::

:::go
The function you pass to `NewRelationManager` returns the owner's slice of related records. If the owner has one related record, such as a customer's address, use `NewHasOneRelationManager` and return the pointer field. The command doesn't write this kind.
:::

By default, the header has a create button, and each row has **Edit** and **Delete**. The forms open over the page. An order created here belongs to the customer, so the form needs no customer field.

You must also register a resource for the related model in the panel. The manager uses that resource's scope and policy, so your team sees and changes the same orders here as on the Orders list. Its lifecycle hooks don't run for a manager. The manager has [its own](#running-code-around-a-write).

### Changing the names and inputs

:::rust
The attribute also accepts `user`, `input`, `version`, `database_transactions`, `without_version_check` and `without_projection`. They do the same as [on a resource](index.md). To rename the related records in buttons and messages, call `model_label` and `plural_model_label` on the manager's table.
:::

:::go
The names in buttons and messages come from the related resource. If the form has fields that the model doesn't, use `FormWithExtra` in place of `Form`. You may read those values in the manager's hooks.
:::

A relationship select in the form may [choose from a table](../forms/relationship-select.md#choosing-a-record-from-a-table). It can't create or edit an option there. Only a resource's own form can.

## Deciding who can use a manager

Your team needs permission to list the related records before the manager appears. The page then decides what they can do:

- On Edit, the policy of the related model allows or refuses each create, edit and delete.
- On View, the manager is read-only.

The user also needs access to the owner itself. Edit asks for :rust[`update`]:go[`Update`] on the customer, and View asks for :rust[`view`]:go[`View`].

## Changing the title and icon

By default, the title comes from the relationship's name. You may set another using :rust[`title`]:go[`Title`]. You may also change the icon using :rust[`icon`]:go[`Icon`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/title]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/title]{meta='title="admin/customer_orders.go"'}

## Showing several managers

If a record has one manager, it appears as a section below the form. Several managers appear as tabs, in the order you add them:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/several]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/several]{meta='title="admin/customers.go"'}

You may link to a tab by adding its relationship to the URL, such as `?relation=orders`.

### Loading a table with the page

A manager loads its table when your team first scrolls to it or opens its tab. To send the orders with the page, use :rust[`eager`]:go[`Eager`]. The page then waits for that query.

You may also leave a manager out of one page using :rust[`hidden_on`]:go[`HiddenOn`]. :rust[Pass both to `add_with`, which configures a manager as you add it.] Here, the items only appear on View:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/eager]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/eager]{meta='title="admin/customers.go"'}

Managers never appear on Create, because the owner doesn't exist yet.

### Grouping managers in one tab

You may place several managers under one tab using :rust[`RelationGroup::new` and `group`]:go[`NewRelationGroup`]. Its :rust[`icon`]:go[`Icon`] appears beside the label:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/group]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/group]{meta='title="admin/customers.go"'}

### Placing the form in a tab

If the form is long, your team has to scroll past it to reach the orders. You may make the form the first tab using :rust[`combine_with_form_tabs`]:go[`CombineRelationManagersWithFormTabs`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/combine]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/combine]{meta='title="admin/customers.go"'}

### Counting records on the tab

You may show a count beside the title using :rust[`badge`]:go[`BadgeFunc`]. This example leaves the badge out for a customer without orders:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/8]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/relation-managers/8]{meta='title="admin/customer_orders.go"'}

Halogen doesn't apply the related resource's scope to this query. If the scope hides some orders from the user, apply the same condition to the count.

### Hiding a manager for some owners

To show a manager for only some owners, return a boolean from :rust[`is_visible`]:go[`VisibleFunc`]. The function receives the owner:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/visible]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/visible]{meta='title="admin/customer_orders.go"'}

A hidden manager also refuses requests sent to it directly.

## Attaching existing records

In a many-to-many relationship, both records already exist and a join table links them. For example, a supplier sells many products, and a product may come from several suppliers:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/4]{meta='title="src/models/supplier.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/models/supplier.go#resources/relation-managers/4]{meta='title="models/supplier.go"'}

Add :rust[`AttachAction`]:go[`NewAttachAction`] to the header so your team can choose a product to link. :rust[`DetachAction`]:go[`NewDetachAction`] removes one link, and :rust[`DetachBulkAction`]:go[`NewDetachBulkAction`] removes the selected ones:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/5]{meta='title="src/admin/relation_managers/products.rs" preview="The Attach dialog over the products of a supplier, with a select to choose a product."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/5]{meta='title="admin/suppliers.go"'}

The select shows each product by its :rust[`record_title_attribute`]:go[`RecordTitleAttribute`], which attaching needs. Detaching asks for confirmation. It removes the link and keeps the product.

To attach or detach a product, the user needs permission to update it. The same actions work with a polymorphic join table, where each link also holds the owner's type.

### Searching other columns

By default, the select searches the record's title and loads its options as your team types. You may choose the columns using :rust[`search_columns`]:go[`SearchColumns`]. Use :rust[`preload`]:go[`Preload`] to load the first options when the dialog opens:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/search-columns]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/managing-relationships/search-columns]{meta='title="admin/suppliers.go"'}

### Limiting the choices

You may narrow the options using :rust[`query_with`]:go[`QueryFunc`]. Your team can only attach a record that this query finds:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/query]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/managing-relationships/query]{meta='title="admin/suppliers.go"'}

### Choosing from a table

A name alone may not be enough to choose the right product. You may show the related resource's table in the dialog using :rust[`pick_from_table`]:go[`PickFromTable`]. Your team can then search, sort and filter it. A table needs more room, so make the dialog wider using :rust[`modal_width`]:go[`ModalWidth`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/6]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/relation-managers/6]{meta='title="admin/suppliers.go"'}

### Attaching a record twice

By default, the select leaves out records that are already attached. If two links to one record mean something in your application, offer them all using :rust[`allow_duplicates`]:go[`AllowDuplicates`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/duplicates]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/managing-relationships/duplicates]{meta='title="admin/suppliers.go"'}

The join table must allow this too. If it has a unique index on the two keys, the database refuses the second link.

### Storing details about the link [#show-the-join-rows-columns]

A join table may hold more than two keys. In this store, each link also records the supplier's lead time and whether the store orders from it first.

Use :rust[`join_row_form`]:go[`JoinRowForm`] to ask for those values when your team attaches a product. Show them in the table using :rust[`TextColumn::join_row`]:go[`NewJoinRowTextColumn`] and :rust[`IconColumn::join_row`]:go[`NewJoinRowIconColumn`]. The edit action lets your team change them later:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/join-row]{meta='title="src/admin/relation_managers/products.rs" preview="The Attach dialog with a product select, a Preferred toggle and a lead time in days."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/managing-relationships/join-row]{meta='title="admin/suppliers.go"'}

The same fields appear in the edit form, below those of the product. Both parts are saved together, and the [check for stale saves](editing-records.md#stale-saves) covers both.

There are a few limits:

- The header needs the attach action, since that's where the values are first asked for.
- The product's own form can't have a field named `join_row`.
- Your team can't sort or search the table by a column of the link.
- The link's form can't have file uploads, relationship selects, unique rules or fields that call the server while your team types.

If each pair may exist only once, add a unique index to the join table.

## Associating existing records

In a one-to-many relationship, the related record holds the owner's key. :rust[`AssociateAction`]:go[`NewAssociateAction`] lets your team give an existing record to this owner. In this example, an order moves to the teammate who took it by phone:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/associate]{meta='title="src/admin/relation_managers/phone_orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/phone-orders/teammates.go#resources/managing-relationships/associate]{meta='title="admin/phone_orders.go"'}

:rust[`DissociateAction`]:go[`NewDissociateAction`] and :rust[`DissociateBulkAction`]:go[`NewDissociateBulkAction`] clear the key and keep the order. The column must accept null for that. To keep some records with their owner, [show the action on the others only](../actions/built-in-actions.md#showing-it-on-some-records).

:::rust
Set `foreign_key` to `Order::user_id`, the column that stores the teammate's key. The record's title is required here too.
:::

The dialog has the same options as the attach dialog, except :rust[`allow_duplicates`]:go[`AllowDuplicates`]. Your team needs permission to update each record they associate or dissociate. If the form of the related resource has a field for the owner's key, they must be allowed to change that field too.

### Associating through a polymorphic relationship [#associate-through-a-morph]

A polymorphic relationship stores the owner's type beside its key. For example, a note may belong to a supplier today and to another kind of record later:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes-models]{meta='title="src/models/note.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/notes/models/note.go#resources/relation-managers/supplier-notes-models]{meta='title="models/note.go"'}

The same actions write both columns, and dissociating clears both. :rust[Name the relationship in `morph_to` in place of `foreign_key`:]:go[Halogen reads the two columns from the model:]

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes]{meta='title="src/admin/relation_managers/notes.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/notes/admin/suppliers.go#resources/relation-managers/supplier-notes]{meta='title="admin/supplier_notes.go"'}

## Listing records through another relationship [#list-records-through-another-relation]

A customer has no direct link to the items they bought, because the items belong to orders. A `has_many_through` relationship reaches them, and a manager can list them:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/customer-items]{meta='title="src/admin/relation_managers/items.rs" preview="Everything a customer bought, with the product, the order, the quantity and the price."'}

::include[../../go/examples/shop/docs/resources/relation-managers/purchases/items.go#resources/relation-managers/customer-items]{meta='title="admin/customer_items.go"'}

This manager has no create button by default. Halogen can't tell which order should receive the item.

To offer one, ask for the order in the form. Then add :rust[`CreateAction`]:go[`NewCreateAction`] and write the item yourself in :rust[`create_record`]:go[`CreateRecordFunc`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/create-through]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/purchases/items.go#resources/managing-relationships/create-through]{meta='title="admin/customer_items.go"'}

You may also replace the write of one button using :rust[`create_with`]:go[`CreateFunc`] on the create action.

## Choosing the buttons

You decide which buttons a manager has in three places:

- :rust[`header_actions`]:go[`HeaderActions`] sets the buttons above the table.
- :rust[`record_actions`]:go[`RecordActions`] sets the buttons on each row.
- :rust[`toolbar_actions`]:go[`ToolbarActions`] sets the buttons for selected rows. There are none by default.

A list replaces the default buttons, so name each one you want to keep. This manager adds **Mark as shipped** before **Edit** and **Delete**:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/7]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/shipping/orders.go#resources/relation-managers/7]{meta='title="admin/customer_orders.go"'}

:rust[Implement the action for the manager's type, because an action belongs to one table.]:go[An action's own permission applies to each related record.] An action on a row can't download a file here.

### Opening the form in a slide-over

The create, edit, attach and associate dialogs open in the middle of the page. You may open one from the side using :rust[`slide_over`]:go[`SlideOver`], and set its width using :rust[`modal_width`]:go[`ModalWidth`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/slide-over]{meta='title="src/admin/relation_managers/orders.rs" preview="The form to create an order, in a panel at the side of the page."'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/slide-over]{meta='title="admin/customer_orders.go"'}

### Exporting and importing

A manager has its own :rust[`export`]:go[`Export`] and :rust[`import`]:go[`Import`]. A file then holds only this owner's records. See [exporting](exporting.md) and [importing](importing.md) for their options.

The default header includes the two buttons. If you set :rust[`header_actions`]:go[`HeaderActions`], add :rust[`add_export` and `add_import`]:go[`NewExportAction` and `NewImportAction`] to it.

:::go
Use `ImportWithExtra` if the import [fills fields](importing.md#asking-for-the-value) that the model doesn't have.
:::

## Running code around a write

A manager has the same [lifecycle hooks](lifecycle-hooks.md) as a resource, and they apply only to writes made here. For example, you may record who added an order and change the message they see:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/hooks]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/hooks]{meta='title="admin/customer_orders.go"'}

You may replace a write too. :rust[`save_record`]:go[`SaveRecordFunc`] runs in place of the update, and :rust[`delete_record`]:go[`DeleteRecordFunc`] in place of the delete. :rust[`saved_notification`]:go[`SavedNotificationFunc`] sets the message after an edit.

### Adding validation rules

Rules on a field work as usual. If a rule depends on the user or the record, return it from :rust[`rules`]:go[`RulesFunc`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/rules]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/rules]{meta='title="admin/customer_orders.go"'}

### Locking a record's form

You may stop your team from editing some records using :rust[`form_locked`]:go[`FormLockedFunc`]. Return the reason, which appears above the form. A locked record can't be associated or dissociated either:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/locked]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/locked]{meta='title="admin/customer_orders.go"'}

## Available methods

These methods build a relation manager and place it on its owner's pages.

| Option | Rust | Go | Does |
|---|---|---|---|
| Relationship | `relationship` | `NewRelationManager`, `NewHasOneRelationManager` | Choose the related records. |
| Registration | `relation_managers`, `add`, `add_with` | `RelationManagers` | Add managers in the order of their tabs. |
| Fields and columns | `form`, `table` | `Form`, `FormWithExtra`, `Table` | Build the manager's form and table. |
| Tab | `title`, `icon` | `Title`, `Icon` | Change the title and icon. |
| Count | `badge` | `BadgeFunc` | Show a badge beside the title. |
| Visibility | `is_visible`, `hidden_on` | `VisibleFunc`, `HiddenOn` | Hide the manager for some owners or on one page. |
| Loading | `eager` | `Eager` | Send the table with the page. |
| Group | `group`, `RelationGroup` | `NewRelationGroup` | Place several managers in one tab. |
| Form tab | `combine_with_form_tabs` | `CombineRelationManagersWithFormTabs` | Make the form the first tab. |
| Record title | `record_title_attribute` | `RecordTitleAttribute` | Name a related record in selects and messages. |
| Buttons | `header_actions`, `record_actions`, `toolbar_actions` | `HeaderActions`, `RecordActions`, `ToolbarActions` | Choose the buttons in each place. |
| Attach | `AttachAction`, `DetachAction`, `DetachBulkAction` | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | Add and remove many-to-many links. |
| Associate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | `NewAssociateAction`, `NewDissociateAction`, `NewDissociateBulkAction` | Set and clear the owner's key. |
| Owner's key | `foreign_key`, `morph_to` | Read from the model | Name the columns that associating writes. |
| Choices | `preload`, `search_columns`, `query_with`, `pick_from_table` | `Preload`, `SearchColumns`, `QueryFunc`, `PickFromTable` | Change how your team finds a record. |
| Repeated links | `allow_duplicates` | `AllowDuplicates` | Offer records that are already attached. |
| Dialog | `slide_over`, `modal_width` | `SlideOver`, `ModalWidth` | Change the dialog's position and width. |
| Link form | `join_row_form` | `JoinRowForm` | Edit the columns of the join table. |
| Link columns | `TextColumn::join_row`, `IconColumn::join_row` | `NewJoinRowTextColumn`, `NewJoinRowIconColumn` | Show the columns of the join table. |
| Create | `create_with`, `create_record` | `CreateFunc`, `CreateRecordFunc` | Replace the write that creates a record. |
| Save and delete | `save_record`, `delete_record` | `SaveRecordFunc`, `DeleteRecordFunc` | Replace the write that updates or deletes a record. |
| Messages | `created_notification`, `saved_notification` | `CreatedNotificationFunc`, `SavedNotificationFunc` | Change the message after a write. |
| Files | `export`, `import` | `Export`, `Import`, `ImportWithExtra` | Export and import this owner's records. |
| Rules | `rules` | `RulesFunc` | Add validation that depends on the user or the record. |
| Lock | `form_locked` | `FormLockedFunc` | Make a record read-only with a reason. |
