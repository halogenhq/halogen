---
title: Repeater
description: Let your team edit a list of items, each with the same fields, from a JSON column or related records.
type: reference
related:
  - forms/builder
  - forms/tags-input
  - forms/relationship-select
  - resources/managing-relationships
filament: Repeater
api:
  rust: halogen::form::Repeater
  go: halogenhq.dev/halogen/form.Repeater
---

## Introduction

A repeater lets your team add several items with the same fields, such as the addresses of a customer. Pass the fields of one item to the :rust[`schema`]:go[`Schema`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/1]{meta='title="src/admin/resources/customers.rs" preview="An Addresses field holding one card with a label, a street, a city and a country, above a button to add another."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/1]{meta='title="admin/customers.go"'}

The other examples of addresses on this page reuse :rust[`address_fields`]:go[`addressFields`].

:::rust
The column holds the items as JSON, in a `Json<Vec<Address>>` that may sit in an `Option`. Derive `halogen::Input` on the item so its fields can bind to it:
:::

:::go
The field holds the items as JSON, in a `db.JSON[[]Address]` or a pointer to one. Each form field takes a pointer to a field of the item:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#forms/repeater/2]{meta='title="models/customer.go"'}

:::warning
Saving the form writes the whole list again. If a field of the item isn't in the form, it goes back to :rust[its default. Unless it's an `Option`, give it `#[serde(default)]`, or the save fails]:go[its zero value]. To keep a value without showing it, use a [hidden field](hidden.md).
:::

If each item has a different set of fields, use a [builder](builder.md). For a list of plain words, use a [tags input](tags-input.md). Like every field, a repeater has methods for its [label, help and required mark](fields.md).

## Arranging the items

### Putting fields in columns

By default, the fields of an item stack. You may put them side by side using the :rust[`columns`]:go[`Columns`] method :rust[of the item's form]:go[of the repeater]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/columns]{meta='title="src/admin/resources/customers.rs" preview="An address whose four fields sit in two columns."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/columns]{meta='title="admin/customers.go"'}

### Showing the cards in a grid

You may put the cards themselves side by side using :rust[`grid`]:go[`Grid`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/8]{meta='title="src/admin/resources/customers.rs" preview="Two address cards side by side."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/8]{meta='title="admin/customers.go"'}

On a narrow screen, the cards stack again.

### Using a table

If the items have a few short fields, you may show each one as a row using the :rust[`table`]:go[`Table`] method. In this example, a buying guide has a list of links:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/7]{meta='title="src/admin/resources/guides.rs" preview="A table of two links, each row with a label, an address and a toggle for a new tab."'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/7]{meta='title="admin/guides.go"'}

Pass one :rust[`TableColumn`]:go[`form.NewTableColumn`] for each field, in the same order. If you group fields in a [layout](layout.md), the group takes one column. The panel doesn't start if the numbers differ.

You may adjust each column. This table marks the first as required, hides the second heading and wraps the third:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/table-columns]{meta='title="src/admin/resources/guides.rs" preview="A table of links with a required Label heading, an empty heading and a centered heading over two lines."'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/table-columns]{meta='title="admin/guides.go"'}

- :rust[`mark_as_required`]:go[`MarkAsRequired`] adds an asterisk to the heading. The field itself still needs :rust[`required`]:go[`Required`].
- :rust[`hidden_header_label`]:go[`HiddenHeaderLabel`] hides the heading but keeps it for screen readers.
- :rust[`wrap_header`]:go[`WrapHeader`] lets a long heading take several lines.
- :rust[`alignment`]:go[`Alignment`] aligns the heading.
- :rust[`width`]:go[`Width`] takes a CSS length.

### Using one field per item

If an item has a single field, you may leave out the card using :rust[`simple`]:go[`Simple`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/9]{meta='title="src/admin/resources/guides.rs" preview="Two tips, each a single text input with a button to delete it."'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/9]{meta='title="admin/guides.go"'}

The column still holds a list of objects, here with a `text` in each.

### Saving space

You may tighten the space around the fields using :rust[`compact`]:go[`Compact`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/10]{meta='title="src/admin/resources/customers.rs" preview="An address card with less space around its fields."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/10]{meta='title="admin/customers.go"'}

This works with cards and with tables.

## Labeling the items

By default, a card's heading is its position, such as "Item 1". You may show the value of a field instead using :rust[`item_label`]:go[`ItemLabel`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/11]{meta='title="src/admin/resources/customers.rs" preview="An address card headed Home."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/11]{meta='title="admin/customers.go"'}

