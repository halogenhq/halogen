# Repeater

Let your team edit a list of items, each with the same fields, from a JSON column or related records.

## Introduction

A repeater lets your team add several items with the same fields, such as the addresses of a customer. Pass the fields of one item to the `schema` method:

```rs title="src/admin/resources/customers.rs" preview="An Addresses field holding one card with a label, a street, a city and a country, above a button to add another."
use halogen::form::{Form, Repeater, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Address, Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl halogen::ResourceHooks for CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components([Repeater::new(Customer::addresses).schema(address_fields)])
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns([TextColumn::new(Customer::name)])
    }
}

pub fn address_fields(address: Form<Address>) -> Form<Address> {
    address.components((
        TextInput::new(Address::label).required(),
        TextInput::new(Address::street).required(),
        TextInput::new(Address::city).required(),
        TextInput::new(Address::country).required(),
    ))
}
```

The other examples of addresses on this page reuse `address_fields`.

The column holds the items as JSON. Its type is `Json<Vec<Address>>`, or an `Option` of it. Derive `halogen::Input` on the item, so a form field can edit each of its fields:

```rs title="src/models/customer.rs"
use serde::{Deserialize, Serialize};

/// An address that a customer ships to, one of the list on their record.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize, halogen::Input)]
pub struct Address {
    pub label: String,
    pub street: String,
    pub city: String,
    #[serde(default)]
    pub postal_code: Option<String>,
    pub country: String,
    #[serde(default)]
    pub primary: bool,
}
```

:::warning
Each save writes the whole list again. If a field of the item isn't in the form, it goes back to its default. Unless it's an `Option`, give it `#[serde(default)]`, or the save fails. To keep a value without showing it, use a [hidden field](hidden.md).
:::

If each item has a different set of fields, use a [builder](builder.md). For a list of plain words, use a [tags input](tags-input.md). Like every field, a repeater has methods for its [label, help and required mark](fields.md).

## Arranging the items

### Putting fields in columns

By default, the fields of an item are stacked. You may put them side by side using the `columns` method of the item's form:

```rs title="src/admin/resources/customers.rs" preview="An address whose four fields sit in two columns."
Repeater::new(Customer::addresses)
    .schema(|address| address_fields(address).columns(2)),
```

### Showing the cards in a grid

You may put the cards themselves side by side using `grid`:

```rs title="src/admin/resources/customers.rs" preview="Two address cards side by side."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .grid(2),
```

On a narrow screen, the cards are stacked again.

### Using a table

If the items have a few short fields, you may show each one as a row using the `table` method. In this example, a buying guide has a list of links:

```rs title="src/admin/resources/guides.rs" preview="A table of two links, each row with a label, an address and a toggle for a new tab."
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, halogen::Input,
)]
pub struct Link {
    pub label: String,
    pub url: String,
    #[serde(default)]
    pub new_tab: bool,
}

pub fn links(form: Form<Guide>) -> Form<Guide> {
    form.components([Repeater::new(Guide::links)
        .schema(|link: Form<Link>| {
            link.components((
                TextInput::new(Link::label).required(),
                TextInput::new(Link::url).url().required(),
                Toggle::new(Link::new_tab),
            ))
        })
        .table([
            TableColumn::new("Label"),
            TableColumn::new("Address"),
            TableColumn::new("New tab"),
        ])])
}
```

Pass one `TableColumn` for each field, in the same order. If you group fields in a [layout](layout.md), the group takes one column. The panel doesn't start if the numbers differ.

If the form is narrower than 36rem, as on a phone, the fields of a row are stacked under their headings.

You may adjust each column. This table marks the first as required, hides the second heading and wraps the third:

```rs title="src/admin/resources/guides.rs" preview="A table of links with a required Label heading, an empty heading and a centered heading over two lines."
Repeater::new(Guide::links)
    .schema(|link: Form<Link>| {
        link.components((
            TextInput::new(Link::label).required(),
            TextInput::new(Link::url).url().required(),
            Toggle::new(Link::new_tab),
        ))
    })
    .table([
        TableColumn::new("Label").mark_as_required().width("10rem"),
        TableColumn::new("Address").hidden_header_label(),
        TableColumn::new("Open in another tab")
            .wrap_header()
            .alignment(Alignment::Center)
            .width("6rem"),
    ]),
```

