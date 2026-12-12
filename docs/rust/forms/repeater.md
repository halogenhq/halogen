---
title: Repeater
description: Repeater edits a typed list by repeating the same item form, over a JSON column or a has-many relation.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - resources/relation-managers
  - testing/forms
prerequisites:
  - forms/form-state
filament: Repeater
---

`Repeater` edits a typed list by repeating the same item form.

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

**Binds to:** `Json<Vec<T>>` or nullable equivalents where `T` derives `Input`, `Serialize` and `Deserialize`. The [has-many constructor](#repeaterhas_many) binds to a `#[has_many]` relation and repeats its related records.

**Compiles only on:** typed item lists with fields from the correct item type. JSON items submit objects and report indexed errors such as `addresses.1.city`. Omitted input members need serde defaults because only writable declared fields are decoded.

<details>
<summary>Compiler rejection</summary>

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

</details>

<details>
<summary>Compiler rejection</summary>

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Item fields](#schema) | `schema` | `FnOnce(Form<T>) -> Form<T>` | Build each item’s typed form from an empty one-column `Form<T>`. |
| [Table rows](#table) | `table` | `TableColumn`s | Draw each item as a row and supply one `TableColumn` for each form component. |
| [Item columns](#grid) | `grid` | columns | Arrange item cards beside one another using fixed or responsive columns. |
| [Single-field items](#simple) | `simple` | one field | Display one field per item without a card or heading. |
| [Reduced spacing](#compact) | `compact` | — | Reduce space inside item cards or table cells. |
| [Item heading value](#item_label) | `item_label` | a column of `T` | Use a typed item column’s current value as its card heading. |
| [Item positions](#item_numbers) | `item_numbers` | — | Prefix labelled headings with their one-based position. |
| [Wrapped item headings](#without_item_label_truncation) | `without_item_label_truncation` | — | Allow long item headings to wrap instead of truncating them on one line. |
| [Add-button label](#add_action_label) | `add_action_label` | `impl Into<String>` | Replace the text on the list’s add button with the supplied label. |
| [Add-button position](#add_action_alignment) | `add_action_alignment` | `Alignment` | Place the add button at `Alignment::Start`, `Center` or `End`. |
| [Insertion between items](#add_between) | `add_between` | — | Offer insertion between adjacent items, as well as at the end. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require at least the configured item count when a value is supplied. |
| [Maximum count](#max_items) | `max_items` | `u32` | Reject a list above the configured count and stop the control offering further items once it reaches that count. |
| [Initial item count](#default_items) | `default_items` | `u32` | Initialize an unfilled form with the item defaults at this count, raised to `min_items` if needed. |
| [Copying items](#cloneable) | `cloneable` | — | Add a copy control that inserts a duplicate immediately after its source. |
| [Folding items](#collapsible) | `collapsible` | — | Offer controls to fold expanded items to their headings. |
| [Initially folded items](#collapsed) | `collapsed` | — | Enable folding and start with item fields hidden. |
| [Insertion controls](#without_adding) | `without_adding` | — | Remove controls that add items. |
| [Removal controls](#without_deleting) | `without_deleting` | — | Remove deletion controls, and keep the related records a has-many save leaves out. |
| [Confirmation before removal](#requires_delete_confirmation) | `requires_delete_confirmation` | — | Ask the user to confirm before removing an item from the form. |
| [Actions on item values](#extra_item_actions) | `extra_item_actions` | `ClientAction<T>`s | Add `ClientAction<T>` controls that operate on the current item. |
| [Fixed insertion order](#without_reordering) | `without_reordering` | — | Remove movement controls and retain insertion order. |
| [Movement buttons](#reorderable_with_buttons) | `reorderable_with_buttons` | — | Add up and down buttons alongside the drag handles, providing another way to change list order. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Cap the number of values processed independently of the user-facing count rule. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | — | Remove the processing-count cap. |
| [Persistent item positions](#order_column) | `order_column` | an integer column | Use a typed integer column of the related model to store one-based positions. |
| [Hooks on related records](#hooks-on-related-records) | `after_create` | `async Fn(&N, &U) -> laravel::Result<()>` | Run after the save creates a related record from an item. |
| [Hooks on related records](#hooks-on-related-records) | `after_save` | `async Fn(&N, &U) -> laravel::Result<()>` | Run after the save updates a related record from the item that carries its key. |
| [Hooks on related records](#hooks-on-related-records) | `before_delete` | `async Fn(&N, &U) -> laravel::Result<()>` | Run before the save deletes a related record that it leaves out. |
| [Hooks on related records](#hooks-on-related-records) | `after_delete` | `async Fn(&N, &U) -> laravel::Result<()>` | Run after the save deletes a related record, with the record as it was. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Items

Each JSON item has its own expression context and dependent-option parents. A file field in an item uploads under the item field's path, the list's name and the field's, and accepts only a token issued for that path or a file that the field held in one of the record's items. Relationship choices use the related resource. A [live field](live-fields.md#fill-an-items-fields) of an item reads and sets that item’s own fields, at paths such as `addresses.1.city`. Field abilities still apply. Because a JSON list is replaced as a whole, denying visibility or editing on any item field makes the whole list read-only. Has-many items update only the fields the user may change. Use serde defaults for members an item form can omit.

Item forms reject `unique`, form actions, selects with option forms and a wizard step’s `after_validation`, each of which needs a form’s own state, and the panel fails to boot with one. A has-many repeater goes in a form’s own fields or in [the items of another has-many repeater](#lists-inside-related-record-items), never in the items of a JSON list, whose items aren't records.

`distinct()` checks a field across the items of its list: a later item that holds an earlier item’s value gets “The … field has a duplicate value.” under its own path, and `false`, `null` and blank text don't count. Only a list checks it, so a form’s own field that is `distinct()` fails the boot with ``` `primary` is `distinct()`, which only a list checks across its items: a field outside any repeater or builder holds one value, so drop the setter, or use `unique` for a column ```.

### Item fields [#schema]

`Repeater::schema` builds a `Form<T>` for each item. Nested JSON lists and layout components are supported. Server validation runs each child’s rules at its indexed path. A unique rule belongs to a model column and is rejected in item forms.

```text
the `label` field of the `addresses` repeater's items can't be `unique`, which only a model's column can be
```

[`Repeater::schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.schema)

## Layout

Choose the arrangement for the space the field occupies. Responsive values follow container width.

### Table rows [#table]

Draw each item as a row and supply one `TableColumn` for each form component. Mismatched counts stop boot; headers replace visible field labels while preserving accessible names.

```text
the `addresses` repeater's table has 3 columns for the 6 components of its items
```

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

### Item columns [#grid]

Arrange item cards beside one another using fixed or responsive columns. Numeric columns retain a 14 rem minimum.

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

### Single-field items [#simple]

Display one field per item without a card or heading. Stored items remain objects of the input struct rather than scalar values.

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

### Reduced spacing [#compact]

Reduce space inside item cards or table cells.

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

### Item heading value [#item_label]

Use a typed item column’s current value as its card heading.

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

### Item positions [#item_numbers]

Prefix labelled headings with their one-based position.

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

### Wrapped item headings [#without_item_label_truncation]

Allow long item headings to wrap instead of truncating them on one line.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Insertion, cloning and removal operate on unsaved items. Server count rules independently validate what a request submits.

### Add-button label [#add_action_label]

Replace the text on the list’s add button with the supplied label.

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

### Add-button position [#add_action_alignment]

Place the add button at `Alignment::Start`, `Center` or `End`. It starts at Start.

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

### Insertion between items [#add_between]

Offer insertion between adjacent items, as well as at the end. Repeater grids and tables keep insertion at the end.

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

### Minimum count [#min_items]

`Repeater::min_items` sets a server count rule and supplies at least that many blank items when a form has no value. A minimum above `max_items` stops boot.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.min_items)

### Maximum count [#max_items]

Reject a list above the configured count and stop the control offering further items once it reaches that count.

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

### Initial item count [#default_items]

Initialize an unfilled form with the item defaults at this count, raised to `min_items` if needed. Edit uses stored items. Exceeding `max_items` stops boot.

```text
the `addresses` repeater starts with 6 items, but holds at most 5
```

[`default_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.default_items)

### Copying items [#cloneable]

Add a copy control that inserts a duplicate immediately after its source.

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

### Folding items [#collapsible]

Offer controls to fold expanded items to their headings.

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

### Initially folded items [#collapsed]

Enable folding and start with item fields hidden. Validation errors open the affected item.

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

### Insertion controls [#without_adding]

Remove controls that add items. Use a maximum-count rule to constrain submitted values independently.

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

### Removal controls [#without_deleting]

`Repeater::without_deleting` removes deletion controls. A has-many save also keeps the related records that the submitted list leaves out, with their files and the records of their own lists. Count rules remain independent.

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

### Confirmation before removal [#requires_delete_confirmation]

Ask the user to confirm before removing an item from the form.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Actions on item values [#extra_item_actions]

Add `ClientAction<T>` controls that operate on the current item. A target absent from its form stops boot.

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

Drag handles support Space or Enter to pick up, arrows or Home and End to move, and Space or Enter to drop. Escape restores the original position. Movement is announced and emits one field change after a drop.

### Fixed insertion order [#without_reordering]

Remove movement controls and retain insertion order.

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

### Movement buttons [#reorderable_with_buttons]

Add up and down buttons alongside the drag handles, providing another way to change list order.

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

A processing cap bounds stored lists during display as well as submitted lists during save. The default is 500 items. Each list has its own cap, a list inside an item included, and a request whose list holds more returns `413` before any item is read. The cap is separate from the user-facing `max_items` rule.

### Processing limit [#max_items_for_processing]

`Repeater::max_items_for_processing` changes the cap from its default of 500 items for stored and submitted lists. Exceeding it returns `413` before child fields are processed. The edit page of a has-many repeater reads at most one record past the cap, so a relation that holds more is the same `413`.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

Remove the processing-count cap. Set a finite cap when requests must bound their per-item work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.without_max_items_for_processing)

## Related-record items [#repeaterhas_many]

`Repeater::has_many` loads a typed `#[has_many]` relation into forms of its related model, and the resource's save writes them in its transaction, after the record. Submitted keys match only this parent’s related records. The first item carrying a matching key updates that record, and an item that changes nothing writes nothing. Unmatched items, including clones, create records through the relation, which sets the foreign key. Omitted existing records are deleted unless the repeater is `without_deleting()`.

The related model's resource authorizes each write with its policy: `create` once per save, and `update` or `delete` for each record. The panel fails to boot when the related model has no resource. A denied write, a failed hook or any other error rolls back the record and every related record written before it. The related model's setters run its hooks and events, and the record's `RecordUpdated` event carries one `FieldChange` for the field.

The items take files and lists of related records of their own. They reject the same settings as other item forms, and a live field of an item reads and sets that item’s own fields. Use a [relation manager](../resources/relation-managers.md) when the related records are many, need their own table, scope or actions, or are written one at a time.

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

A save whose related records changed since the page opened is a conflict: the version token covers the edit record's items, and the save locks the related records before it pairs the items with them.

[`Repeater::has_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.has_many)

### Persistent item positions [#order_column]

Use a typed integer column of the related model to store one-based positions. Edit loads in that order and save writes changed positions. Without an order column, the edit page lists the records by key and the items can't be reordered. A column that isn't an `i16`, `i32` or `i64` fails to compile.

[`order_column` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.order_column)

### Lists inside related-record items

An item's form may hold a has-many repeater over its own model's relation. The save writes depth first: each item's record, then the records of the lists in that item, before the next item. Each list pairs its items with the records of its own parent record, under the related model's own policy, so a key from another parent's list creates a record instead of moving one.

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{DateTimePicker, Form, Repeater, Select, TextInput};

use crate::models::{Customer, Order, OrderItem, Product};

fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Repeater::has_many(Customer::orders).schema(|order: Form<Order>| {
        order.columns(2).components((
            TextInput::new(Order::number).required().max_length(20),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
            Repeater::has_many(Order::items)
                .schema(|item: Form<OrderItem>| {
                    item.components((
                        Select::relationship(OrderItem::product_id, Product::name).required(),
                        TextInput::new(OrderItem::quantity).required().min_value(1),
                        TextInput::new(OrderItem::unit_price).required().min_value(0.0),
                    ))
                })
                .column_span_full(),
        ))
    }),))
}
# fn main() {}
```

Errors keep each item's path, such as `orders.1.items.0.quantity`, and the processing cap applies to each inner list. Deleting an item deletes its record's inner records first, each under the inner list's policy and hooks. An inner list that is `without_deleting()` keeps its records, so deleting an item whose record still holds some fails the save with a `403`: ``The record can't be deleted: the `orders.items` repeater keeps the related records it holds.`` A has-many repeater in the items of a JSON list or a builder's blocks fails the boot, since those items aren't records.

### Files in related-record items

A file field in an item uploads under the item field's path, such as `products.manual`, and stores the file's path in the related record's column. An item submits a token uploaded for that path or a path that the field held in one of the record's related records, and any other value is the item field's `422`.

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use halogen::form::{FileUpload, Form, Repeater, TextInput};

use crate::models::{Category, Product};

fn form(form: Form<Category>) -> Form<Category> {
    form.components((Repeater::has_many(Category::products)
        .schema(|product: Form<Product>| {
            product.components((
                TextInput::new(Product::name).required().max_length(255),
                FileUpload::new(Product::manual).accepted_file_types(["application/pdf"]),
            ))
        })
        .label("Manuals")
        .without_adding()
        .without_deleting(),))
}
# fn main() {}
```

After the save commits, the disk drops a file that a deleted record held or that an item replaced, and a failed save deletes the uploads it stored. A record that the save keeps without writing its field, because no item carries it under `without_deleting()` or its item leaves the field out, keeps its file.

### Hooks on related records

`after_create`, `after_save`, `before_delete` and `after_delete` run an async closure over the related record and the panel's user, inside the save's transaction. `after_create` runs once the record exists and before its own lists are written, `after_save` after an update that changed something, `before_delete` once the policy allows the delete, and `after_delete` with the record as it was. An error from a hook rolls back the whole save and answers with its status.

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, Repeater, Select, TextInput};

use crate::models::{Order, OrderItem, Product, User};

fn form(form: Form<Order>) -> Form<Order> {
    form.components((Repeater::has_many(Order::items)
        .schema(|item: Form<OrderItem>| {
            item.components((
                Select::relationship(OrderItem::product_id, Product::name).required(),
                TextInput::new(OrderItem::quantity).required().min_value(1),
                TextInput::new(OrderItem::unit_price).required().min_value(0.0),
            ))
        })
        .after_create(async |item: &OrderItem, _user: &User| {
            restock(item.product_id, -item.quantity).await
        })
        .after_delete(async |item: &OrderItem, _user: &User| {
            restock(item.product_id, item.quantity).await
        }),))
}

async fn restock(product_id: i64, quantity: i32) -> laravel::Result<()> {
    match Product::find(product_id).await? {
        Some(mut product) => {
            let stock = product.stock + quantity;
            product.update().stock(stock).await
        }
        None => Ok(()),
    }
}
# fn main() {}
```

A hook over another model than the relation's fails to compile with `E0631`, a type mismatch in its arguments. A hook whose user isn't the panel's fails the boot, naming the repeater, the setter and both types. The related model's own hooks and events run for every write too, so keep a hook to what this form's saves alone need.

[`after_create` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Repeater.html#method.after_create)

### Records of a join table

A `#[belongs_to_many]` relation's join rows aren't items: a repeater writes no join row. When the join table has its own key and model, declare a `#[has_many]` relation to that model and repeat it with `Repeater::has_many`, choosing the other side with a `Select::relationship` and editing the join row's own columns beside it. Its records then follow every rule of this section. A join table without a key of its own is a [relation manager's](../resources/relation-managers.md) to attach and detach.

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- How-to: [Manage related records](../resources/relation-managers.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test forms](../testing/forms.md)
