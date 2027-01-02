---
title: Repeater
description: Let your team edit a list of items, each with the same fields, from a JSON column or related records.
---

## Introduction

A repeater lets your team add several items with the same fields, such as the addresses of a customer. :rust[Pass the fields of one item to the `schema` method]:go[Pass the fields of one item to the `Schema` method]:php[Pass the column, the class of an item and the item's fields to the `make` method]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/1]{meta='title="src/admin/resources/customers.rs" preview="An Addresses field holding one card with a label, a street, a city and a country, above a button to add another."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/resource.go#forms/repeater/1]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/app/Forms/Repeater/CustomerResource.php#forms/repeater/1]{meta='title="app/Admin/CustomerResource.php"'}

The other examples of addresses on this page reuse :rust[`address_fields`]:go[`addressFields`]:php[`Address::fields`].

:::rust
The column holds the items as JSON. Its type is `Json<Vec<Address>>`, or an `Option` of it. Derive `halogen::Input` on the item, so a form field can edit each of its fields:
:::

:::go
The field holds the items as JSON. Its type is `db.JSON[[]Address]`, or a pointer to it. Each form field takes a pointer to a field of the item:
:::

:::php
The column holds the items as JSON, so cast it to `array` in your model. The class of an item implements `Input`, and its constructor has a parameter for each field of the form:
:::

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/2]{meta='title="src/models/customer.rs"'}

::include[../../go/examples/shop/models/customer.go#forms/repeater/2]{meta='title="models/customer.go"'}

::include[../../php/examples/shop/docs/admin/Items/Address.php#forms/repeater/2]{meta='title="app/Admin/Items/Address.php"'}

:::warning
Each save writes the whole list again. If a field of the item isn't in the form, it goes back to :rust[its default. Unless it's an `Option`, give it `#[serde(default)]`, or the save fails]:go[its zero value]:php[the default of its constructor parameter. The panel doesn't start if that parameter has no default and can't be `null`]. To keep a value without showing it, use a [hidden field](hidden.md).
:::

If each item has a different set of fields, use a [builder](builder.md). For a list of plain words, use a [tags input](tags-input.md). Like every field, a repeater has methods for its [label, help and required mark](fields.md).

## Arranging the items

### Putting fields in columns

By default, the fields of an item are stacked. You may put them side by side using the :rust[`columns`]:go[`Columns`]:php[`columns`] method :rust[of the item's form]:go[of the repeater]:php[of the repeater]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/columns]{meta='title="src/admin/resources/customers.rs" preview="An address whose four fields sit in two columns."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/columns]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/columns]{meta='title="app/Admin/CustomerResource.php"'}

### Showing the cards in a grid

You may put the cards themselves side by side using :rust[`grid`]:go[`Grid`]:php[`grid`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/8]{meta='title="src/admin/resources/customers.rs" preview="Two address cards side by side."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/8]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/8]{meta='title="app/Admin/CustomerResource.php"'}

On a narrow screen, the cards are stacked again.

### Using a table

If the items have a few short fields, you may show each one as a row using the :rust[`table`]:go[`Table`]:php[`table`] method. In this example, a buying guide has a list of links:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/7]{meta='title="src/admin/resources/guides.rs" preview="A table of two links, each row with a label, an address and a toggle for a new tab."'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/7]{meta='title="admin/guides.go"'}