- `mark_as_required` adds an asterisk to the heading. The field itself still needs `required`.
- `hidden_header_label` hides the heading but keeps it for screen readers.
- `wrap_header` lets a long heading take several lines.
- `alignment` aligns the heading.
- `width` takes a CSS length.

### Using one field per item

If an item has a single field, you may leave out the card using `simple`:

```rs title="src/admin/resources/guides.rs" preview="Two tips, each a single text input with a button to delete it."
#[derive(
    Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize, halogen::Input,
)]
pub struct Tip {
    pub text: String,
}

pub fn tips(form: Form<Guide>) -> Form<Guide> {
    form.components([Repeater::new(Guide::tips)
        .simple(TextInput::new(Tip::text).hidden_label().required())])
}
```

The column still holds a list of objects, and each one here has a `text`.

### Saving space

You may reduce the space around the fields using `compact`:

```rs title="src/admin/resources/customers.rs" preview="An address card with less space around its fields."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .compact(),
```

This works for cards and for tables.

## Labeling the items

By default, a card's heading is its position, such as "Item 1". You may show the value of a field instead using `item_label`:

```rs title="src/admin/resources/customers.rs" preview="An address card headed Home."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label),
```

The heading changes as your team types. While the field is empty, the card shows its position.

To show both, add `item_numbers`:

```rs title="src/admin/resources/customers.rs" preview="An address card headed 1. Home."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .item_numbers(),
```

## Adding items

### Customizing the add button

By default, the button under the list says "Add to" and the field's label. You may change its text using `add_action_label`:

```rs title="src/admin/resources/customers.rs" preview="A button that says Add address under an address card."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .add_action_label("Add address"),
```

### Adding an item between others

By default, your team adds an item at the end. You may show a button between every two cards using the `add_between` method:

```rs title="src/admin/resources/customers.rs" preview="A plus button between the Home and Office cards."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .add_between(),
```

This has no effect in a grid or a table.

### Copying an item

You may add a button that copies an item using `cloneable`:

```rs title="src/admin/resources/customers.rs" preview="An address card with a copy button beside the delete button."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .cloneable(),
```

The copy appears right after the original.

### Starting with a few items

By default, the list is empty on the create page. You may start with a few items to fill in using `default_items`. Each one holds the default values of its fields:

```rs title="src/admin/resources/customers.rs" preview="Two empty address cards on a Create form."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .default_items(2),
```

