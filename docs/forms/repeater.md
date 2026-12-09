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

`Repeater` edits a list of items that share one typed form.

![A customer's addresses: two cards headed "Home" and "Office", each with its street, city, postal code and country, and a button that adds an address](/previews/forms/repeater.png)

## Usage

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

Items derive `halogen::Input`, `Serialize` and `Deserialize`. The derive supplies typed field keys for the item form:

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

The field starts empty and submits an array of objects. Each item validates against its own fields and conditions. Errors identify item paths, such as `addresses.1.city`; list rules report on `addresses`. Only declared writable fields reach decoding, so omitted struct members need serde defaults.

**Binds to:** `Json<Vec<T>>` or its `Option` equivalent, where `T` derives `Input`. The relationship constructor binds to a has-many relation.

**Compiles only on:** typed item lists, with item fields bound to that item type.

<details>
<summary>A repeater bound to a string list</summary>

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

Use [`TagsInput`](tags-input.md) for plain text items.

</details>

<details>
<summary>A parent-model field inside an item form</summary>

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

`Repeater` also takes every [field option](field-basics.md) and shared [validation rule](validation.md).

## Items

### `schema`

Builds each item from an empty one-column `Form<T>`. The form supports layouts, nested JSON lists and field conditions evaluated within the item.

[Uploads](file-upload.md) bind to the list and field path rather than an item instance. An item may retain paths already held by that field in the record's items or consume a matching upload token. Other paths fail at the item's error path.

[Relationship selects](relationship-select.md) use the related resource without requiring `#[belongs_to]` on the input struct. [Dependent options](dependent-options.md) read parents within the same item. Item-field `visible_to` and `editable_by` restrictions apply throughout. Because a JSON list is replaced whole, a user denied access to any item field sees the list read-only, with hidden values omitted.

`distinct()` rejects a nonempty value repeated by an earlier item. Blank text, `null` and `false` do not count, allowing at most one checked primary-address toggle. Outside item forms, `distinct()` imposes no check. A select's sibling-selection option also disables choices used elsewhere in the list.

Item forms reject `unique`, server [form actions](form-actions.md), [live hooks](live-fields.md), option-form selects and nested has-many repeaters. Cyclic conditions also fail boot. Errors identify the incompatible field:

```text
the `label` field of the `addresses` repeater's items can't be `unique`, which only a model's column can be
```

[`Repeater::schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.schema)

## Layout

Cards show their item-label value, falling back to a label such as **Item 2**.

### `table`

Displays items as table rows with one column per item-form component. Headers replace visible cell labels while retaining accessible names. Wide tables scroll horizontally. A component-count mismatch stops boot:

```text
the `addresses` repeater's table has 3 columns for the 6 components of its items
```

`TableColumn` supports `mark_as_required`, `hidden_header_label`, `wrap_header`, `alignment` and CSS `width`. The [has-many example](#repeaterhas_many) uses table rows for order items.

[`table` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.table)

### `grid`

Places cards in numeric or responsive columns. Numeric counts fit as many 14 rem columns as the container allows.

[`grid` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.grid)

### `simple`

Displays one field per item without a card or heading. Values remain objects, such as `[{ "street": .. }]`.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::{Address, Customer};
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((
Repeater::new(Customer::addresses).simple(TextInput::new(Address::street).required())
# ,)) }
# fn main() {}
```

[`simple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.simple)

### `compact`

Reduces card or cell spacing.

[`compact` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.compact)

### `item_label`

Uses an item field's value as its heading, such as `Address::label` for **Home**.

[`item_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.item_label)

### `item_numbers`

Prefixes headings with positions, such as **2. Office**.

[`item_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.item_numbers)

### `without_item_label_truncation`

Wraps long headings instead of truncating them.

[`without_item_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_item_label_truncation)

## Adding and deleting

### `add_action_label`

Replaces the add button's default label of **Add to** followed by the field label.

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_action_label)

### `add_action_alignment`

Places the add button at `Alignment::Center` or `End` instead of `Start`.

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_action_alignment)

### `add_between`

Adds insertion controls between cards. Table and grid modes add only at the end.

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_between)

### `min_items`

Requires a minimum count and initializes an unfilled form with at least that many blank items.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.min_items)

### `max_items`

Limits the count in validation and disables adding or cloning beyond it.

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items)

### `default_items`

Initializes an unfilled form with the requested number of items using their defaults, raised to `min_items` if necessary. Edit uses the record's items. An initial count above `max_items` stops boot:

```text
the `addresses` repeater starts with 6 items, but holds at most 5
```

[`default_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.default_items)

### `cloneable`

Adds a control to copy an item immediately after itself.

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.cloneable)

### `collapsible`

Allows cards to collapse to headings, starting expanded.

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.collapsible)

### `collapsed`

Allows collapsing and starts folded. Validation errors expand affected items.

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.collapsed)

### `without_adding`

Hides add controls. Use `max_items` to constrain submitted values on the server.

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_adding)

### `without_deleting`

Hides delete controls. Use `min_items` for a submitted-count requirement. Has-many saves also retain omitted related records when deletion is disabled.

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_deleting)

### `requires_delete_confirmation`

Asks before removing an item.

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.requires_delete_confirmation)

### `extra_item_actions`

Adds [client actions](form-actions.md#client-actions) operating on the item's values. They can copy a field or fill it from another. An action referencing a field absent from the item form stops boot.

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

[`extra_item_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.extra_item_actions)

## Ordering

Drag a card, row or line by its handle. Keyboard users pick it up with Space or Enter, move with arrows, Home or End, and drop with Space or Enter. Escape restores its position. Movement is announced in the panel language, and dropping produces one field change.

### `without_reordering`

Removes movement controls and retains insertion order.

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_reordering)

### `reorderable_with_buttons`

Adds up/down controls beside the handle.

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.reorderable_with_buttons)

## Limits

### `max_items_for_processing`

Sets the processing limit, which defaults to 500. Oversized submissions or stored lists loaded for display return `413` before item validation. This differs from the user-facing `max_items` rule.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes the processing limit.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_max_items_for_processing)

## `Repeater::has_many`

Edits related records using a form bound to their model:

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

After saving the owner, the transaction updates items carrying one of its related keys, creates items without a matching key through the relation, and deletes omitted records unless deletion is disabled. Unchanged items write nothing. Model setters, hooks and events run for each write.

The related resource's policy authorizes every create, update and delete. A missing resource stops boot; a denial returns `403` and rolls back the owner and all children. File uploads and nested has-many repeaters are rejected in these item forms.

Choose a [relation manager](../resources/relation-managers.md) when records need their own search, filters, pagination, scoped list or actions. Has-many repeaters suit a few records edited together with their owner.

[`Repeater::has_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.has_many)

### `order_column`

Stores positions from 1 in an integer column and reads items in that order. It enables reordering; without it, items follow their keys. Noninteger columns fail compilation.

[`order_column` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.order_column)

## Testing

Submit item values with [`FormData`](../testing/forms.md) and assert errors at their indexed paths:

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
