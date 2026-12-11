---
title: Repeater
description: Edit typed lists in JSON columns or has-many relations, with item forms, ordering, cards and table layouts.
type: reference
related:
  - forms/builder
  - forms/tags-input
  - resources/relation-managers
  - forms/field-basics
prerequisites:
  - forms
filament: Repeater
---

`Repeater` edits a list by repeating a typed item form for every stored item.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with two addresses, Home and Office, each a card of its label, Primary toggle, street, postal code, city and country, and an Add address button."}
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

Derive `halogen::Input`, `Serialize` and `Deserialize` on the item struct. `Input` provides typed keys for its fields:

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

An unconfigured list starts empty and submits objects in an array. Validation evaluates each item's fields and expressions. Item errors use paths such as `addresses.1.city`; list errors use `addresses`. Decoding receives only declared writable fields, so other struct members need serde defaults.

**Binds to:** `Json<Vec<T>>` and nullable equivalents with `T: Input`. Use the relationship constructor for a has-many relation.

**Compiles only on:** typed item lists whose child fields belong to the item type.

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

Choose [`TagsInput`](tags-input.md) when every list item is plain text.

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

Labels, field access and shared rules use [field options](field-basics.md) and [validation](validation.md).

## Items



### `schema`

`Repeater::schema` starts an empty, one-column `Form<T>` for each item. It supports layouts, nested JSON lists and expressions evaluated against that item's values.

[Uploads](file-upload.md) belong to a list and field path. Each item can keep a path already stored under that field in the record's items or use a matching upload token. Other paths produce an error at the item's field path.

[Relationship selects](relationship-select.md) use the related resource; input structs need no `#[belongs_to]` declaration. [Dependent options](dependent-options.md) resolve parents inside the same item. Item fields retain their `visible_for` and `editable_for` restrictions. Since saving replaces the JSON list, denial on any item field makes the list read-only and omits hidden values.

`distinct()` rejects a nonempty value already present in an earlier item. It ignores blank text, `null` and `false`, so only one primary-address toggle can be checked. It performs no check outside item forms. A select can also disable values chosen in sibling items.

Item forms cannot use `unique`, server [form actions](form-actions.md), [live hooks](live-fields.md), option-form selects or nested has-many repeaters. Boot also rejects expression cycles. Errors name the unsupported field:

```text
the `label` field of the `addresses` repeater's items can't be `unique`, which only a model's column can be
```

[`Repeater::schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.schema)

## Layout

Each card's heading uses the item-label field when available, otherwise a numbered label such as **Item 2**.

### `table`

`Repeater::table` turns items into rows, with one column for every item-form component. Headers replace visible field labels while preserving accessible names. Tables scroll horizontally when needed. Boot rejects a column-count mismatch:

```text
the `addresses` repeater's table has 3 columns for the 6 components of its items
```

Configure headers and cells through `TableColumn`'s `mark_as_required`, `hidden_header_label`, `wrap_header`, `alignment` and CSS `width`. The [has-many example](#repeaterhas_many) shows order items in this layout.

```rust,standalone_crate {preview="An Addresses table with Home and Office rows under Label, Street, City and Country headers."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .table([
            TableColumn::new("Label"),
            TableColumn::new("Street"),
            TableColumn::new("City"),
            TableColumn::new("Country"),
        ]),))
}
# fn main() {}
```

[`table` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.table)

### `grid`

`grid` puts the item cards in columns. Numeric counts adapt to preserve at least 14 rem per column.

```rust,standalone_crate {preview="Home and Office address cards side by side, each with its Label, Street, City and Country inputs."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .grid(2),))
}
# fn main() {}
```

[`grid` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.grid)

### `simple`

`Repeater::simple` displays a single field per item, with no heading or card. Submitted items still have object shape, such as `[{ "street": .. }]`.

```rust,standalone_crate {preview="An Addresses list of two plain street inputs, 1480 Valencia Street and 600 Montgomery Street, above an Add to Addresses button."}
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

`compact` reduces spacing in card bodies and table cells.

```rust,standalone_crate {preview="Home and Office address cards with compact spacing around their Label, Street, City and Country inputs."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .compact(),))
}
# fn main() {}
```

[`compact` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.compact)

### `item_label`

`item_label` uses a typed item column as the card heading.

```rust,standalone_crate {preview="Address cards headed Home and Office, each with its Label, Street, City and Country inputs."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label),))
}
# fn main() {}
```

[`item_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.item_label)

### `item_numbers`

`item_numbers` prefixes a labelled card heading with its one-based position.

```rust,standalone_crate {preview="Address cards headed 1. Home and 2. Office."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .item_numbers(),))
}
# fn main() {}
```

[`item_numbers` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.item_numbers)

### `without_item_label_truncation`

`without_item_label_truncation` lets a long heading wrap.

```rust,standalone_crate
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::street)
        .without_item_label_truncation(),))
}
# fn main() {}
```

[`without_item_label_truncation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_item_label_truncation)

## Adding and deleting



### `add_action_label`

`add_action_label` replaces the default Add to plus field-label wording.

```rust,standalone_crate {preview="Home and Office address cards above an Add address button."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .add_action_label("Add address"),))
}
# fn main() {}
```

[`add_action_label` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_action_label)

### `add_action_alignment`

`add_action_alignment` places the add button at `Alignment::Center` or `End` instead of `Start`.

```rust,standalone_crate {preview="Home and Office address cards with the Add to Addresses button aligned to the end."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
use halogen::schema::Alignment;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .add_action_alignment(Alignment::End),))
}
# fn main() {}
```

[`add_action_alignment` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_action_alignment)

### `add_between`

