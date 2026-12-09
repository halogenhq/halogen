---
title: CheckboxList
description: A field that shows every option as a checkbox and writes the checked ones as a list, or links the records of a many-to-many relation.
type: reference
related:
  - forms/select
  - forms/relationship-select
  - forms/toggle-buttons
  - forms/field-basics
  - testing/forms
prerequisites:
  - forms
filament: CheckboxList
preview: A customer's form with a checkbox list of newsletters in two columns, two of the three checked, each with its description.
---

`CheckboxList` is a field that shows every option as a checkbox and writes the checked ones as a list.

![A customer's newsletters as three checkboxes in two columns, each with a line of description under its label, and a "Select all" link above them](/previews/forms/checkbox-list.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{CheckboxList, Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::HasDescription;

use crate::models::{Customer, CustomerPolicy, Newsletter};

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
            CheckboxList::new(Customer::newsletters)
                .enum_options()
                .descriptions(Newsletter::descriptions())
                .columns(2)
                .bulk_toggleable(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

The list writes the checked values as the column's list: `["new_arrivals", "offers"]` for two newsletters. It allows only its options' values, and an empty list when nothing is checked. Unlike a multiple [`Select`](select.md), it shows every option at once, so it suits a handful of them.

**Binds to:** a list column, such as `Json<Vec<String>>` or `Json<Vec<Newsletter>>`, or an `Option` of one; with `CheckboxList::belongs_to_many`, a `#[belongs_to_many]` relation.

**Compiles only on a list column:**

<details>
<summary><code>CheckboxList::new</code> on a column that holds one value</summary>

```text
error[E0277]: a list modifier can't take a column of type `String`
   --> src/admin/resources/customers.rs:6:9
    |
  6 |         CheckboxList::new(Customer::country),
    |         ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ this column isn't a list
    |
    = help: the trait `halogen::form::List` is not implemented for `String`
    = note: `Select::multiple`, `CheckboxList::new`, `FileUpload::reorderable`, `TextColumn::list`, `ImageColumn::stacked` and `count_gt` take a list column, such as `Json<Vec<String>>`; drop them to show one value
```

</details>

For one value among a few options, write a [`Radio`](radio.md).

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Offers every variant of the list's enum |
| [`default`](#default), [`default_with`](#default_with) | values, or `Fn(&User) -> values` | The boxes a create form starts with checked |
| [`descriptions`](#descriptions) | `(value, text)` pairs | A line of text under an option's label |
| [`disable_option_when`](#disable_option_when) | `Fn(&str) -> bool` | Shows some boxes without letting anyone check them |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many boxes are checked |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps the values a request may send |
| [`columns`](#columns) | a number, or `Responsive` | Lays the boxes out in columns |
| [`grid_direction`](#grid_direction) | `GridDirection` | Fills the columns across or down |
| [`searchable`](#searchable) | | Adds a search box above the boxes |
| [`bulk_toggleable`](#bulk_toggleable) | | Adds a link that checks or unchecks every box |
| [`CheckboxList::belongs_to_many`](#checkboxlistbelongs_to_many) | a relation, a title column | A box for each record of a many-to-many relation |

`CheckboxList` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`.

## Options and values

### `options`

Sets the options as `(value, label)` pairs, in the order shown. A value serializes to a string or a number that the list's items take.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
CheckboxList::new(Customer::newsletters).options([
    (Newsletter::NewArrivals, "What's new this week"),
    (Newsletter::Offers, "Sales and coupons"),
])
#     ,))
# }
# fn main() {}
```

A value the list's items can't hold, or two options with one value, stop the panel's boot with a message that names the list.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.options)

### `enum_options`

Offers every variant of the items' enum, in declaration order, labelled by its `HasLabel`. The enum derives `halogen::HasLabel` and `halogen::HasOptions`, and the list writes each variant's serde name.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
CheckboxList::new(Customer::newsletters).enum_options()
#     ,))
# }
# fn main() {}
```

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.enum_options)

### `default`

The boxes a create page starts with checked, which a create also writes when its input leaves the field out.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .default([Newsletter::NewArrivals, Newsletter::BackInStock])
#     ,))
# }
# fn main() {}
```

A default the list can't hold stops the panel's boot. Without a default, the list starts empty.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default)

### `default_with`

Works the checked boxes out when the create page opens, from the user who opens it. The closure takes the panel's user type and returns the values. A value that the list can't hold is a server error when the page opens.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

### `descriptions`

Sets a line of text under the labels of some options, as `(value, text)` pairs, most often an enum's `descriptions()` from `#[derive(halogen::HasDescription)]`. Set the options first: a pair whose value isn't among them stops the panel's boot with "a description of the `newsletters` checkbox list isn't for one of its options".

```rust,standalone_crate
# use app::*;
# use halogen::HasDescription;
# use halogen::form::{CheckboxList, Form};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .descriptions(Newsletter::descriptions())
#     ,))
# }
# fn main() {}
```

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.descriptions)

### `disable_option_when`

Shows the boxes for which the closure holds without letting anyone check them, and the server refuses a write that checks one. The closure gets each option's value as text.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
// Back-in-stock emails follow a customer's wishlist, which the store sets up.
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .disable_option_when(|newsletter: &str| newsletter == "back_in_stock")
#     ,))
# }
# fn main() {}
```

[`disable_option_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.disable_option_when)

## Counting

### `min_items`

Requires at least this many checked boxes once any is checked, through the `min_items` rule. Add `required()` to refuse an empty list as well.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### `max_items`

Allows at most this many checked boxes, through the `max_items` rule. Once the user has checked that many, the remaining boxes can't be checked until one is unchecked.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
CheckboxList::new(Customer::newsletters).enum_options().max_items(2)
#     ,))
# }
# fn main() {}
```

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items)

### `max_items_for_processing`

A request that sends a checkbox list more than 500 values is a `422` on the field before the server reads one. `max_items_for_processing(n)` moves that cap; it is separate from `max_items`, which validates the choice.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes that cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

### `columns`

Lays the boxes out in columns, filled row by row. A number keeps each column at least 14 rem wide, so the field's container shows as many of them as fit and a narrow container shows one. `Responsive` sets the count by container size.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, ContainerSize, Form, Responsive};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .columns(Responsive::new(1).at(ContainerSize::Md, 3))
#     ,))
# }
# fn main() {}
```

[Lay out a form](layout.md) explains container sizes.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.columns)

### `grid_direction`

Fills the columns down each column in turn with `GridDirection::Column`, which keeps an alphabetical list reading downwards. `GridDirection::Row`, across, is the default.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### `searchable`

Adds a search box above the boxes, which keeps those whose label holds what the user types. The search runs in the browser, over the options the page holds.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### `bulk_toggleable`

Adds a link above the boxes that checks every box, or unchecks them all once they are checked.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## CheckboxList::belongs_to_many

Shows a box for each record of a `#[belongs_to_many]` relation, labelled by a column of the related model. The save links the record to the checked ones with the relation's `sync`, inside the save's transaction.

```rust,standalone_crate
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::{Product, Tag};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
CheckboxList::belongs_to_many(Product::tags, Tag::name)
    .columns(3)
    .searchable()
#     ,))
# }
# fn main() {}
```

The list shows the first 50 tags by name that `TagResource` lets the user see, and saves as [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many) does: each added tag must be one the list offers, repeated keys count once, and the 500-value cap holds. Its options come from the server, so `options`, `descriptions` and `disable_option_when` stop the panel's boot on a relationship's list. For more than 50 records, use the relationship select, which searches on the server.

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Testing

Send the checked values with `FormData` and read the record back. [Test forms](../testing/forms.md) covers the helpers.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, Newsletter, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn customers_choose_their_newsletters(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let input = FormData::new()
        .set(Customer::name, "Ada Lovelace")
        .set(Customer::email, "ada@example.com")
        .set(Customer::country, "United Kingdom")
        .set(Customer::newsletters, Some(Json(vec![Newsletter::Offers])));

    app.halogen()
        .store::<CustomerResource>(input)
        .acting_as(&staff)
        .await
        .assert_redirect_contains("/edit");
    let customer = Customer::first_where(Customer::email.eq("ada@example.com"))
        .await?
        .expect("the customer is created");
    assert_eq!(customer.newsletters, Some(Json(vec![Newsletter::Offers])));
    Ok(())
}
```

## See also

- Reference: [`Select`](select.md), whose `multiple()` suits a long list
- Reference: [Relationship selects](relationship-select.md)
- Reference: [`ToggleButtons`](toggle-buttons.md), for options as buttons
- Testing: [Test forms](../testing/forms.md)
- [`CheckboxList` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html)
