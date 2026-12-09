---
title: Repeater
description: A list of items that each fill a small form, kept in a JSON column or written as the records of a has-many relation.
type: reference
related:
  - forms/builder
  - forms/tags-input
  - resources/relation-managers
  - forms/field-basics
prerequisites:
  - forms
filament: Repeater
preview: A customer's form with two addresses, Home and Office, each a card of its label, Primary toggle, street, postal code, city and country, and an Add address button.
---

`Repeater` is a field that holds a list of items of one shape, each filled in through a small form of its own.

![A customer's addresses: two cards headed "Home" and "Office", each with its street, city, postal code and country, and a button that adds an address](/previews/forms/repeater.png)

## Usage

A customer ships to several addresses, one of them the primary:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, Repeater, TextInput, Toggle};
use halogen::table::{Table, TextColumn};

use crate::models::{Address, Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            TextInput::new(Customer::country).required().max_length(100),
            Repeater::new(Customer::addresses)
                .schema(|address: Form<Address>| {
                    address.columns(2).components((
                        TextInput::new(Address::label).required().max_length(50),
                        // One address at most is the primary.
                        Toggle::new(Address::primary).distinct(),
                        TextInput::new(Address::street).required().column_span_full(),
                        TextInput::new(Address::postal_code).max_length(20),
                        TextInput::new(Address::city).required().max_length(100),
                        TextInput::new(Address::country).required().max_length(100),
                    ))
                })
                .item_label(Address::label)
                .add_action_label("Add address")
                .max_items(5)
                .collapsible()
                .column_span_full(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

The item is a struct that derives `halogen::Input`, `Serialize` and `Deserialize`, which gives it a typed key per field, such as `Address::city`. The item form's fields bind to those keys, so a field of the parent model fails to compile there:

```rust,standalone_crate {title="src/models/customer.rs"}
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
# fn main() {}
```

The browser sends the items as a JSON array of objects, and the field starts without any. The server validates each item by its form's rules, with the item's own values in its conditions, and reports an item's errors under its path, such as `addresses.1.city`, so the page marks the field of the right item. Each item keeps only the values of its form's fields, which then decode into the struct, so a field the form doesn't hold takes its `#[serde(default)]`. The list's own rules, such as [`max_items`](#max_items), report on the list, as `addresses`.

**Binds to:** `Json<Vec<T>>`, or an `Option` of one, of a struct `T` that derives `halogen::Input`. [`Repeater::has_many`](#repeaterhas_many) binds to a `#[has_many]` relation instead.

**Compiles only on those columns.**

<details>
<summary><code>Repeater</code> on a list of strings</summary>

```text
error[E0277]: the trait bound `String: Input` is not satisfied
   |
   |     form.components((Repeater::new(Customer::tags),))
   |                      ------------- ^^^^^^^^^^^^^^ the trait `Input` is not implemented for `String`
   |                      |
   |                      required by a bound introduced by this call
   |
   = note: required for `Option<laravel::db::json::Json<Vec<String>>>` to implement `ItemList`
```

A list of plain texts is a [`TagsInput`](tags-input.md)'s.

</details>

<details>
<summary>A field of the parent model in the item form</summary>

```text
error[E0277]: `halogen::form::TagsInput<Customer>` isn't a component of a `Form<Address>`
   |
   |     address.components((TagsInput::new(Customer::tags),))
   |             ----------  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this component isn't bound to a column of `Address`
   |             |
   |             required by a bound introduced by this call
   |
   = note: a form's fields take its own model's columns, as in `TextInput::new(Post::title)` in a `Form<Post>`
```

</details>

## Options

| Method | Takes | Does |
|---|---|---|
| [`schema`](#schema) | `FnOnce(Form<T>) -> Form<T>` | Builds the form each item fills |
| [`table`](#table) | `TableColumn`s | Shows the items as the rows of a table |
| [`grid`](#grid) | columns | Sets the item cards side by side |
| [`simple`](#simple) | one field | Makes each item its one field |
| [`compact`](#compact) | | Fits the items into less room |
| [`item_label`](#item_label) | a column of `T` | Heads each item with a field's value |
| [`item_numbers`](#item_numbers) | | Starts each heading with the item's position |
| [`without_item_label_truncation`](#without_item_label_truncation) | | Wraps a long heading |
| [`add_action_label`](#add_action_label) | `impl Into<String>` | Words the add button |
| [`add_action_alignment`](#add_action_alignment) | `Alignment` | Places the add button |
| [`add_between`](#add_between) | | Adds a button between each two items |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many items the list holds |
| [`default_items`](#default_items) | `u32` | The items a form without a value starts with |
| [`cloneable`](#cloneable) | | Adds a button that copies an item |
| [`collapsible`](#collapsible), [`collapsed`](#collapsed) | | Lets the user fold the items |
| [`without_adding`](#without_adding), [`without_deleting`](#without_deleting) | | Leaves out the add or delete buttons |
| [`requires_delete_confirmation`](#requires_delete_confirmation) | | Asks before an item goes |
| [`extra_item_actions`](#extra_item_actions) | `ClientAction<T>`s | Adds browser actions to each item |
| [`without_reordering`](#without_reordering), [`reorderable_with_buttons`](#reorderable_with_buttons) | | Changes how items move |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps how many items a request may carry |
| [`order_column`](#order_column) | an integer column | Keeps a has-many repeater's order |

`Repeater` also takes every [field option](field-basics.md) and the field's [validation rules](validation.md).

## Items

### `schema`

Builds the form each item fills, from an empty form of one column, which the item form's own `columns` widens. The item form is a form like any other, with layouts, conditions and every kind of field:

- **Files.** A [file field](file-upload.md) uploads for its path, the list's name and its own, and its token fills that field in any item and no other field. A save takes, in each item, a token uploaded for the path, `null`, or a path the record holds in that field, and anything else is a `422` under the item's path.
- **Related records.** A [relationship select](relationship-select.md) needs no `#[belongs_to]` on the item's struct. It offers the records of the related model's resource, from `{panel}/{resource}/fields/{path}/options`, to a user whom that resource lets `view_any`.
- **Options that follow other fields.** A select's [dependent options](dependent-options.md) read their parents from the item, so each item's options follow its own values.
- **Who sees and changes it.** `visible_to` and `editable_by` hold for the field in every item. A JSON list is written whole, so a user whom an item field hides from or locks against sees the whole list read-only, without the hidden field's values.
- **Values that differ between items.** `distinct()` requires a value no other item holds. The error, such as "The primary field has a duplicate value.", marks the later of two items alike. Blank text, `null` and `false` don't count, so on a `Toggle` or a `Checkbox` one item at most may be on. Outside a list's items, `distinct()` checks nothing.
- **Fields that answer on the server.** A [live field](live-fields.md) in an item runs its hook on that item: the hook reads and sets the item's fields by the item's path.
- **Choices that another item took.** A select's `disable_options_when_selected_in_sibling_repeater_items()` shows the options another item chose without letting the user pick them, and is `distinct()` as well.

A few fields work on the form's own state or record, and the panel fails to boot on them in an item form: a `unique` field, a select with `create_option_form` or `edit_option_form`, a [form action](form-actions.md), and item conditions that read one another in a cycle. The boot error names the field, as in:

```text
the `label` field of the `addresses` repeater's items can't be `unique`, which only a model's column can be
```

[`Repeater::schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.schema)

## Layout

By default each item is a card under a heading: the value of its [`item_label`](#item_label) field, or "Item 2" while that is blank.

### `table`

Makes each item a row of a table, whose columns head the item form's components in their order. A cell holds its field without the label, which the column's header shows and screen readers still read. A table wider than the page scrolls sideways. The panel fails to boot when the table has another number of columns than the item form has components:

```text
the `addresses` repeater's table has 3 columns for the 6 components of its items
```

A `TableColumn` takes `mark_as_required()`, which puts the required mark in its header, `hidden_header_label()`, which leaves the header to screen readers, `wrap_header()`, `alignment(Alignment::End)`, and `width("8rem")`, a CSS length. See [`Repeater::has_many`](#repeaterhas_many) for a table of an order's items.

### `grid`

Sets the cards side by side, in as many of these columns as keep 14 rem each in the list's container, or in a `Responsive` count of them.

### `simple`

Reduces each item to its one field, which shows alone between the item's handle and its buttons, with no card and no heading. The items stay objects of the struct, as `[{ "street": .. }]`, so the column keeps its type.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Address, Customer};
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
Repeater::new(Customer::addresses).simple(TextInput::new(Address::street).required())
# ,)) }
# fn main() {}
```

### `compact`

Fits the items, a table's cells or the cards, into less room.

### `item_label`

Heads each item with its value of a field of the struct, as `item_label(Address::label)` reads "Home".

### `item_numbers`

Starts each item's heading with its position, as "2. Office".

### `without_item_label_truncation`

Wraps a heading longer than its line, rather than ending it in an ellipsis.

## Adding and deleting

### `add_action_label`

Words the button under the list that adds an item, rather than "Add to" and the field's label.

### `add_action_alignment`

Places that button at `Alignment::Center` or `Alignment::End` of the row under the list, rather than at its start.

### `add_between`

Also sets a button between each two items, which adds an item there. A table or a grid adds at its end alone.

### `min_items`

Requires at least that many items, with the `min_items` rule. A form without a value starts with that many blank items.

### `max_items`

Allows at most that many items, with the `max_items` rule. The add and clone buttons stop at the maximum.

### `default_items`

Starts a form without a value, such as a create page's or an action's modal, with that many items of the item form's defaults, or with `min_items` when that's more, so a modal that needs an item opens with one. An edit page shows the record's items, however few. The panel fails to boot when a form would start with more items than `max_items`:

```text
the `addresses` repeater starts with 6 items, but holds at most 5
```

### `cloneable`

Adds a button that copies an item right after it.

### `collapsible`

Lets the user fold each card down to its heading. Items start expanded.

### `collapsed`

Makes the items collapsible and starts them folded. A folded item unfolds when one of its fields has an error.

### `without_adding`

Leaves out the buttons that add items. `max_items` still validates what a save submits.

### `without_deleting`

Leaves out the buttons that delete items. `min_items` still validates what a save submits, and a has-many repeater keeps the related records a save leaves out.

### `requires_delete_confirmation`

Asks the user to confirm before an item goes, for items that take a while to fill in.

### `extra_item_actions`

Adds [client actions](form-actions.md#client-actions) of the item struct to each item, beside its own buttons, and the browser runs them on that item's values: `ClientAction::copy` copies a field's value, and `ClientAction::set` fills a field from another. A JSON list's items have no key a server action could name, so items take browser actions alone. The panel fails to boot on an action that names a field the item form doesn't hold.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
use halogen::action::ClientAction;
# use crate::models::{Address, Customer};
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((

Repeater::new(Customer::addresses)
    .extra_item_actions([ClientAction::copy("Copy street", Address::street)])
# ,)) }
# fn main() {}
```

## Ordering

Every item has a handle, the grip at the start of its heading, row or line, by which the user drags it. The handle is a button, so the keyboard reaches it too: Space or Enter picks the item up, the arrow keys move it, Home and End take it to the start or the end, Space or Enter drops it, and Escape puts it back. Screen readers hear each step in the panel's language, such as "Dropped Office at position 1 of 3.". A move changes the field once, as the item drops.

### `without_reordering`

Keeps the items in the order they were added, for a list whose order means nothing.

### `reorderable_with_buttons`

Adds buttons beside the handle that move an item up and down, for a user who moves it by a step or two.

## Limits

### `max_items_for_processing`

A repeater processes 500 items at most. A save that submits a longer list, or an edit page that loads one, fails with a `413` before any item is validated. `max_items_for_processing(n)` sets another limit. It isn't `max_items`, which is a rule whose message the user sees.

### `without_max_items_for_processing`

Processes every item, however many.

## `Repeater::has_many`

Edits the records of a `#[has_many]` relation rather than a JSON column, and its `schema` takes a form of the related model. An order's items are records of their own, which the order's form edits in a table:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Order, OrderItem, Product};
# fn form(form: Form<Order>) -> Form<Order> { form.components((
Repeater::has_many(Order::items)
    .schema(|item: Form<OrderItem>| {
        item.components((
            Select::relationship(OrderItem::product_id, Product::name)
                .searchable()
                .required(),
            TextInput::new(OrderItem::quantity).required().min_value(1),
            TextInput::new(OrderItem::unit_price).prefix("$").required().min_value(0.0),
        ))
    })
    .table([
        TableColumn::new("Product").mark_as_required(),
        TableColumn::new("Quantity").mark_as_required().width("8rem"),
        TableColumn::new("Unit price").mark_as_required().width("10rem"),
    ])
    .label("Items")
    .add_action_label("Add item")
# ,)) }
# fn main() {}
```

Once the order is written, the save writes the items inside the same transaction, through the related model's setters, so its hooks and events run on each:

- an item that carries the key of one of the order's items updates it, and an item that changes nothing writes nothing;
- any other item, such as one the user added or cloned, creates a record through the relation, which fills in its foreign key;
- a related record that no item names is deleted, unless the repeater has [`without_deleting`](#without_deleting).

The policy of the related model's resource authorizes each of these writes, `create`, `update` or `delete`, so the panel needs a resource for `OrderItem` and fails to boot without one. A denial is a `403` that rolls back the whole save: the order, and every item written before the denial. The items take every kind of field, file uploads included, and a has-many repeater inside them writes its own records in the same transaction, after their parent.

A has-many repeater suits a few records that mean something only with their owner and are edited with it in one save, as an order's lines are. Many records, or records that need a table, a query scope or actions of their own, belong in a [relation manager](../resources/relation-managers.md).

[`Repeater::has_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.has_many)

### `order_column`

Keeps the items' order in an integer column of the related model, into which each save writes each item's position from 1, and by which the edit page lists the records. It lets the user reorder the items; without it, they follow the order of their keys and don't move. A column that isn't an integer fails to compile.

## Testing

Send the items with [`FormData`](../testing/forms.md), as values of the struct. An item's error carries its path:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Address, Customer, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::prelude::*;

fn address(label: &str) -> Address {
    Address {
        label: label.to_owned(),
        street: "1 Market Street".to_owned(),
        city: "San Francisco".to_owned(),
        postal_code: None,
        country: "United States".to_owned(),
        primary: true,
    }
}

#[laravel::test]
async fn one_address_is_primary(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let addresses = vec![address("Home"), address("Office")];

    app.halogen()
        .update::<CustomerResource>(
            customer.id,
            FormData::new().set(Customer::addresses, Some(Json(addresses))),
        )
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["addresses.1.primary"]);
    Ok(())
}
```

## See also

- Reference: [`Builder`](builder.md), for items of several shapes
- Reference: [`TagsInput`](tags-input.md), for a list of single texts
- How-to: [Manage related records](../resources/relation-managers.md)
- Testing: [Test forms](../testing/forms.md)
- [`Repeater` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html)