`add_between` adds insertion controls between cards. A grid or table offers insertion at the end only.

```rust,standalone_crate {preview="Home and Office address cards with an insertion button between them."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .add_between(),))
}
# fn main() {}
```

[`add_between` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.add_between)

### `min_items`

`Repeater::min_items` validates the lower count and gives an unfilled form at least that many blank items.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.min_items)

### `max_items`

`max_items` validates the upper count and prevents adding or cloning when the stored list reaches it.

```rust,standalone_crate {preview="Home and Office address cards at the two-item limit, with no add button."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .max_items(2),))
}
# fn main() {}
```

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items)

### `default_items`

`Repeater::default_items` fills an unfilled form with items using their field defaults. The initial count is raised to `min_items` when needed; Edit uses stored items. Boot rejects an initial count exceeding `max_items`:

```text
the `addresses` repeater starts with 6 items, but holds at most 5
```

[`default_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.default_items)

### `cloneable`

`cloneable` adds a copy control that inserts a duplicate immediately after the original.

```rust,standalone_crate {preview="Home and Office address cards with copy controls beside their headings."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .cloneable(),))
}
# fn main() {}
```

[`cloneable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.cloneable)

### `collapsible`

`collapsible` gives each card a collapse control and leaves the fields expanded initially.

```rust,standalone_crate {preview="Expanded Home and Office address cards with collapse controls."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .collapsible(),))
}
# fn main() {}
```

[`collapsible` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.collapsible)

### `collapsed`

`collapsed` enables collapse controls and starts with fields folded away. Validation errors open the affected item.

```rust,standalone_crate {preview="Home and Office address headings with their fields folded away."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .collapsed(),))
}
# fn main() {}
```

[`collapsed` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.collapsed)

### `without_adding`

`without_adding` removes add controls. Use `max_items` to enforce a submitted count.

```rust,standalone_crate {preview="Home and Office address cards with no add button below them."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .without_adding(),))
}
# fn main() {}
```

[`without_adding` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_adding)

### `without_deleting`

`without_deleting` removes deletion controls. Has-many saves preserve omitted related records; `min_items` enforces a submitted lower count.

```rust,standalone_crate {preview="Home and Office address cards with drag handles and no delete controls."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .without_deleting(),))
}
# fn main() {}
```

[`without_deleting` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_deleting)

### `requires_delete_confirmation`

`requires_delete_confirmation` asks the user to confirm before removing an item.

```rust,standalone_crate
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .requires_delete_confirmation(),))
}
# fn main() {}
```

[`requires_delete_confirmation` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.requires_delete_confirmation)

### `extra_item_actions`

`extra_item_actions` adds [client actions](form-actions.md#client-actions) that read the current item’s values. Declare their target fields in the item form; a target outside it stops boot.

```rust,standalone_crate {preview="Home and Office address cards with a Copy street action on each."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::action::ClientAction;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .extra_item_actions([ClientAction::copy("Copy street", Address::street)]),))
}
# fn main() {}
```

[`extra_item_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.extra_item_actions)

## Ordering

Items move by their drag handles in card, row and simple layouts. On a handle, press Space or Enter to pick up, then arrows, Home or End to move. Space or Enter drops; Escape restores the position. The panel announces movement in its language, and a drop emits one field change.

### `without_reordering`

`without_reordering` removes movement controls and retains insertion order.

```rust,standalone_crate {preview="Home and Office address cards without drag handles."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .without_reordering(),))
}
# fn main() {}
```

[`without_reordering` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_reordering)

### `reorderable_with_buttons`

`reorderable_with_buttons` adds up/down movement controls alongside drag handles.

```rust,standalone_crate {preview="Home and Office address cards with up and down movement buttons beside their drag handles."}
# use app::*;
use crate::models::Address;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::new(Customer::addresses)
        .schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label),
                TextInput::new(Address::street),
                TextInput::new(Address::city),
                TextInput::new(Address::country),
            ))
        })
        .item_label(Address::label)
        .reorderable_with_buttons(),))
}
# fn main() {}
```

[`reorderable_with_buttons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.reorderable_with_buttons)

## Limits



### `max_items_for_processing`

`Repeater::max_items_for_processing` sets a cap separate from `max_items`, defaulting to 500. Oversized submissions and stored lists loaded for display receive `413` before item validation.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items_for_processing)

### `without_max_items_for_processing`

`Repeater::without_max_items_for_processing` permits lists without a processing-count limit.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_max_items_for_processing)

## `Repeater::has_many`

`Repeater::has_many` binds each item's form to the related model:

```rust,standalone_crate {preview="An Items table of two rows, Aria Wireless Headphones at $249.00 and Pulse Sport Earbuds at $129.00, one of each, with an Add item button."}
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

The owner and child writes share a transaction. After saving the owner, Halogen updates matching related keys, creates unmatched items through the relation and deletes omitted children unless deletion is disabled. Unchanged items cause no write. Each write runs model setters, hooks and events.

Every child create, update and delete requires the related resource's policy. A missing resource prevents boot; denial returns `403` and rolls back both parent and children. These item forms reject uploads and nested has-many repeaters.

Use a has-many repeater for a small set edited with its owner. Choose a [relation manager](../resources/relation-managers.md) for a separate scoped list with search, filters, pagination or actions.

[`Repeater::has_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.has_many)

### `order_column`

`Repeater::order_column` reads and stores positions in an integer column, starting at 1, and enables reordering. Without it, items follow key order. The compiler rejects noninteger position columns.

[`order_column` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.order_column)

## Testing

Submit the item list with [`FormData`](../testing/forms.md), then assert errors using the item's indexed field path:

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
