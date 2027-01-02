---
title: Managing Relationships
description: List, create, attach and associate related records on the pages of the record that owns them.
---

## Introduction

A relation manager is a table of related records on the Edit and View pages of their owner. Your team opens a customer and finds that customer's orders below the form. They can add, edit and delete orders there without leaving the page.

If you need something smaller or larger, use another tool:

- To choose one related record in a form, use a [relationship select](../forms/relationship-select.md).
- To edit a few short rows with their owner, use a [repeater](../forms/repeater.md).
- To give each related record its own pages, use a [nested resource](nested-resources.md).

## Creating a relation manager

The `make:halogen-relation-manager` command writes a manager for a relationship. Give it the owner's model and the relationship's name:

:::rust
```sh
laravel make:halogen-relation-manager Customer orders
```
:::

:::go
```sh
laravel make:halogen-relation-manager Customer Orders
```
:::

:::php
```sh
php artisan make:halogen-relation-manager Customer orders
```
:::

The command reads the related :rust[model and its table]:go[model and its table]:php[table], and fills in the form and the columns. Run your migrations first.

A manager has its own :rust[`form`]:go[`Form`]:php[`form`] and :rust[`table`]:go[`Table`]:php[`table`], which work like those of a resource. The owner's resource lists it :rust[by calling `add` in `relation_managers`]:go[using `RelationManagers`]:php[by returning it from `relationManagers`], which the command does for you:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/3]{meta='title="src/admin/relation_managers/orders.rs" preview="The orders of a customer with their number, status, total and date, under a New order button."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/customers.go#resources/relation-managers/3]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/admin/RelationManagers/CustomerOrders.php#resources/relation-managers/3]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

