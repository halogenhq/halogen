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

`CheckboxList` displays options as checkboxes and stores the selected values as a list.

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

Selecting two newsletters saves a list such as `["new_arrivals", "offers"]`. Clearing every box saves an empty list. The server accepts only configured options. For a long list, consider a multiple [`Select`](select.md); for one choice, use [`Radio`](radio.md).

**Binds to:** list columns such as `Json<Vec<String>>` or `Json<Vec<Newsletter>>`, including nullable lists. The relationship constructor binds to a `#[belongs_to_many]` relation.

**Compiles only on:** list columns for `CheckboxList::new`.

<details>
<summary>A checkbox list bound to a scalar column</summary>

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

`CheckboxList` also takes every [field option](field-basics.md).

## Options and values

### `options`

Provides `(value, label)` pairs in display order. Values serialize as strings or numbers compatible with the list's item type. Invalid or repeated values stop boot.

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

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.options)

### `enum_options`

Lists the item enum's variants in declaration order. Derive `HasLabel` and `HasOptions`; labels come from `HasLabel`, while saved values use serde names.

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

Checks these options on create and supplies the list if a create request omits the field. The implicit default is empty. An incompatible default stops boot.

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

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default)

### `default_with`

Computes the create list from the panel user when the page opens. An incompatible result causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

### `descriptions`

Adds text beneath option labels from `(value, text)` pairs or an enum's `descriptions()`. Declare options first. An unknown value stops boot with "a description of the `newsletters` checkbox list isn't for one of its options".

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

Leaves matching boxes visible but unavailable. The closure receives option values as text. The server also rejects these values.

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

Requires a minimum selection when the list is nonempty. Add `required()` if an empty list must fail too.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### `max_items`

Caps the selection in server validation. At the limit, the browser disables unchecked boxes until the user clears a selection.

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

Sets the request-processing cap, which defaults to 500 values. An oversized request gets a field error with `422` before its items are processed. This cap is separate from the selection rule `max_items`.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes the processing cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

### `columns`

Arranges choices in columns. Numeric counts allow only as many 14 rem columns as fit; `Responsive` chooses counts at container sizes.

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

[Lay out a form](layout.md) explains container sizing.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.columns)

### `grid_direction`

Uses `GridDirection::Row` to fill across, or `GridDirection::Column` to fill down, such as for an alphabetical list.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### `searchable`

Adds a label search above the boxes. Filtering runs in the browser over the loaded options.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### `bulk_toggleable`

Adds a control to select or clear the available choices together.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## CheckboxList::belongs_to_many

Builds options from related records and synchronizes their keys within the save transaction:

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

The options are the first 50 tags, sorted by name, that the related resource permits the user to view. The save follows [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many): additions must be offered records, repeated keys count once, and the 500-value cap applies.

Relationship options come from the server. Calling `options`, `descriptions` or `disable_option_when` on this constructor stops boot. Use a relationship select to search beyond 50 records.

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Testing

Send selected values with `FormData` and reload the customer. [Test forms](../testing/forms.md) describes the request helpers.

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