::include[../../php/examples/shop/docs/admin/Items/Link.php#forms/repeater/7]{meta='title="app/Admin/Items/Link.php"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/7]{meta='title="app/Admin/GuideResource.php"'}

Pass one :rust[`TableColumn`]:go[`form.NewTableColumn`]:php[`TableColumn`] for each field, in the same order. If you group fields in a [layout](layout.md), the group takes one column. The panel doesn't start if the numbers differ.

If the form is narrower than 36rem, as on a phone, the fields of a row are stacked under their headings.

You may adjust each column. This table marks the first as required, hides the second heading and wraps the third:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/table-columns]{meta='title="src/admin/resources/guides.rs" preview="A table of links with a required Label heading, an empty heading and a centered heading over two lines."'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/table-columns]{meta='title="admin/guides.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/table-columns]{meta='title="app/Admin/GuideResource.php"'}

- :rust[`mark_as_required`]:go[`MarkAsRequired`]:php[`markAsRequired`] adds an asterisk to the heading. The field itself still needs :rust[`required`]:go[`Required`]:php[`required`].
- :rust[`hidden_header_label`]:go[`HiddenHeaderLabel`]:php[`hiddenHeaderLabel`] hides the heading but keeps it for screen readers.
- :rust[`wrap_header`]:go[`WrapHeader`]:php[`wrapHeader`] lets a long heading take several lines.
- :rust[`alignment`]:go[`Alignment`]:php[`alignment`] aligns the heading.
- :rust[`width`]:go[`Width`]:php[`width`] takes a CSS length.

### Using one field per item

If an item has a single field, you may leave out the card using :rust[`simple`]:go[`Simple`]:php[`simple`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/9]{meta='title="src/admin/resources/guides.rs" preview="Two tips, each a single text input with a button to delete it."'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/9]{meta='title="admin/guides.go"'}

::include[../../php/examples/shop/docs/admin/Items/Tip.php#forms/repeater/9]{meta='title="app/Admin/Items/Tip.php"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/9]{meta='title="app/Admin/GuideResource.php"'}

The column still holds a list of objects, and each one here has a `text`.

### Saving space

You may reduce the space around the fields using :rust[`compact`]:go[`Compact`]:php[`compact`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/10]{meta='title="src/admin/resources/customers.rs" preview="An address card with less space around its fields."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/10]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/10]{meta='title="app/Admin/CustomerResource.php"'}

This works for cards and for tables.

## Labeling the items

By default, a card's heading is its position, such as "Item 1". You may show the value of a field instead using :rust[`item_label`]:go[`ItemLabel`]:php[`itemLabel`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/11]{meta='title="src/admin/resources/customers.rs" preview="An address card headed Home."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/11]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/11]{meta='title="app/Admin/CustomerResource.php"'}

The heading changes as your team types. While the field is empty, the card shows its position.

To show both, add :rust[`item_numbers`]:go[`ItemNumbers`]:php[`itemNumbers`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/12]{meta='title="src/admin/resources/customers.rs" preview="An address card headed 1. Home."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/12]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/12]{meta='title="app/Admin/CustomerResource.php"'}

## Adding items

### Customizing the add button

By default, the button under the list says "Add to" and the field's label. You may change its text using :rust[`add_action_label`]:go[`AddActionLabel`]:php[`addActionLabel`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/14]{meta='title="src/admin/resources/customers.rs" preview="A button that says Add address under an address card."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/14]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/14]{meta='title="app/Admin/CustomerResource.php"'}

### Adding an item between others