::include[../../php/examples/shop/docs/app/Relations/CustomerResource.php#resources/relation-managers/3]{meta='title="app/Admin/CustomerResource.php"'}

:::rust
The `relationship` argument names the relationship on the owner's model. It may be `has_many`, `has_one`, `has_many_through`, `morph_many`, `belongs_to_many`, `morph_to_many` or `morphed_by_many`.
:::

:::go
The function you pass to `NewRelationManager` returns the owner's slice of related records. If the owner has one related record, such as a customer's address, use `NewHasOneRelationManager` and return the pointer field. The command doesn't write this kind.
:::

:::php
The `relationship` method receives the columns of the owner and returns one of its relationships. It may be a `HasMany`, `MorphMany`, `BelongsToMany`, `MorphToMany` or `HasManyThrough`. The `@extends` line names the two models for PHPStan and your editor.
:::

By default, the header has a create button, and each row has **Edit** and **Delete**. The forms open over the page. Clicking a row opens the same form as its **Edit** button, or as its **View** button if there's no **Edit**. Without either, it does nothing. An order created here belongs to the customer, so the form needs no customer field.

**View** shows the related record as its own View page does, so an order opens with the [infolist](../infolists/index.md) of the orders' resource. If that resource has no infolist, **View** shows the manager's form with every field read-only. A form that also writes [a join row](#show-the-join-rows-columns) always shows, since the infolist can't hold those fields.

You must also register a resource for the related model in the panel. The manager uses that resource's scope and policy, so your team sees the same orders here as on the Orders list. It doesn't run that resource's lifecycle hooks. It has [its own](#running-code-around-a-write).

### Changing the names and inputs

:::rust
The attribute also accepts `user`, `input`, `version`, `database_transactions`, `without_version_check` and `without_projection`. They do the same as [on a resource](index.md). To rename the related records in buttons and messages, call `model_label` and `plural_model_label` on the manager's table.
:::

:::go
The names in buttons and messages come from the related resource. If the form has fields that the model doesn't, use `FormWithExtra` instead of `Form`. You may read those values in the manager's hooks.
:::

:::php
The names in buttons and messages come from the related resource. So does the check for [stale saves](editing-records.md#stale-saves).
:::

A relationship select in the form may [create and edit its options](../forms/relationship-select.md#creating-a-record-from-the-select), and [choose from a table](../forms/relationship-select.md#choosing-a-record-from-a-table).

### Taking files

The form may take [files](../forms/file-upload.md). The manager keeps and deletes them the way the resource's own form does:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/files]{meta='title="src/admin/relation_managers/products.rs" preview="The form of a product under its supplier, with the name Aria Wireless Headphones and a manual, aria-manual.pdf."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/managing-relationships/files]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Files/SupplierProducts.php#resources/managing-relationships/files]{meta='title="app/Admin/RelationManagers/SupplierProducts.php"'}

Put the file field in the related resource's form too, so its files are deleted when someone deletes the record on that resource's own page.

The modals of the manager's own actions take no file. If you need one there, use a nested resource and [show its list on the parent's page](nested-resources.md#list-the-records-in-a-relation-manager).

## Deciding who can use a manager

The manager only appears if the user may list the related records. The page then decides what they can do:

- On Edit, they may use every button that the policy of the related model allows.
- On View, they may look at a record, export, and run your own actions. The built-in buttons that write, such as create, edit, delete and attach, are left out.

The user also needs access to the owner: :rust[`update`]:go[`Update`]:php[`update`] on the customer for Edit, and :rust[`view`]:go[`View`]:php[`view`] for View.

Your own actions show on View because each one checks its own permission. For example, a support agent who may not edit a customer can still open them and mark one of their orders as shipped, if the policy of the order allows it. To keep an action off View, refuse it in its policy.

### Writing from the View page

If your team should also create, edit and delete from View, :rust[use `without_read_only`]:go[use `WithoutReadOnly`]:php[return `false` from `isReadOnly`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/without-read-only]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/without-read-only]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/managing-relationships/without-read-only]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

:php[If the manager lists a [nested resource](nested-resources.md), call `withoutReadOnly` on it instead. ]The policy of the related model still decides each write. A user who may only view the customer can then change the orders that the policy allows.

## Changing the title and icon

By default, the title comes from the relationship's name. You may change it using :rust[`title`]:go[`Title`]:php[`title`], and add an icon using :rust[`icon`]:go[`Icon`]:php[`icon`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/title]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/title]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/managing-relationships/title]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

## Showing several managers

A single manager appears as a section below the form. Several managers appear as tabs, in the order you add them:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/several]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/several]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerResource.php#resources/managing-relationships/several]{meta='title="app/Admin/CustomerResource.php"'}

To link to a tab, add its relationship to the address, such as `?relation=orders`.

### Loading a table with the page

A manager loads its table when the user first scrolls to it or opens its tab. To send the orders with the page, :rust[use `eager`]:go[use `Eager`]:php[return `true` from `isEager`]. The page then waits for that query.

You may also leave a manager out of one page using :rust[`hidden_on`]:go[`HiddenOn`]:php[`hiddenOn`]. :rust[Pass both to `add_with`, which configures a manager as you add it. ]Here, the items only appear on View:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/eager]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/eager]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/managing-relationships/eager]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerItems.php#resources/managing-relationships/eager]{meta='title="app/Admin/RelationManagers/CustomerItems.php"'}

Managers never appear on Create, because the owner doesn't exist yet.

### Grouping managers in one tab

You may put several managers under one tab using :rust[`RelationGroup::new` and `group`]:go[`NewRelationGroup`]:php[`RelationGroup::make`]. It may have an :rust[`icon`]:go[`Icon`]:php[`icon`] too:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/group]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/group]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Sales/CustomerResource.php#resources/managing-relationships/group]{meta='title="app/Admin/CustomerResource.php"'}

### Placing the form in a tab

If the form is long, your team has to scroll past it to reach the orders. You may make the form the first tab instead :rust[using `combine_with_form_tabs`]:go[using `CombineRelationManagersWithFormTabs`]:php[by returning `true` from `hasCombinedRelationManagers`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/combine]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/combine]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerResource.php#resources/managing-relationships/combine]{meta='title="app/Admin/CustomerResource.php"'}

### Counting records on the tab