If the list has a higher [minimum](#limiting-the-number-of-items), it starts with that many instead. The edit page always shows the items that are saved.

## Limiting the number of items

You may set the lowest and highest number of items using `min_items` and `max_items`:

```rs title="src/admin/resources/customers.rs" preview="Two address cards without a button to add a third."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .min_items(1)
    .max_items(2),
```

Once the list is full, the buttons that add an item disappear.

The panel doesn't start if the highest number is less than the lowest, or less than the number of items the list starts with.

### Limiting the size of a request

By default, a list may hold 500 items when a record is opened or saved. If there are more, the server answers with a 413 error before it checks them. A list inside an item has a limit of its own. You may change this number using `max_items_for_processing`:

```rs title="src/admin/resources/customers.rs"
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .max_items_for_processing(1_000),
```

## Requiring different values

Sometimes no two items may hold the same value. You may check this by calling the `distinct` method on a field of the item. In this example, each address needs its own label, and only one may be the primary address:

```rs title="src/admin/resources/customers.rs"
Repeater::new(Customer::addresses).schema(|address: Form<Address>| {
    address.components((
        TextInput::new(Address::label).required().distinct(),
        TextInput::new(Address::street).required(),
        TextInput::new(Address::city).required(),
        TextInput::new(Address::country).required(),
        Toggle::new(Address::primary).distinct(),
    ))
}),
```

On a toggle, at most one item may be on. Empty fields don't count. In a field with several choices, each choice may appear in one item only.

## Reordering items

Your team may drag the items by their handles, or press the buttons that move an item up or down. The handles also work from the keyboard. Press Space to pick up an item, move it with the arrow keys and press Space again. If the items are [rows of a table](#using-a-table), the moves are in each row's menu until the form is wide enough for the buttons.

You may leave out the buttons using the `without_reordering_buttons` method. Only do this for a list whose order hardly matters, since some people can't drag:

```rs title="src/admin/resources/customers.rs" preview="Two address cards, each with a handle and a delete button."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .without_reordering_buttons(),
```

If the order doesn't matter, you may remove the handles and the buttons using `without_reordering`:

```rs title="src/admin/resources/customers.rs" preview="An address card without a handle or buttons to move it."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .without_reordering(),
```

## Folding the cards

If a list gets long, you may let your team fold the cards using the `collapsible` method:

```rs title="src/admin/resources/customers.rs" preview="An open address card with a button to fold it."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .collapsible(),
```

To start with every card folded, use `collapsed`. You don't need to call both methods:

```rs title="src/admin/resources/customers.rs" preview="Two folded address cards, Home and Office."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .collapsed(),
```

If the list has two cards or more, buttons above it fold and open all of them at once. A card opens by itself if one of its fields has an error. An item that someone adds starts open.

## Removing items

A deleted item disappears from the form at once, and from the record when someone saves the form. Until then, a message offers to put it back. You may ask your team to confirm first using `requires_delete_confirmation`:

```rs title="src/admin/resources/customers.rs" preview="A dialog that asks whether to delete Home."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .requires_delete_confirmation(),
```

If your team should only edit the items that are already there, you may remove the add button using `without_adding` and the delete buttons using `without_deleting`:

```rs title="src/admin/resources/customers.rs" preview="An address card without buttons to add or delete."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .without_adding()
    .without_deleting(),
```

If the items are in a column, these methods only change the form. The server still accepts a longer or shorter list, so also limit the number of items with `min_items` and `max_items`.

## Adding buttons to each item

You may add your own buttons to each item using `extra_item_actions`. This one copies the street to the clipboard:

```rs title="src/admin/resources/customers.rs" preview="An address card with a Copy street button in its heading."
Repeater::new(Customer::addresses)
    .schema(address_fields)
    .item_label(Address::label)
    .extra_item_actions([ClientAction::copy("Copy street", Address::street)]),
```

These buttons work in the browser, so they may copy a value or fill in a field. They can only use the fields of the item's form. For the actions you may use, see [form actions](form-actions.md).

## Reading the form around an item

An item may follow a field outside the list. For example, each address may ask for a postal code only when the customer lives in the United States. A [condition](conditional-fields.md#reading-the-form-around-an-item) reads such a field, and so may the [options of a select](select.md#depending-on-the-form-around-an-item).

## What an item may hold

Most fields work inside an item, with a few exceptions:

- A field can't use the `unique` rule. To keep the items of one list different, see [requiring different values](#requiring-different-values).
- A field can't have a form action that runs on the server.
- A select can't choose from a [table](relationship-select.md#choosing-a-record-from-a-table). It may still [create and edit its options](relationship-select.md#where-a-select-may-open-a-form).
- The items of a JSON column can't hold a repeater of related records.

A JSON column is saved as a whole. If the user may not see or change one field of the items, they can't edit the list.

### Asking for a password in an item

An item may ask for a [password](text-input.md#asking-for-a-password). The page shows the item without it, and leaving the field blank keeps the saved one.

In a JSON column, Halogen gives each item a `_key`. It finds the password again after your team moves the item or changes its other fields. A copy of an item keeps the password of the original.

The key changes each time the item changes. If someone saves an older page after that, the save fails with an error on the list, and the password isn't lost.

## Editing related records

A repeater may also edit the records of a has-many relationship, such as the items of an order. Pass the relationship to `Repeater::has_many`:

```rs title="src/admin/resources/orders.rs" preview="A table of two order items, each with a product, a quantity and a unit price."
Repeater::has_many(Order::items)
    .schema(|item: Form<OrderItem>| {
        item.components((
            Select::relationship(OrderItem::product_id, Product::name)
                .label("Product")
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity).required().min_value(1),
            TextInput::new(OrderItem::unit_price)
                .prefix("$")
                .required()
                .min_value(0.0),
        ))
    })
    .table([
        TableColumn::new("Product").mark_as_required(),
        TableColumn::new("Quantity")
            .mark_as_required()
            .width("8rem"),
        TableColumn::new("Unit price")
            .mark_as_required()
            .width("10rem"),
    ])
    .label("Items")
    .add_action_label("Add item"),
```

When someone saves the form, Halogen updates these records and creates one for each item that they added or copied. This happens in the same transaction as the order, so a failure undoes everything.

:::warning
A record that is missing from the list is deleted. If its resource keeps a [trash](../resources/deleting-records.md), the record moves there, and the list leaves out the records that are already in it. If your team should only see part of the records, use a [relation manager](../resources/managing-relationships.md) instead.
:::

If you call `without_deleting`, missing records stay in the database.

The related model needs a [resource](../resources/index.md) in the same panel, or the panel doesn't start. The [policy](../users/policies.md) of that resource decides who may create, update and delete each record. If it refuses one, nothing is saved.

A relation manager also suits longer lists, since your team may search and sort them.

### Keeping the order

By default, related records are listed by their keys and can't be moved. If the related table has an integer column for the position, pass it to `order_column`:

```rs title="src/admin/resources/guides.rs"
Repeater::has_many(Guide::steps)
    .schema(|step: Form<GuideStep>| {
        step.components([TextInput::new(GuideStep::title).required()])
    })
    .order_column(GuideStep::position),
```

Your team may then reorder the items. Each save writes their positions, starting from 1.

### Repeating records inside records

The items of a has-many repeater may hold another one. In this example, a customer has orders, and each order has items:

```rs title="src/admin/resources/customers.rs" preview="An order card with its number, total, country and date, holding a nested card for one item."
use halogen::form::{DateTimePicker, Form, Repeater, Select, TextInput};

use crate::models::{Customer, Order, OrderItem, Product};

pub fn form(form: Form<Customer>) -> Form<Customer> {
    form.components([Repeater::has_many(Customer::orders).schema(
        |order: Form<Order>| {
            order.columns(2).components((
                TextInput::new(Order::number).required().max_length(20),
                TextInput::new(Order::total)
                    .prefix("$")
                    .required()
                    .min_value(0.0),
                TextInput::new(Order::shipping_country)
                    .required()
                    .max_length(100),
                DateTimePicker::new(Order::placed_at).required(),
                Repeater::has_many(Order::items)
                    .schema(|item: Form<OrderItem>| {
                        item.components((
                            Select::relationship(
                                OrderItem::product_id,
                                Product::name,
                            )
                            .label("Product")
                            .required(),
                            TextInput::new(OrderItem::quantity)
                                .required()
                                .min_value(1),
                            TextInput::new(OrderItem::unit_price)
                                .prefix("$")
                                .required()
                                .min_value(0.0),
                        ))
                    })
                    .column_span_full(),
            ))
        },
    )])
}
```

When an order is removed, its items are deleted first. If the inner repeater has `without_deleting`, nobody can remove an order that still has items, and the save is refused.

### Copying the items with their record

When your team [copies a record](../actions/built-in-actions.md#copying-the-items-of-a-repeater), its items stay with the original unless you name the repeater's relationship in `copied_items`.

### Showing a total

A function on the repeater runs each time someone changes, adds or removes an item. Use it to [add up the items](conditional-fields.md#adding-up-a-repeater) while someone fills in the form, to [change their fields](conditional-fields.md#filling-the-items-of-a-repeater) or to [add and remove items](conditional-fields.md#adding-and-removing-the-items-of-a-repeater).

### Uploading files

An item may hold a [file upload](file-upload.md) too. This form edits the manuals of the products in a category:

```rs title="src/admin/resources/categories.rs" preview="A Manuals field holding the name of a product and its PDF."
use halogen::form::{FileUpload, Form, Repeater, TextInput};

use crate::models::{Category, Product};

pub fn form(form: Form<Category>) -> Form<Category> {
    form.components([Repeater::has_many(Category::products)
        .schema(|product: Form<Product>| {
            product.components((
                TextInput::new(Product::name).required().max_length(255),
                FileUpload::new(Product::manual)
                    .disk("public")
                    .directory("manuals")
                    .accepted_file_types(["application/pdf"]),
            ))
        })
        .label("Manuals")
        .without_adding()
        .without_deleting()])
}
```

### Running code when an item is saved

You may run your own code when a related record is written. The `after_create` and `after_delete` methods run after a record is created or deleted. In this example, adding an item takes it out of the stock, and deleting it puts it back:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, Repeater, Select, TextInput};

use crate::models::{Order, OrderItem, Product, User};

pub fn form(form: Form<Order>) -> Form<Order> {
    form.components([Repeater::has_many(Order::items)
        .schema(item_fields)
        .after_create(async |item: &OrderItem, _user: &User| {
            restock(item.product_id, -item.quantity).await
        })
        .after_delete(async |item: &OrderItem, _user: &User| {
            restock(item.product_id, item.quantity).await
        })])
}

fn item_fields(item: Form<OrderItem>) -> Form<OrderItem> {
    item.components((
        Select::relationship(OrderItem::product_id, Product::name)
            .label("Product")
            .required(),
        TextInput::new(OrderItem::quantity).required().min_value(1),
        TextInput::new(OrderItem::unit_price)
            .prefix("$")
            .required()
            .min_value(0.0),
    ))
}

async fn restock(product_id: i64, units: i32) -> laravel::Result<()> {
    Product::query()
        .filter(Product::id.eq(product_id))
        .increment(Product::stock, units)
        .await?;
    Ok(())
}
```

There are two more methods:

- `after_save` runs after an existing record is updated, but not for an item without changes.
- `before_delete` runs before a record is deleted, once the policy allows it.

Here, a changed item sends the order back to pending, and nobody can delete the items of a shipped order:

```rs title="src/admin/resources/orders.rs"
Repeater::has_many(Order::items)
    .schema(item_fields)
    .after_save(async |item: &OrderItem, _user: &User| {
        let mut order = Order::find_or_fail(item.order_id).await?;
        order.update().status(OrderStatus::Pending).await?;
        Ok(())
    })
    .before_delete(async |item: &OrderItem, _user: &User| {
        let order = Order::find_or_fail(item.order_id).await?;
        if order.shipped_at.is_some() {
            return Err(laravel::abort_with(
                409,
                "This order has shipped. Its items can't be deleted.",
            ));
        }
        Ok(())
    }),
```

All four run in the same transaction as the save, so an error undoes everything.

## Editing a join table

In a many-to-many relationship, the join table may have columns of its own. For example, a supplier has many products, with a delivery time for each. Pass the relationship and the column to show as the label to `Repeater::belongs_to_many`:

```rs title="src/admin/resources/suppliers.rs" preview="A Products field with a card for Aria Wireless Headphones, marked as preferred, with a lead time of 5 days."
Repeater::belongs_to_many(Supplier::products, Product::name)
    .related_label("Product")
    .schema(|supply: Form<Supply>| {
        supply.columns(2).components((
            Toggle::new(Supply::preferred),
            TextInput::new(Supply::lead_time_days)
                .suffix("days")
                .min_value(1),
        ))
    }),
```

Each item starts with a select for the related record, and the same record can't appear twice. The fields in `schema` belong to the join row. If the join row has nothing to fill in, you may leave `schema` out.

The `related_label` method names the select. Call it before `schema`. The select offers the records that the related model's [resource](../resources/index.md) lets the user list.

When someone saves the form, Halogen updates the join rows to match the list, in the same transaction as the supplier. The items can't be reordered. If your team only needs to choose the records, use a [relationship select](relationship-select.md#many-to-many-relationships).

## Available methods

A repeater also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Repeater | `Repeater::new` | Edit a list in a JSON column. |
| Fields | `schema` | Set the fields of an item. |
| Columns | `columns` on the item's form | Put the fields side by side. |
| Grid | `grid` | Put the cards side by side. |
| Table | `table`, `TableColumn::new` | Show each item as a row. |
| Table headings | `mark_as_required`, `hidden_header_label`, `wrap_header`, `alignment`, `width` | Adjust a column of the table. |
| One field | `simple` | Show one field without a card. |
| Space | `compact` | Tighten the space around the fields. |
| Item label | `item_label`, `item_numbers` | Name each card. |
| Add button | `add_action_label` | Change the button's text. |
| Insert | `add_between` | Add an item between two others. |
| Copy | `cloneable` | Copy an item. |
| Default | `default_items` | Start a new record with a few items. |
| Count | `min_items`, `max_items` | Limit the number of items. |
| Processing | `max_items_for_processing` | Limit the items that the server reads. |
| Different values | `distinct` on a field | Refuse a value that another item has. |
| Order | `without_reordering`, `without_reordering_buttons` | Keep the items in place, or move them by their handles alone. |
| Folding | `collapsible`, `collapsed` | Fold the cards. |
| Confirmation | `requires_delete_confirmation` | Ask before an item is deleted. |
| Fixed list | `without_adding`, `without_deleting` | Remove the add or delete buttons. |
| Item buttons | `extra_item_actions` | Add buttons to each item. |
| Related records | `Repeater::has_many`, `order_column` | Edit related records and keep their order. |
| Hooks | `after_create`, `after_save`, `before_delete`, `after_delete` | Run code as a related record is written. |
| Join table | `Repeater::belongs_to_many`, `related_label` | Edit linked records and their join rows. |