By default, your team adds an item at the end. You may show a button between every two cards using the :rust[`add_between`]:go[`AddBetween`]:php[`addBetween`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/16]{meta='title="src/admin/resources/customers.rs" preview="A plus button between the Home and Office cards."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/16]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/16]{meta='title="app/Admin/CustomerResource.php"'}

This has no effect in a grid or a table.

### Copying an item

You may add a button that copies an item using :rust[`cloneable`]:go[`Cloneable`]:php[`cloneable`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/19]{meta='title="src/admin/resources/customers.rs" preview="An address card with a copy button beside the delete button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/19]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/19]{meta='title="app/Admin/CustomerResource.php"'}

The copy appears right after the original.

### Starting with a few items

By default, the list is empty on the create page. You may start with a few items to fill in using :rust[`default_items`]:go[`DefaultItems`]:php[`defaultItems`]. Each one holds the default values of its fields:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/default-items]{meta='title="src/admin/resources/customers.rs" preview="Two empty address cards on a Create form."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/default-items]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/default-items]{meta='title="app/Admin/CustomerResource.php"'}

If the list has a higher [minimum](#limiting-the-number-of-items), it starts with that many instead. The edit page always shows the items that are saved.

## Limiting the number of items

You may set the lowest and highest number of items using :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`]:php[`minItems` and `maxItems`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/17]{meta='title="src/admin/resources/customers.rs" preview="Two address cards without a button to add a third."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/17]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/17]{meta='title="app/Admin/CustomerResource.php"'}

Once the list is full, the buttons that add an item disappear.

The panel doesn't start if the highest number is less than the lowest, or less than the number of items the list starts with.

### Limiting the size of a request

By default, a list may hold 500 items when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. A list inside an item has a limit of its own. You may change this number using :rust[`max_items_for_processing`]:go[`MaxItemsForProcessing`]:php[`maxItemsForProcessing`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/processing]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/processing]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/processing]{meta='title="app/Admin/CustomerResource.php"'}

## Requiring different values

Sometimes no two items may hold the same value. You may check this by calling the :rust[`distinct`]:go[`Distinct`]:php[`distinct`] method on a field of the item. In this example, each address needs its own label, and only one may be the primary address:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/distinct]{meta='title="src/admin/resources/customers.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/distinct]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/distinct]{meta='title="app/Admin/CustomerResource.php"'}

On a toggle, at most one item may be on. Empty fields don't count. In a field with several choices, each choice may appear in one item only.

## Reordering items

Your team may drag the items by their handles, or press the buttons that move an item up or down. The handles also work from the keyboard. Press Space to pick up an item, move it with the arrow keys and press Space again. If the items are [rows of a table](#using-a-table), the moves are in each row's menu until the form is wide enough for the buttons.

You may leave out the buttons using the :rust[`without_reordering_buttons`]:go[`WithoutReorderingButtons`]:php[`withoutReorderingButtons`] method. Only do this for a list whose order hardly matters, since some people can't drag:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/27]{meta='title="src/admin/resources/customers.rs" preview="Two address cards, each with a handle and a delete button."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/27]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/27]{meta='title="app/Admin/CustomerResource.php"'}

If the order doesn't matter, you may remove the handles and the buttons using :rust[`without_reordering`]:go[`WithoutReordering`]:php[`withoutReordering`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/26]{meta='title="src/admin/resources/customers.rs" preview="An address card without a handle or buttons to move it."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/26]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/26]{meta='title="app/Admin/CustomerResource.php"'}

## Folding the cards

If a list gets long, you may let your team fold the cards using the :rust[`collapsible`]:go[`Collapsible`]:php[`collapsible`] method:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/20]{meta='title="src/admin/resources/customers.rs" preview="An open address card with a button to fold it."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/20]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/20]{meta='title="app/Admin/CustomerResource.php"'}

To start with every card folded, use :rust[`collapsed`]:go[`Collapsed`]:php[`collapsed`]. You don't need to call both methods:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/21]{meta='title="src/admin/resources/customers.rs" preview="Two folded address cards, Home and Office."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/21]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/21]{meta='title="app/Admin/CustomerResource.php"'}

If the list has two cards or more, buttons above it fold and open all of them at once. A card opens by itself if one of its fields has an error. An item that someone adds starts open.

## Removing items

A deleted item disappears from the form at once, and from the record when someone saves the form. Until then, a message offers to put it back. You may ask your team to confirm first using :rust[`requires_delete_confirmation`]:go[`RequiresDeleteConfirmation`]:php[`requiresDeleteConfirmation`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/24]{meta='title="src/admin/resources/customers.rs" preview="A dialog that asks whether to delete Home."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/24]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/24]{meta='title="app/Admin/CustomerResource.php"'}

If your team should only edit the items that are already there, you may remove the add button using :rust[`without_adding`]:go[`WithoutAdding`]:php[`withoutAdding`] and the delete buttons using :rust[`without_deleting`]:go[`WithoutDeleting`]:php[`withoutDeleting`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/22]{meta='title="src/admin/resources/customers.rs" preview="An address card without buttons to add or delete."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/22]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/22]{meta='title="app/Admin/CustomerResource.php"'}

If the items are in a column, these methods only change the form. The server still accepts a longer or shorter list, so also limit the number of items with :rust[`min_items` and `max_items`]:go[`MinItems` and `MaxItems`]:php[`minItems` and `maxItems`].

## Adding buttons to each item

You may add your own buttons to each item using :rust[`extra_item_actions`]:go[`ExtraItemActions`]:php[`extraItemActions`]. This one copies the street to the clipboard:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/25]{meta='title="src/admin/resources/customers.rs" preview="An address card with a Copy street button in its heading."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/addresses.go#forms/repeater/25]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/25]{meta='title="app/Admin/CustomerResource.php"'}

These buttons work in the browser, so they may copy a value or fill in a field. They can only use the fields of the item's form. For the actions you may use, see [form actions](form-actions.md).

## Reading the form around an item

An item may follow a field outside the list. For example, each address may ask for a postal code only when the customer lives in the United States. A [condition](conditional-fields.md#reading-the-form-around-an-item) reads such a field, and so may the [options of a select](select.md#depending-on-the-form-around-an-item).

## What an item may hold

Most fields work inside an item, with a few exceptions:

- A field :php[of a JSON column ]can't use the :rust[`unique`]:go[`Unique`]:php[`unique`] rule. To keep the items of one list different, see [requiring different values](#requiring-different-values).
- A field can't have a form action that runs on the server.
- A select can't choose from a [table](relationship-select.md#choosing-a-record-from-a-table). It may still [create and edit its options](relationship-select.md#where-a-select-may-open-a-form).:php[ In a JSON column, use `Select::records`, since the items have no relationship to read.]
- The items of a JSON column can't hold a repeater of related records.

A JSON column is saved as a whole. If the user may not see or change one field of the items, they can't edit the list.

### Asking for a password in an item

An item may ask for a [password](text-input.md#asking-for-a-password). :rust[The page shows the item without it, and leaving the field blank keeps the saved one.]:go[The page shows the item without it, and leaving the field blank keeps the saved one.]:php[This only works in a repeater of [related records](#editing-related-records). The page shows the item without it, and leaving the field blank keeps the saved one.]

:::rust
In a JSON column, Halogen gives each item a `_key`. It finds the password again after your team moves the item or changes its other fields. A copy of an item keeps the password of the original.

The key changes each time the item changes. If someone saves an older page after that, the save fails with an error on the list, and the password isn't lost.
:::

:::go
In a JSON column, Halogen gives each item a `_key`. It finds the password again after your team moves the item or changes its other fields. A copy of an item keeps the password of the original.

The key changes each time the item changes. If someone saves an older page after that, the save fails with an error on the list, and the password isn't lost.
:::

## Editing related records

A repeater may also edit the records of a has-many relationship, such as the items of an order. Pass the relationship to :rust[`Repeater::has_many`]:go[`form.NewHasManyRepeater`]:php[`Repeater::hasMany`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/28]{meta='title="src/admin/resources/orders.rs" preview="A table of two order items, each with a product, a quantity and a unit price."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/orders.go#forms/repeater/28]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/28]{meta='title="app/Admin/OrderResource.php"'}

When someone saves the form, Halogen updates these records and creates one for each item that they added or copied. This happens in the same transaction as the order, so a failure undoes everything.

:::warning
A record that is missing from the list is deleted. If its resource keeps a [trash](../resources/deleting-records.md), the record moves there, and the list leaves out the records that are already in it. If your team should only see part of the records, use a [relation manager](../resources/managing-relationships.md) instead.
:::

If you call :rust[`without_deleting`]:go[`WithoutDeleting`]:php[`withoutDeleting`], missing records stay in the database.

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start. The [policy](../users/policies.md) of that resource decides who may create, update and delete each record. If it refuses one, nothing is saved.

If your team never opens these records on their own, [keep the resource out of the sidebar](../resources/labels-and-urls.md#hiding-an-item).:rust[ It needs no form or table.] Its list still opens at its address for everyone whom the policy lets list these records.

A relation manager also suits longer lists, since your team may search and sort them.

### Keeping the order

By default, related records are listed by their keys and can't be moved. If the related table has an integer column for the position, pass it to :rust[`order_column`]:go[`OrderColumn`]:php[`orderColumn`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/order-column]{meta='title="src/admin/resources/guides.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/guides/guides.go#forms/repeater/order-column]{meta='title="admin/guides.go"'}

::include[../../php/examples/shop/docs/app/Repeaters/Guides/GuideResource.php#forms/repeater/order-column]{meta='title="app/Admin/GuideResource.php"'}

Your team may then reorder the items. Each save writes their positions, starting from 1.

### Repeating records inside records

The items of a has-many repeater may hold another one. In this example, a customer has orders, and each order has items:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/29]{meta='title="src/admin/resources/customers.rs" preview="An order card with its number, total, country and date, holding a nested card for one item."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/customer_orders.go#forms/repeater/29]{meta='title="admin/customers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/29]{meta='title="app/Admin/CustomerResource.php"'}

When an order is removed, its items are deleted first. If the inner repeater has :rust[`without_deleting`]:go[`WithoutDeleting`]:php[`withoutDeleting`], nobody can remove an order that still has items, and the save is refused.

### Copying the items with their record

When your team [copies a record](../actions/built-in-actions.md#copying-the-items-of-a-repeater), its items stay with the original unless you name the repeater's relationship in :rust[`copied_items`]:go[`CopiedItems`]:php[`copiedItems`].

### Showing a total

A function on the repeater runs each time someone changes, adds or removes an item. Use it to [add up the items](conditional-fields.md#adding-up-a-repeater) while someone fills in the form, to [change their fields](conditional-fields.md#filling-the-items-of-a-repeater) or to [add and remove items](conditional-fields.md#adding-and-removing-the-items-of-a-repeater).

### Uploading files

An item may hold a [file upload](file-upload.md) too. This form edits the manuals of the products in a category:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/30]{meta='title="src/admin/resources/categories.rs" preview="A Manuals field holding the name of a product and its PDF."'}

::include[../../go/examples/shop/docs/forms/repeater/admin/categories.go#forms/repeater/30]{meta='title="admin/categories.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/30]{meta='title="app/Admin/CategoryResource.php"'}

### Running code when an item is saved

You may run your own code when a related record is written. The :rust[`after_create`]:go[`AfterCreate`]:php[`afterCreate`] and :rust[`after_delete`]:go[`AfterDelete`]:php[`afterDelete`] methods run after a record is created or deleted. In this example, adding an item takes it out of the stock, and deleting it puts it back:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/31]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/order_stock.go#forms/repeater/31]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Repeaters/OrderResource.php#forms/repeater/31]{meta='title="app/Admin/OrderResource.php"'}

There are two more methods:

- :rust[`after_save`]:go[`AfterSave`]:php[`afterSave`] runs after an existing record is updated, but not for an item without changes.
- :rust[`before_delete`]:go[`BeforeDelete`]:php[`beforeDelete`] runs before a record is deleted, once the policy allows it.

Here, a changed item sends the order back to pending, and nobody can delete the items of a shipped order:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/item-hooks]{meta='title="src/admin/resources/orders.rs"'}

::include[../../go/examples/shop/docs/forms/repeater/admin/order_hooks.go#forms/repeater/item-hooks]{meta='title="admin/orders.go"'}

::include[../../php/examples/shop/docs/app/Repeaters/Checked/OrderResource.php#forms/repeater/item-hooks]{meta='title="app/Admin/OrderResource.php"'}

All four run in the same transaction as the save, so an error undoes everything.

## Editing a join table

In a many-to-many relationship, the join table may have columns of its own. For example, a supplier has many products, with a delivery time for each. Pass the relationship and :rust[the column to show as the label]:go[a function that returns the field to show as the label]:php[the column to show as the label] to :rust[`Repeater::belongs_to_many`]:go[`form.NewBelongsToManyRepeater`]:php[`Repeater::belongsToMany`]:

::include[../../rust/examples/shop/docs/forms-rich-fields/src/repeater/mod.rs#forms/repeater/join-rows]{meta='title="src/admin/resources/suppliers.rs" preview="A Products field with a card for Aria Wireless Headphones, marked as preferred, with a lead time of 5 days."'}

::include[../../go/examples/shop/docs/forms/repeater/suppliers/suppliers.go#forms/repeater/join-rows]{meta='title="admin/suppliers.go"'}

::include[../../php/examples/shop/docs/forms/repeater.php#forms/repeater/join-rows]{meta='title="app/Admin/SupplierResource.php"'}

:::php
The second argument is the model of the join table. Name it in the relationship's `using` method, with its columns in `withPivot`:

::include[../../php/examples/shop/docs/models/Supplier.php#forms/repeater/join-rows]{meta='title="app/Models/Supplier.php"'}

::include[../../php/examples/shop/docs/models/Supply.php#forms/repeater/join-rows]{meta='title="app/Models/Supply.php"'}
:::

Each item starts with a select for the related record, and the same record can't appear twice. :rust[The fields in `schema` belong to the join row. If the join row has nothing to fill in, you may leave `schema` out.]:go[The fields in `Schema` belong to the join row. The panel doesn't start without `Schema`.]:php[The other fields belong to the join row. If the join row has nothing to fill in, return an empty array.]

The :rust[`related_label`]:go[`RelatedLabel`]:php[`relatedLabel`] method names the select. :rust[Call it before `schema`. ]The select offers the records that the related model's [resource](../resources/index.md) lets the user list.

When someone saves the form, Halogen updates the join rows to match the list, in the same transaction as the supplier. The items can't be reordered. If your team only needs to choose the records, use a [relationship select](relationship-select.md#many-to-many-relationships).

## Available methods

A repeater also has the [methods fields share](fields.md).

| Option | Rust | Go | PHP | Does |
|---|---|---|---|---|
| Repeater | `Repeater::new` | `NewRepeater` | `Repeater::make` | Edit a list in a JSON column. |
| Fields | `schema` | `Schema` | the last argument of `make` | Set the fields of an item. |
| Columns | `columns` on the item's form | `Columns` | `columns` | Put the fields side by side. |
| Grid | `grid` | `Grid` | `grid` | Put the cards side by side. |
| Table | `table`, `TableColumn::new` | `Table`, `NewTableColumn` | `table`, `TableColumn::make` | Show each item as a row. |
| Table headings | `mark_as_required`, `hidden_header_label`, `wrap_header`, `alignment`, `width` | `MarkAsRequired`, `HiddenHeaderLabel`, `WrapHeader`, `Alignment`, `Width` | `markAsRequired`, `hiddenHeaderLabel`, `wrapHeader`, `alignment`, `width` | Adjust a column of the table. |
| One field | `simple` | `Simple` | `simple` | Show one field without a card. |
| Space | `compact` | `Compact` | `compact` | Tighten the space around the fields. |
| Item label | `item_label`, `item_numbers` | `ItemLabel`, `ItemNumbers` | `itemLabel`, `itemNumbers` | Name each card. |
| Add button | `add_action_label` | `AddActionLabel` | `addActionLabel` | Change the button's text. |
| Insert | `add_between` | `AddBetween` | `addBetween` | Add an item between two others. |
| Copy | `cloneable` | `Cloneable` | `cloneable` | Copy an item. |
| Default | `default_items` | `DefaultItems` | `defaultItems` | Start a new record with a few items. |
| Count | `min_items`, `max_items` | `MinItems`, `MaxItems` | `minItems`, `maxItems` | Limit the number of items. |
| Processing | `max_items_for_processing` | `MaxItemsForProcessing` | `maxItemsForProcessing` | Limit the items that the server reads. |
| Different values | `distinct` on a field | `Distinct` on a field | `distinct` on a field | Refuse a value that another item has. |
| Order | `without_reordering`, `without_reordering_buttons` | `WithoutReordering`, `WithoutReorderingButtons` | `withoutReordering`, `withoutReorderingButtons` | Keep the items in place, or move them by their handles alone. |
| Folding | `collapsible`, `collapsed` | `Collapsible`, `Collapsed` | `collapsible`, `collapsed` | Fold the cards. |
| Confirmation | `requires_delete_confirmation` | `RequiresDeleteConfirmation` | `requiresDeleteConfirmation` | Ask before an item is deleted. |
| Fixed list | `without_adding`, `without_deleting` | `WithoutAdding`, `WithoutDeleting` | `withoutAdding`, `withoutDeleting` | Remove the add or delete buttons. |
| Item buttons | `extra_item_actions` | `ExtraItemActions` | `extraItemActions` | Add buttons to each item. |
| Related records | `Repeater::has_many`, `order_column` | `NewHasManyRepeater`, `OrderColumn` | `Repeater::hasMany`, `orderColumn` | Edit related records and keep their order. |
| Hooks | `after_create`, `after_save`, `before_delete`, `after_delete` | `AfterCreate`, `AfterSave`, `BeforeDelete`, `AfterDelete` | `afterCreate`, `afterSave`, `beforeDelete`, `afterDelete` | Run code as a related record is written. |
| Join table | `Repeater::belongs_to_many`, `related_label` | `NewBelongsToManyRepeater`, `RelatedLabel` | `Repeater::belongsToMany`, `relatedLabel` | Edit linked records and their join rows. |