You may show a count beside the title using :rust[`badge`]:go[`BadgeFunc`]:php[`badge`]. This example shows no badge for a customer without orders:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/8]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/relation-managers/8]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/relation-managers/8]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

Halogen doesn't apply the related resource's scope to this query. If the scope hides some orders from the user, add the same condition to the count. If the query fails, the tab shows no badge and Laravel reports the error.

### Hiding a manager

To show a manager only for some owners or to some users, return a boolean from :rust[`is_visible`]:go[`VisibleFunc`]:php[`isVisible`]. :rust[It receives the owner and the user]:go[It receives the owner and the user]:php[It receives the owner, and `Auth::user()` is the user]. Here, only an admin still sees the orders of a deleted customer:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/visible]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/visible]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/managing-relationships/visible]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

A hidden manager also refuses requests sent to it directly. The resource of its records stays open to the same user, so keep the records themselves with the [policy and the query](../users/authorization.md).

## Attaching existing records

In a many-to-many relationship, both records already exist and a join table links them. For example, a supplier sells many products, and a product may come from several suppliers:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/4]{meta='title="src/models/supplier.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/models/supplier.go#resources/relation-managers/4]{meta='title="models/supplier.go"'}

::include[../../php/examples/shop/docs/models/Supplier.php#resources/relation-managers/4]{meta='title="app/Models/Supplier.php"'}

::include[../../php/examples/shop/docs/models/Supply.php#resources/relation-managers/4]{meta='title="app/Models/Supply.php"'}

:rust[`AttachAction`]:go[`NewAttachAction`]:php[`AttachAction`] adds a button above the table, so your team can choose a product to link. :rust[`DetachAction`]:go[`NewDetachAction`]:php[`DetachAction`] removes one link, and :rust[`DetachBulkAction`]:go[`NewDetachBulkAction`]:php[`DetachBulkAction`] removes the selected ones:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/5]{meta='title="src/admin/relation_managers/products.rs" preview="The Attach dialog over the products of a supplier, with a select to choose a product."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/relation-managers/5]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Relations/SupplierProducts.php#resources/relation-managers/5]{meta='title="app/Admin/RelationManagers/SupplierProducts.php"'}

The select shows each product by its :rust[`record_title_attribute`]:go[`RecordTitleAttribute`]:php[`recordTitle`], so you need one to attach records.:php[ A manager without one uses the title of the related resource.]

Detaching asks for confirmation. It removes the link and keeps the product. To attach or detach a product, the user needs permission to update it.

The same actions work with a polymorphic join table, where each link also holds the owner's type.

### Searching other columns

By default, the select searches the record's title and loads its options as the user types. You may choose other columns using :rust[`search_columns`]:go[`SearchColumns`]:php[`searchColumns`], and load the first options when the dialog opens using :rust[`preload`]:go[`Preload`]:php[`preload`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/search-columns]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/managing-relationships/search-columns]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Searched/SupplierProducts.php#resources/managing-relationships/search-columns]{meta='title="app/Admin/RelationManagers/SupplierProducts.php"'}

### Limiting the choices

You may narrow the options using :rust[`scope`]:go[`Scope`]:php[`queryUsing`]. The server checks this too, so nobody can attach a record that the query doesn't find:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/query]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/managing-relationships/query]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Sold/SupplierProducts.php#resources/managing-relationships/query]{meta='title="app/Admin/RelationManagers/SupplierProducts.php"'}

### Choosing from a table

If a name isn't enough to choose the right product, you may show the related resource's table in the dialog using :rust[`pick_from_table`]:go[`PickFromTable`]:php[`pickFromTable`]. Your team can then search, sort and filter it. A table needs more room, so make the dialog wider using :rust[`modal_width`]:go[`ModalWidth`]:php[`modalWidth`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/6]{meta='title="src/admin/relation_managers/products.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/picker.go#resources/relation-managers/6]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Relations/FromTable/SupplierProducts.php#resources/relation-managers/6]{meta='title="app/Admin/RelationManagers/SupplierProducts.php"'}

### Attaching a record twice

The select leaves out records that are already attached, so your team links a record once.

Sometimes two links to one record mean something of their own, such as two deliveries of one product. Give the join table an `id`, a model and a resource, and [create a relation manager](#creating-a-relation-manager) over the owner's one-to-many relationship to that model. Each link is then a record that your team creates, edits and deletes by itself.

### Storing details about the link [#show-the-join-rows-columns]

A join table may hold more than two keys. In this store, each link also has the supplier's lead time and whether the store orders from it first.

You may ask for those values when your team attaches a product, using :rust[`join_row_form`]:go[`JoinRowForm`]:php[`joinRowForm`]. :rust[Show them in the table using `TextColumn::join_row` and `IconColumn::join_row`.]:go[Show them in the table using `NewJoinRowTextColumn` and `NewJoinRowIconColumn`.]:php[The relationship must name its pivot model with `using`. Take that model's columns from `new Columns`, in the form and in the table.] The edit action lets your team change them later:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/join-row]{meta='title="src/admin/relation_managers/products.rs" preview="The Attach dialog with a product select, a Preferred toggle and a lead time in days."'}

::include[../../go/examples/shop/docs/resources/relation-managers/admin/suppliers.go#resources/managing-relationships/join-row]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/app/Relations/Terms/SupplierProducts.php#resources/managing-relationships/join-row]{meta='title="app/Admin/RelationManagers/SupplierProducts.php"'}

The same fields appear in the edit form, below those of the product. Both parts are saved together, and the [check for stale saves](editing-records.md#stale-saves) covers both.

There are a few limits:

- The header needs the attach action, since that's where the values are first asked for.
- The product's own form can't have a field named `join_row`.
- Your team can't sort or search the table by a column of the link.
- The link's form can't have :rust[file uploads, relationship selects, unique rules or fields that call the server while your team types]:go[file uploads, relationship selects, unique rules or fields that call the server while your team types]:php[file uploads, rich text, repeaters or builders].

If each pair may exist only once, add a unique index to the join table.

## Associating existing records

In a one-to-many relationship, the related record holds the owner's key. :rust[`AssociateAction`]:go[`NewAssociateAction`]:php[`AssociateAction`] lets your team give an existing record to this owner. In this example, an order moves to the teammate who took it by phone:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/associate]{meta='title="src/admin/relation_managers/phone_orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/phone-orders/teammates.go#resources/managing-relationships/associate]{meta='title="admin/phone_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/TeammatePhoneOrders.php#resources/managing-relationships/associate]{meta='title="app/Admin/RelationManagers/TeammatePhoneOrders.php"'}

::include[../../php/examples/shop/docs/models/Teammate.php#resources/managing-relationships/associate]{meta='title="app/Models/Teammate.php"'}

:rust[`DissociateAction`]:go[`NewDissociateAction`]:php[`DissociateAction`] and :rust[`DissociateBulkAction`]:go[`NewDissociateBulkAction`]:php[`DissociateBulkAction`] clear the key and keep the order, so the column must accept null. To keep some records with their owner, [show the action on the others only](../actions/built-in-actions.md#showing-it-on-some-records).

:::rust
Set `foreign_key` to `Order::user_id`, the column that stores the teammate's key. The record's title is required here too.
:::

The dialog has the same options as the attach dialog.

Your team needs permission to update each record they associate or dissociate. If the form of the related resource has a field for the owner's key, they must be allowed to change that field too.

### Associating through a polymorphic relationship [#associate-through-a-morph]

A polymorphic relationship stores the owner's type beside its key. For example, a note may belong to a supplier or to another kind of record:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes-models]{meta='title="src/models/note.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/notes/models/note.go#resources/relation-managers/supplier-notes-models]{meta='title="models/note.go"'}

::include[../../php/examples/shop/docs/models/Note.php#resources/relation-managers/supplier-notes-models]{meta='title="app/Models/Note.php"'}

::include[../../php/examples/shop/docs/models/Supplier.php#resources/relation-managers/supplier-notes-models]{meta='title="app/Models/Supplier.php"'}

The same actions write both columns, and dissociating clears both. :rust[Name the relationship in `morph_to` in place of `foreign_key`:]:go[Halogen reads the two columns from the model:]:php[Halogen reads the two columns from the relationship:]

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/supplier-notes]{meta='title="src/admin/relation_managers/notes.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/notes/admin/suppliers.go#resources/relation-managers/supplier-notes]{meta='title="admin/supplier_notes.go"'}

::include[../../php/examples/shop/docs/app/Relations/SupplierNotes.php#resources/relation-managers/supplier-notes]{meta='title="app/Admin/RelationManagers/SupplierNotes.php"'}

## Listing records through another relationship [#list-records-through-another-relation]

A customer has no direct link to the items they bought, because the items belong to orders. A :rust[`has_many_through`]:go[`has_many_through`]:php[`HasManyThrough`] relationship reaches them, and a manager can list them:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/customer-items]{meta='title="src/admin/relation_managers/items.rs" preview="Everything a customer bought, with the product, the order, the quantity and the price."'}

::include[../../go/examples/shop/docs/resources/relation-managers/purchases/items.go#resources/relation-managers/customer-items]{meta='title="admin/customer_items.go"'}

::include[../../php/examples/shop/docs/app/Relations/CustomerItems.php#resources/relation-managers/customer-items]{meta='title="app/Admin/RelationManagers/CustomerItems.php"'}

This manager has no create button by default, because Halogen can't tell which order should receive the item.

:::rust
To offer one, ask for the order in the form. Then add `CreateAction` and write the item yourself in `create_record`:
:::

:::go
To offer one, ask for the order in the form. Then add `NewCreateAction` and write the item yourself in `CreateRecordFunc`:
:::

:::php
To offer one, ask for the order in the form. Then add `CreateAction` and write the item yourself in `createRecord`:
:::

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/create-through]{meta='title="src/admin/relation_managers/items.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/purchases/items.go#resources/managing-relationships/create-through]{meta='title="admin/customer_items.go"'}

::include[../../php/examples/shop/docs/app/Relations/Added/CustomerItems.php#resources/managing-relationships/create-through]{meta='title="app/Admin/RelationManagers/CustomerItems.php"'}

:::rust
You may also replace the write of one button using `create_with` on the create action.
:::

:::go
You may also replace the write of one button using `CreateFunc` on the create action.
:::

:::php
You may also replace the write of one button using `createUsing` on the create action.
:::

## Choosing the buttons

You may choose a manager's buttons in three places:

- :rust[`header_actions`]:go[`HeaderActions`]:php[`headerActions`] sets the buttons above the table.
- :rust[`record_actions`]:go[`RecordActions`]:php[`recordActions`]:php[, on the table,] sets the buttons on each row.
- :rust[`toolbar_actions`]:go[`ToolbarActions`]:php[`toolbarActions`]:php[, on the table,] sets the buttons for selected rows. :rust[There are none by default.]:go[There are none by default.]:php[By default, your team can delete them. Pass an empty list to remove the button.]

Your list replaces the default buttons, so name each one you want to keep. This manager adds **Mark as shipped** before **Edit** and **Delete**:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/relation-managers/7]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/shipping/orders.go#resources/relation-managers/7]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Shipping/CustomerOrders.php#resources/relation-managers/7]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

:rust[The action is the one from the order's own list, because it names the model and not a table.]:go[An action's own permission applies to each related record.]:php[The action asks the policy of the related model, as it does on the order's own list.] An action that [makes a file](../actions/results-and-undo.md#kept-files) works here too.

### Acting on the owner

A button above the table may act on the owner instead, such as one that cancels all the open orders of a customer. :rust[Add an action of the owner's model with `add_owner_action`, and a link with `add_owner_url`:]:go[Pass an action or a link of the owner's model to `HeaderActions`:]:php[List an action or a link that takes the owner in `headerActions`:]

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/owner-actions]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/owner-actions/orders.go#resources/managing-relationships/owner-actions]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Header/CancelOpenOrders.php#resources/managing-relationships/owner-actions]{meta='title="app/Admin/Actions/CancelOpenOrders.php"'}

::include[../../php/examples/shop/docs/app/Relations/Header/CustomerOrders.php#resources/managing-relationships/owner-actions]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

The action receives the customer and asks the customer's policy, not the orders'. It shows on the View page too, where the manager itself is read-only. When it has run, the whole page reloads.

:::go
A manager over a [nested resource](nested-resources.md) has no buttons of the owner.
:::

### Linking a row to its page

If the related records have pages of their own, you may send a click on a row there. Use :rust[`record_url_with`]:go[`RecordURLFunc`]:php[`recordUrlUsing`] on the manager's table, as [on a list](../tables/layout.md#choosing-what-a-click-does).

### Opening the form in a slide-over

The create, edit, attach and associate dialogs open in the middle of the page. You may open one from the side using :rust[`slide_over`]:go[`SlideOver`]:php[`slideOver`], and set its width using :rust[`modal_width`]:go[`ModalWidth`]:php[`modalWidth`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/slide-over]{meta='title="src/admin/relation_managers/orders.rs" preview="The form to create an order, in a panel at the side of the page."'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/slide-over]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/managing-relationships/slide-over]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

### Exporting and importing

A manager has its own :rust[`export`]:go[`Export`]:php[`export`] and :rust[`import`]:go[`Import`]:php[`import`]. A file then only has this owner's records. See [exporting](exporting.md) and [importing](importing.md) for their options.

The default header includes the two buttons. :rust[If you set `header_actions`, add `add_export` and `add_import` to it.]:go[If you set `HeaderActions`, add `NewExportAction` and `NewImportAction` to it.]:php[If you set `headerActions`, they come after your own actions. List `ExportAction::make()` and `ImportAction::make()` to give them another place.]

:::go
Use `ImportWithExtra` if the import [fills fields](importing.md#asking-for-the-value) that the model doesn't have.
:::

## Running code around a write

A manager has the same [lifecycle hooks](lifecycle-hooks.md) as a resource. They only run for writes made here. For example, you may record who added an order:rust[ and change the message they see]:go[ and change the message they see]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/hooks]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/hooks]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Tabs/CustomerOrders.php#resources/managing-relationships/hooks]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

You may also replace a write. The update goes through :rust[`save_record`]:go[`SaveRecordFunc`]:php[`saveRecord`], and the delete through :rust[`delete_record`]:go[`DeleteRecordFunc`]:php[`deleteRecord`]. To change the message after a write, use :rust[`created_notification`]:go[`CreatedNotificationFunc`]:php[`createdNotification`] and :rust[`saved_notification`]:go[`SavedNotificationFunc`]:php[`savedNotification`].

:::php
The hooks around a write run in its transaction. If one throws an exception, Halogen saves nothing.
:::

### Adding validation rules

Rules on a field work as usual. If a rule depends on the user or the record, :rust[return it from `rules`]:go[return it from `RulesFunc`]:php[pass a function to `rules`]:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/rules]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/rules]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Rules/CustomerOrders.php#resources/managing-relationships/rules]{meta='title="app/Admin/RelationManagers/CustomerOrders.php"'}

### Locking a record's form

You may stop your team from editing some records using :rust[`form_locked`]:go[`FormLockedFunc`]:php[`formLocked` on the related resource]. Return the reason, which appears above the form. A locked record can't be associated or dissociated either:

::include[../../rust/examples/shop/docs/resources-structure/src/relation_managers.rs#resources/managing-relationships/locked]{meta='title="src/admin/relation_managers/orders.rs"'}

::include[../../go/examples/shop/docs/resources/relation-managers/badge/orders.go#resources/managing-relationships/locked]{meta='title="admin/customer_orders.go"'}

::include[../../php/examples/shop/docs/app/Relations/Locked/OrderResource.php#resources/managing-relationships/locked]{meta='title="app/Admin/OrderResource.php"'}

## Available methods

These methods build a relation manager and place it on its owner's pages.

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Relationship | `relationship` | `NewRelationManager`, `NewHasOneRelationManager` | `relationship` | Choose the related records. |
| Registration | `relation_managers`, `add`, `add_with` | `RelationManagers` | `relationManagers` | Add managers in the order of their tabs. |
| Fields and columns | `form`, `table` | `Form`, `FormWithExtra`, `Table` | `form`, `table` | Build the manager's form and table. |
| Tab | `title`, `icon` | `Title`, `Icon` | `title`, `icon` | Change the title and icon. |
| Count | `badge` | `BadgeFunc` | `badge` | Show a badge beside the title. |
| Visibility | `is_visible`, `hidden_on` | `VisibleFunc`, `HiddenOn` | `isVisible`, `hiddenOn` | Hide the manager for some owners, from some users or on one page. |
| View page | `without_read_only` | `WithoutReadOnly` | `isReadOnly`, `withoutReadOnly` | Let your team create, edit and delete from the owner's View page. |
| Loading | `eager` | `Eager` | `isEager` | Send the table with the page. |
| Group | `group`, `RelationGroup` | `NewRelationGroup` | `RelationGroup` | Place several managers in one tab. |
| Form tab | `combine_with_form_tabs` | `CombineRelationManagersWithFormTabs` | `hasCombinedRelationManagers` | Make the form the first tab. |
| Record title | `record_title_attribute` | `RecordTitleAttribute` | `recordTitle` | Name a related record in selects and messages. |
| Buttons | `header_actions`, `record_actions`, `toolbar_actions` | `HeaderActions`, `RecordActions`, `ToolbarActions` | `headerActions`, `recordActions`, `toolbarActions` | Choose the buttons in each place. |
| Owner's buttons | `add_owner_action`, `add_owner_url` | `HeaderActions` | `headerActions` | Act on the owner from above the table. |
| Attach | `AttachAction`, `DetachAction`, `DetachBulkAction` | `NewAttachAction`, `NewDetachAction`, `NewDetachBulkAction` | `AttachAction`, `DetachAction`, `DetachBulkAction` | Add and remove many-to-many links. |
| Associate | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | `NewAssociateAction`, `NewDissociateAction`, `NewDissociateBulkAction` | `AssociateAction`, `DissociateAction`, `DissociateBulkAction` | Set and clear the owner's key. |
| Owner's key | `foreign_key`, `morph_to` | Read from the model | Read from the relationship | Name the columns that associating writes. |
| Choices | `preload`, `search_columns`, `scope`, `query_with`, `pick_from_table` | `Preload`, `SearchColumns`, `Scope`, `QueryFunc`, `PickFromTable` | `preload`, `searchColumns`, `queryUsing`, `pickFromTable` | Change how your team finds a record. |
| Dialog | `slide_over`, `modal_width` | `SlideOver`, `ModalWidth` | `slideOver`, `modalWidth` | Change the dialog's position and width. |
| Link form | `join_row_form` | `JoinRowForm` | `joinRowForm` | Edit the columns of the join table. |
| Link columns | `TextColumn::join_row`, `IconColumn::join_row` | `NewJoinRowTextColumn`, `NewJoinRowIconColumn` | `new Columns` | Show the columns of the join table. |
| Create | `create_with`, `create_record` | `CreateFunc`, `CreateRecordFunc` | `createUsing`, `createRecord` | Replace the write that creates a record. |
| Save and delete | `save_record`, `delete_record` | `SaveRecordFunc`, `DeleteRecordFunc` | `saveRecord`, `deleteRecord` | Replace the write that updates or deletes a record. |
| Messages | `created_notification`, `saved_notification` | `CreatedNotificationFunc`, `SavedNotificationFunc` | `createdNotification`, `savedNotification` | Change the message after a write. |
| Files | `export`, `import` | `Export`, `Import`, `ImportWithExtra` | `export`, `import` | Export and import this owner's records. |
| Rules | `rules` | `RulesFunc` | `rules` | Add validation that depends on the user or the record. |
| Lock | `form_locked` | `FormLockedFunc` | `formLocked` | Make a record read-only with a reason. |
