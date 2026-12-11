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
---

`CheckboxList` shows a checkbox for each option and writes the selected values as a list.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with a checkbox list of newsletters in two columns, two of the three checked, each with its description."}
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

For example, two newsletter choices save as `["new_arrivals", "offers"]`; clearing the boxes saves an empty list. Server validation restricts submissions to the configured options. A multiple [`Select`](select.md) suits longer lists, while [`Radio`](radio.md) selects one value.

**Binds to:** list columns such as `Json<Vec<String>>` and `Json<Vec<Newsletter>>`, including nullable lists. `CheckboxList::belongs_to_many` binds to a `#[belongs_to_many]` relation.

**Compiles only on:** list columns when using `CheckboxList::new`.

<details>
<summary>Compiler rejection</summary>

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
| [`disabled_options_with`](#disabled_options_with) | `Fn(&str) -> bool` | Shows some boxes without letting anyone check them |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many boxes are checked |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps the values a request may send |
| [`columns`](#columns) | a number, or `Responsive` | Lays the boxes out in columns |
| [`grid_direction`](#grid_direction) | `GridDirection` | Fills the columns across or down |
| [`searchable`](#searchable) | | Adds a search box above the boxes |
| [`bulk_toggleable`](#bulk_toggleable) | | Adds a link that checks or unchecks every box |
| [`CheckboxList::belongs_to_many`](#checkboxlistbelongs_to_many) | a relation, a title column | A box for each record of a many-to-many relation |

Use the shared [field options](field-basics.md) for labels, access and placement.

## Options and values

### `options`

`CheckboxList::options` supplies `(value, label)` pairs in display order. Values must serialize as strings or numbers that the list's item type accepts. Invalid values, duplicates or a second options declaration stop boot:

```rust,standalone_crate {preview="A Newsletters checkbox list with two boxes, What’s new this week and Sales and coupons, both checked."}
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

`CheckboxList::enum_options` offers the list enum's variants in declaration order. Derive `HasLabel` and `HasOptions`; the former supplies labels while serde names supply stored values:

```rust,standalone_crate {preview="A Newsletters checkbox list of the enum’s three options, with New arrivals and Offers checked and Back in stock unchecked."}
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

`CheckboxList::default` sets the choices checked on Create and fills an omitted field on create requests. Without a default, the list starts empty. A list incompatible with the column stops boot:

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

`CheckboxList::default_with` computes the initial list from the panel user when the page opens. An incompatible result causes a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

### `descriptions`

`CheckboxList::descriptions` adds supporting text beneath labels. Declare the options first, then pass `(value, text)` pairs or the enum's `descriptions()` result. A value outside the options stops boot with "a description of the `newsletters` checkbox list isn't for one of its options":

```rust,standalone_crate {preview="A Newsletters checkbox list with a line of description under each of New arrivals, Offers and Back in stock."}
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

### `disabled_options_with`

`CheckboxList::disabled_options_with` leaves matching options visible but disabled. The closure receives the option value as `&str`; server validation rejects those values too:

```rust,standalone_crate {preview="A Newsletters checkbox list with New arrivals and Offers checked and the Back in stock box greyed out and disabled."}
# use app::*;
# use halogen::form::{CheckboxList, Form};
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
// Back-in-stock emails follow a customer's wishlist, which the store sets up.
CheckboxList::new(Customer::newsletters)
    .enum_options()
    .disabled_options_with(|newsletter: &str| newsletter == "back_in_stock")
#     ,))
# }
# fn main() {}
```

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.disabled_options_with)

## Counting

### `min_items`

`CheckboxList::min_items` requires a minimum count when the list contains a selection. Pair it with `required()` to reject an empty list.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### `max_items`

`CheckboxList::max_items` caps the checked count in server validation. When the count is reached, unchecked boxes are disabled until a choice is cleared:

```rust,standalone_crate {preview="A Newsletters checkbox list with New arrivals and Offers checked and Back in stock greyed out, since two is the most it takes."}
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

`CheckboxList::max_items_for_processing` caps values before request processing. The default is 500. An oversized submission returns `422` with a field error before items are read. This limit applies independently of `max_items`.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### `without_max_items_for_processing`

`CheckboxList::without_max_items_for_processing` removes the request-processing cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

### `columns`

`CheckboxList::columns` accepts a numeric count or `Responsive` steps. Numeric counts fit as many 14 rem columns as the container permits. Explicit steps set the count at each container threshold:

```rust,standalone_crate {preview="A Newsletters checkbox list laid out in three columns, with New arrivals and Offers checked and Back in stock unchecked."}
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

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.columns)

[Lay out a form](../layouts/compose.md) explains how container widths determine layout.

### `grid_direction`

`CheckboxList::grid_direction` uses `GridDirection::Row` to fill across rows, or `GridDirection::Column` to fill down columns.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### `searchable`

`CheckboxList::searchable` places a search input above the list. It filters loaded option labels in the browser without a server request.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### `bulk_toggleable`

`CheckboxList::bulk_toggleable` offers a control to check or clear available choices. With a search active, it affects matching enabled choices. The control is omitted when `max_items` sets a selection limit.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## CheckboxList::belongs_to_many

`CheckboxList::belongs_to_many` displays related records as options and synchronizes the checked keys in the save transaction:

```rust,standalone_crate {preview="A Tags checkbox list in three columns under a search box, with Wireless, Noise cancelling, Bestseller and Travel checked for the headphones."}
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

The list offers the first 50 tags in name order that the related resource allows the user to view. Saving follows [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many): additions must be offered records, duplicate keys count once and the 500-value processing cap applies.

The server supplies relationship options. Calling `options`, `descriptions` or `disabled_options_with` on this constructor stops boot. Use a relationship select when users need to search beyond the first 50 records.

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Testing

Submit typed choices through `FormData`, then read the customer to verify the list. [Test forms](../testing/forms.md) explains the helpers:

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