The heading changes as your team types. While the field is empty, the card shows its position.

To show both, add :rust[`item_numbers`]:go[`ItemNumbers`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/12]{meta='title="src/admin/resources/customers.rs" preview="An address card headed 1. Home."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/12]{meta='title="admin/customers.go"'}

## Adding items

### Customizing the add button

The button under the list says "Add to" and the field's label. You may change its text using :rust[`add_action_label`]:go[`AddActionLabel`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/14]{meta='title="src/admin/resources/customers.rs" preview="A button that says Add address under an address card."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/14]{meta='title="admin/customers.go"'}

### Adding an item between others

By default, a new item goes to the end. The :rust[`add_between`]:go[`AddBetween`] method adds a button between every two cards:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/16]{meta='title="src/admin/resources/customers.rs" preview="A plus button between the Home and Office cards."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/16]{meta='title="admin/customers.go"'}

It has no effect in a grid or a table.

### Copying an item

You may add a button that copies an item using :rust[`cloneable`]:go[`Cloneable`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/19]{meta='title="src/admin/resources/customers.rs" preview="An address card with a copy button beside the delete button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/19]{meta='title="admin/customers.go"'}

The copy appears right after the original.

### Starting with a few items

A new record starts with an empty list. You may start it with a few items to fill in using :rust[`default_items`]:go[`DefaultItems`]. Each one holds the default values of its fields:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/default-items]{meta='title="src/admin/resources/customers.rs" preview="Two empty address cards on a Create form."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/default-items]{meta='title="admin/customers.go"'}

If the list has a higher [minimum](#limiting-the-number-of-items), it starts with that many instead. An Edit form always shows the items that are saved.

## Limiting the number of items

Use :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`] to set the minimum and maximum number of items:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/17]{meta='title="src/admin/resources/customers.rs" preview="Two address cards without a button to add a third."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/17]{meta='title="admin/customers.go"'}

Once the list is full, the buttons that add an item disappear.

The panel doesn't start if the maximum is less than the minimum or the number of default items.

### Limiting the size of a request

By default, a list may hold 500 items when a record is opened or saved. With more, the server answers with a 413 error before it checks them. A list inside an item has its own limit. You may change the limit using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/processing]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/processing]{meta='title="admin/customers.go"'}

## Requiring different values

You may ask that no two items hold the same value using the :rust[`distinct`]:go[`Distinct`] rule on a field. On a toggle, it lets one item at most be on:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/distinct]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/distinct]{meta='title="admin/customers.go"'}

Here, each address needs its own label, and one of them may be the primary address. Empty fields don't count. In a field with several choices, each choice may appear in one item only.

## Reordering items

Your team may drag items by their handles. The handles also work from the keyboard. Press Space to pick up an item, move it with the arrow keys and press Space again.

You may add buttons that move an item up or down using :rust[`reorderable_with_buttons`]:go[`ReorderableWithButtons`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/27]{meta='title="src/admin/resources/customers.rs" preview="Two address cards with buttons to move them up or down."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/27]{meta='title="admin/customers.go"'}

If the order doesn't matter, turn reordering off using :rust[`without_reordering`]:go[`WithoutReordering`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/26]{meta='title="src/admin/resources/customers.rs" preview="An address card without a handle."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/26]{meta='title="admin/customers.go"'}

## Folding the cards

Long lists are easier to read if your team can fold the cards. Use the :rust[`collapsible`]:go[`Collapsible`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/20]{meta='title="src/admin/resources/customers.rs" preview="An open address card with a button to fold it."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/20]{meta='title="admin/customers.go"'}

To start with every card folded, use :rust[`collapsed`]:go[`Collapsed`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/21]{meta='title="src/admin/resources/customers.rs" preview="Two folded address cards, Home and Office."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/21]{meta='title="admin/customers.go"'}

You don't need to call both. A card opens by itself if one of its fields has an error, and an item that was just added starts open.

## Removing items

An item disappears from the form at once, and from the record when the form is saved. You may ask your team to confirm first using :rust[`requires_delete_confirmation`]:go[`RequiresDeleteConfirmation`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/24]{meta='title="src/admin/resources/customers.rs" preview="A dialog that asks whether to delete Home."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/24]{meta='title="admin/customers.go"'}

If your team should only edit the items that are already there, you may remove the add button using :rust[`without_adding`]:go[`WithoutAdding`] and the delete buttons using :rust[`without_deleting`]:go[`WithoutDeleting`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/22]{meta='title="src/admin/resources/customers.rs" preview="An address card without buttons to add or delete."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/22]{meta='title="admin/customers.go"'}

When the items are kept in a column, these methods only change what the form offers. The server accepts a list with other items, so limit their number with :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`] too.

## Adding buttons to each item

You may add your own buttons using :rust[`extra_item_actions`]:go[`ExtraItemActions`]. This one copies the street to the clipboard:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/25]{meta='title="src/admin/resources/customers.rs" preview="An address card with a Copy street button in its heading."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/25]{meta='title="admin/customers.go"'}

These buttons work in the browser, so they can copy a value or fill in a field. They can only use fields that are in the item's form. For the actions you may use, see [form actions](form-actions.md).

## What an item may hold

Most fields work inside an item, with a few exceptions:

- A field can't use the :rust[`unique`]:go[`Unique`] rule. To keep the items of one list different, see [requiring different values](#requiring-different-values).
- A field can't have a form action that runs on the server.
- A select can't create or edit its options, or choose them from a table.
- The items of a JSON column can't hold a repeater of related records.

A JSON column is saved as a whole. If the user may not see or change one field of the items, they can't edit the list.

### Asking for a password in an item

A [password](text-input.md#asking-for-a-password) in an item stays on the server. The page shows the item without it, and leaving the field blank keeps the saved one, even if the user moves the item or changes its other fields. A copy of an item keeps the password of the original.

In a JSON column, Halogen gives the item a `_key` to find its password again. The key changes with every change of the item, so a save from an older page may name an item that has changed since. That save fails on the list instead of losing the password.

## Editing related records

A repeater may also edit the records of a has-many relationship, such as the items of an order. Pass the relationship to :rust[`Repeater::has_many`]:go[`form.NewHasManyRepeater`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/28]{meta='title="src/admin/resources/orders.rs" preview="A table of two order items, each with a product, a quantity and a unit price."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/orders.go#forms/repeater/28]{meta='title="admin/orders.go"'}

Each item keeps the key of its record. When the form is saved, Halogen updates those records and creates one for each item that was added or copied. This happens in the same transaction as the order, so a failure undoes everything.

:::warning
A record that is missing from the list is deleted. If your team should only see part of the records, use a [relation manager](../resources/managing-relationships.md) instead.
:::

If you call :rust[`without_deleting`]:go[`WithoutDeleting`], missing records stay in the database.

The related model needs a [resource](../resources/index.md) in the same panel. If it has none, the panel doesn't start. The [policy](../users/policies.md) of that resource decides who may create, update and delete each record. If it refuses one, nothing is saved.

A relation manager also suits longer lists, since your team can search and sort them.

### Keeping the order

By default, related records are listed by their keys and can't be moved. If the related table has an integer column for the position, pass it to :rust[`order_column`]:go[`OrderColumn`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/order-column]{meta='title="src/admin/resources/guides.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/order-column]{meta='title="admin/guides.go"'}

Your team may then reorder the items. Each save writes their positions, starting from 1.

### Repeating records inside records

The items of a has-many repeater may hold another one. Here, a customer has orders, and each order has items:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/29]{meta='title="src/admin/resources/customers.rs" preview="An order card with its number, total, country and date, holding a nested card for one item."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/customer_orders.go#forms/repeater/29]{meta='title="admin/customers.go"'}

When an order is removed, its items are deleted first. If the inner repeater has :rust[`without_deleting`]:go[`WithoutDeleting`], an order that still has items can't be removed, and the save is refused.

### Uploading files

An item may hold a [file upload](file-upload.md) too. This form edits the manuals of the products in a category:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/30]{meta='title="src/admin/resources/categories.rs" preview="A Manuals field holding the name of a product and its PDF."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/categories.go#forms/repeater/30]{meta='title="admin/categories.go"'}

### Running code when an item is saved

You may run your own code as each related record is written. The :rust[`after_create`]:go[`AfterCreate`] and :rust[`after_delete`]:go[`AfterDelete`] methods run after a record is created or deleted. This example subtracts stock when your team adds an item and puts it back when they delete one:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/31]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/order_stock.go#forms/repeater/31]{meta='title="admin/orders.go"'}

The :rust[`after_save`]:go[`AfterSave`] method runs after an existing record is updated, but not for an item without changes. The :rust[`before_delete`]:go[`BeforeDelete`] method runs before a record is deleted, once the policy allows it. Here, a changed item sends the order back to pending, and the items of a shipped order can't be deleted:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/item-hooks]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/order_hooks.go#forms/repeater/item-hooks]{meta='title="admin/orders.go"'}

All four run in the same transaction as the save, so an error undoes everything.

## Editing a join table

In a many-to-many relationship, the join table may have columns of its own. For example, a supplier has many products, with a delivery time for each. Pass the relationship and the column to show as the label to :rust[`Repeater::belongs_to_many`]:go[`form.NewBelongsToManyRepeater`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/join-rows]{meta='title="src/admin/resources/suppliers.rs" preview="A Products field with a card for Aria Wireless Headphones, marked as preferred, with a lead time of 5 days."'}

::include[../../go/examples/shop/docs/forms/repeater/suppliers/suppliers.go#forms/repeater/join-rows]{meta='title="admin/suppliers.go"'}

Each item starts with a select for the related record, and the same record can't appear twice. The fields in :rust[`schema`]:go[`Schema`] belong to the join row. :rust[If the join row has nothing to fill in, you may leave `schema` out.]:go[The panel doesn't start without `Schema`.]

The :rust[`related_label`]:go[`RelatedLabel`] method names the select. :rust[Call it before `schema`.] The select offers the records that the related model's [resource](../resources/index.md) lets the user list.

When the form is saved, Halogen updates the join rows to match the list, in the same transaction as the supplier. The items can't be reordered. If you only need to choose the records, use a [relationship select](relationship-select.md#many-to-many-relationships).

## Available methods

A repeater also has the [methods fields share](fields.md).

| Option | Rust | Go | Does |
|---|---|---|---|
| Repeater | `Repeater::new` | `NewRepeater` | Edit a list in a JSON column. |
| Fields | `schema` | `Schema` | Set the fields of an item. |
| Columns | `columns` on the item's form | `Columns` | Put the fields side by side. |
| Grid | `grid` | `Grid` | Put the cards side by side. |
| Table | `table`, `TableColumn::new` | `Table`, `NewTableColumn` | Show each item as a row. |
| Table headings | `mark_as_required`, `hidden_header_label`, `wrap_header`, `alignment`, `width` | `MarkAsRequired`, `HiddenHeaderLabel`, `WrapHeader`, `Alignment`, `Width` | Adjust a column of the table. |
| One field | `simple` | `Simple` | Show one field without a card. |
| Space | `compact` | `Compact` | Tighten the space around the fields. |
| Item label | `item_label`, `item_numbers` | `ItemLabel`, `ItemNumbers` | Name each card. |
| Add button | `add_action_label` | `AddActionLabel` | Change the button's text. |
| Insert | `add_between` | `AddBetween` | Add an item between two others. |
| Copy | `cloneable` | `Cloneable` | Copy an item. |
| Default | `default_items` | `DefaultItems` | Start a new record with a few items. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | Limit the number of items. |
| Processing | `max_items_for_processing` | `MaxItemsForProcessing` | Limit the items that the server reads. |
| Different values | `distinct` on a field | `Distinct` on a field | Refuse a value that another item has. |
| Order | `reorderable_with_buttons`, `without_reordering` | `ReorderableWithButtons`, `WithoutReordering` | Add buttons to move items, or keep them in place. |
| Folding | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | Fold the cards. |
| Confirmation | `requires_delete_confirmation` | `RequiresDeleteConfirmation` | Ask before an item is deleted. |
| Fixed list | `without_adding`, `without_deleting` | `WithoutAdding`, `WithoutDeleting` | Remove the add or delete buttons. |
| Item buttons | `extra_item_actions` | `ExtraItemActions` | Add buttons to each item. |
| Related records | `Repeater::has_many`, `order_column` | `NewHasManyRepeater`, `OrderColumn` | Edit related records and keep their order. |
| Hooks | `after_create`, `after_save`, `before_delete`, `after_delete` | `AfterCreate`, `AfterSave`, `BeforeDelete`, `AfterDelete` | Run code as a related record is written. |
| Join table | `Repeater::belongs_to_many`, `related_label` | `NewBelongsToManyRepeater`, `RelatedLabel` | Edit linked records and their join rows. |
