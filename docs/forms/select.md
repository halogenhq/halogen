---
title: Select
description: Choose one or several values from static options, enum variants, grouped choices or server search results.
type: reference
related:
  - forms/relationship-select
  - forms/radio
  - forms/checkbox-list
  - forms/dependent-options
  - testing/forms
prerequisites:
  - forms
filament: Select
roadmap: [P28]
---

`Select` offers labelled choices and stores the value of each selected option.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with a searchable country select on United States and a multiple select of newsletters with two chosen."}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{HasDescription, HasOptions};

use crate::models::{Customer, CustomerPolicy, Newsletter};

/// The countries the shop ships to.
const COUNTRIES: [&str; 5] =
    ["Canada", "France", "Germany", "United Kingdom", "United States"];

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
            Select::new(Customer::country)
                .options(COUNTRIES.map(|country| (country, country)))
                .searchable()
                .required(),
            Select::new(Customer::newsletters)
                .options(Newsletter::options())
                .descriptions(Newsletter::descriptions())
                .multiple(),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

Labels come from the column unless overridden. Server validation accepts the configured values and stores those values rather than their labels.

**Binds to:** writable scalar columns, nullable scalars and lists such as `Json<Vec<String>>` or `Json<Vec<Newsletter>>`. For related records, use a [relationship select](relationship-select.md).

**Compiles only on:** list columns for `multiple`, count rules and `reorderable`; boolean columns for `boolean`; and types implementing `HasOptions` for `enum_options`.

<details>
<summary>Multiple selection on a scalar column</summary>

```text
error[E0277]: a list modifier can't take a column of type `String`
   --> src/admin/resources/customers.rs:6:40
    |
  6 |         Select::new(Customer::country).multiple(),
    |                                        ^^^^^^^^ this column isn't a list
    |
    = help: the trait `halogen::form::List` is not implemented for `String`
    = note: `Select::multiple`, `CheckboxList::new`, `FileUpload::reorderable`, `TextColumn::list`, `ImageColumn::stacked` and `count_gt` take a list column, such as `Json<Vec<String>>`; drop them to show one value
```

</details>

Boot rejects option values incompatible with the column. Giving the numeric discount column `"ten"` produces "the option `ten` of the `discount` select isn't a value of its column".

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Offers every variant of the column's enum |
| [`option_groups`](#option_groups) | `(heading, options)` pairs | Files the options under headings |
| [`boolean`](#boolean) | | Offers **Yes** and **No** on a `bool` column |
| [`options_using`](#options_using) | another field, `Fn(value) -> Future` | Loads the options for another field's value |
| [`search_results_using`](#search_results_using) | `Fn(String) -> Future` | Finds options on the server as the user types |
| [`option_label_using`](#option_label_using) | `Fn(value) -> Future` | Labels a value that no loaded option holds |
| [`default`](#default), [`default_using`](#default_using) | a value, or `Fn(&User) -> value` | The option a create form starts with |
| [`multiple`](#multiple) | | Picks several options |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many options are chosen |
| [`reorderable`](#reorderable) | | Lets the user order the chosen options |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps the values a request may send |
| [`disable_options_when_selected_in_sibling_repeater_items`](#disable_options_when_selected_in_sibling_repeater_items) | | Keeps one option to one item of a list |
| [`searchable`](#searchable) | | Filters the options as the user types |
| [`search_debounce`](#search_debounce) | `Duration` | Waits for a pause in the typing before a search |
| [`descriptions`](#descriptions) | `(value, text)` pairs | A line of text under an option's label |
| [`icons`](#icons) | `(value, Icon)` pairs | An icon before an option's label |
| [`disable_option_using`](#disable_option_using) | `Fn(&str) -> bool` | Shows some options without letting the user pick them |
| [`loading_message`](#loading_message), [`searching_message`](#searching_message), [`no_search_results_message`](#no_search_results_message), [`no_options_message`](#no_options_message), [`search_prompt`](#search_prompt) | `impl Into<String>` | Replaces the panel's words in the list |
| [`without_selectable_placeholder`](#without_selectable_placeholder) | | Keeps the user from going back to no choice |
| [`position`](#position) | `SelectPosition` | Fixes the side the list opens on |
| [`without_option_label_wrapping`](#without_option_label_wrapping) | | Cuts long labels short on one line |
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Text outside the select |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon outside the select |

Configure labels, access and shared rules through [field options](field-basics.md) and [validation](validation.md).

## Options and values



### `options`

`options` accepts `(value, label)` pairs in display order. Values must serialize to the column’s scalar type, or its item type for a list. Include the stored value among the choices. Duplicate or incompatible values and repeated option sources stop boot with an error naming the field.

```rust,standalone_crate {preview="A Status select showing With the carrier for the shipped order."}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Being packed"),
    (OrderStatus::Shipped, "With the carrier"),
])
#     ,))
# }
# fn main() {}
```

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options)

### `enum_options`

`Select::enum_options` uses declaration order and requires `HasLabel` and `HasOptions`. Labels come from `#[label]` or sentence-case variant names; stored values follow serde names.

```rust,standalone_crate {preview="A Status select showing Shipped, the label the order status enum gives order 10263."}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::new(Order::status).enum_options()
#     ,))
# }
# fn main() {}
```

The call is equivalent to `options(Enum::options())`. Pass your own pairs to give this form different labels.

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### `option_groups`

`Select::option_groups` puts option pairs beneath group headings. Ungrouped options precede the groups, and every value must be unique across them.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::country).option_groups([
    ("North America", vec![("Canada", "Canada"), ("United States", "United States")]),
    ("Europe", vec![("France", "France"), ("Germany", "Germany")]),
])
#     ,))
# }
# fn main() {}
```

[`option_groups` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_groups)

### `boolean`

`Select::boolean` displays **Yes** and **No** and submits JSON booleans. The request's [language](../panels/languages.md) resolves `values.true` and `values.false`. Pass explicit boolean pairs to use other labels.

```rust,standalone_crate {preview="A Featured select showing Yes for the Aria Wireless Headphones."}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Product};
# fn form(form: Form<Product>) -> Form<Product> {
#     form.components((
Select::new(Product::featured).boolean()
#     ,))
# }
# fn main() {}
```

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.boolean)

### `options_using`

`Select::options_using` loads choices asynchronously from one parent column or a tuple of up to four parents. Empty parents yield no choices. Changing a parent reloads the list and clears invalid selections; saving checks the choices against the submitted parents. [Make options follow other fields](dependent-options.md) explains the setup.

[`options_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_using)

### `search_results_using`

`Select::search_results_using` sends search text to a server closure that returns option pairs. It enables [`searchable`](#searchable) without loading the full list into the page.

```rust,ignore
/// Every country of ISO 3166, by name.
const COUNTRIES: [&str; 249] =
    ["Afghanistan", "Åland Islands", "Albania", /* … */ "Zimbabwe"];

/// The first 50 countries whose name holds `search`.
async fn countries_matching(
    search: String,
) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    let search = search.to_lowercase();
    Ok(COUNTRIES
        .into_iter()
        .filter(|country| country.to_lowercase().contains(&search))
        .take(50)
        .map(|country| (country, country))
        .collect())
}

Select::new(Order::shipping_country).search_results_using(countries_matching)
```

Pair the search closure with `option_label_using` so submitted values can be checked independently of search results.

[`search_results_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_using)

### `option_label_using`

`Select::option_label_using` looks up a selected value's label, including stored selections absent from loaded results. Returning `None` marks the value invalid.

```rust,ignore
Select::new(Order::shipping_country)
    .search_results_using(countries_matching)
    .option_label_using(|country: String| async move {
        Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
    })
```

[`option_label_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_using)

### `default`

`Select::default` sets the Create selection and supplies an omitted create value for a writable field. List columns take a list default. Boot rejects incompatible defaults.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::newsletters)
    .enum_options()
    .multiple()
    .default([Newsletter::NewArrivals])
#     ,))
# }
# fn main() {}
```

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default)

### `default_using`

`Select::default_using` calculates the Create selection from the user opening the page. An incompatible return value causes a server error.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order, OrderStatus, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// Admins enter the orders that a customer pays by invoice, already paid.
Select::new(Order::status)
    .enum_options()
    .default_using(|user: &User| match user.is_admin() {
        true => OrderStatus::Processing,
        false => OrderStatus::Pending,
    })
#     ,))
# }
# fn main() {}
```

[`default_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default_using)

## Several values



### `multiple`

`Select::multiple` makes the list-valued intent explicit. A list column already displays and writes multiple selections.

```rust,standalone_crate {preview="A Newsletters select holding New arrivals and Offers."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Select::new(Customer::newsletters).enum_options().multiple(),))
}
# fn main() {}
```

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.multiple)

### `min_items`

`Select::min_items` requires a minimum selection count. Add `required` if an empty list must fail too.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### `max_items`

`Select::max_items` validates the upper count on the server and stops the browser offering additional choices at that count.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::newsletters).enum_options().min_items(1).max_items(2)
#     ,))
# }
# fn main() {}
```

[`max_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items)

### `reorderable`

`Select::reorderable` adds up/down controls and saves list order. It requires a list column. [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many) has no ordering controls because the join table carries no order.

```rust,standalone_crate {preview="A Newsletters select holding New arrivals and Offers, listed again below in order with move up and move down buttons."}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
// The customer's welcome email leads with the first newsletter.
Select::new(Customer::newsletters).enum_options().multiple().reorderable()
#     ,))
# }
# fn main() {}
```

[`reorderable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.reorderable)

### `max_items_for_processing`

`Select::max_items_for_processing` changes the default cap of 500 submitted values. Exceeding it returns `422` before processing items. Use `max_items` for the form's selection-count rule.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### `without_max_items_for_processing`

`Select::without_max_items_for_processing` allows processing without a value-count cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### `disable_options_when_selected_in_sibling_repeater_items`

`Select::disable_options_when_selected_in_sibling_repeater_items` disables values chosen in another [`Repeater`](repeater.md) item. It also enables `distinct`, making a duplicate submission an error on the later item.

[`disable_options_when_selected_in_sibling_repeater_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_options_when_selected_in_sibling_repeater_items)

## Searching



### `searchable`

`Select::searchable` filters loaded option labels in the browser. Relationship selects use server search automatically.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer};
# const COUNTRIES: [&str; 2] = ["Canada", "United States"];
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::country)
    .options(COUNTRIES.map(|country| (country, country)))
    .searchable()
#     ,))
# }
# fn main() {}
```

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searchable)

### `search_debounce`

`Select::search_debounce` controls the typing pause before the browser sends a server search.

```rust,standalone_crate
# use app::*;
# use std::time::Duration;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .search_debounce(Duration::from_millis(500))
#     ,))
# }
# fn main() {}
```

[`search_debounce` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_debounce)

## Describing options



### `descriptions`

`Select::descriptions` accepts `(value, text)` pairs or an enum's `descriptions()` and displays that text below option labels.

```rust,standalone_crate
# use app::*;
# use halogen::HasDescription;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Newsletter};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::newsletters)
    .enum_options()
    .descriptions(Newsletter::descriptions())
#     ,))
# }
# fn main() {}
```

Set options before descriptions. An unknown value prevents boot with "a description of the `newsletters` select isn't for one of its options".

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### `icons`

`icons` adds an icon to matching options after their options are declared. Pass `(value, Icon)` pairs or an enum’s `icons()`. Open the list to see the icons; the closed control displays the selected label.

```rust,standalone_crate
# use app::*;
use crate::models::Order;
use crate::models::OrderStatus;
use halogen::HasIcon;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Select::new(Order::status)
        .enum_options()
        .icons(OrderStatus::icons()),))
}
# fn main() {}
```

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.icons)

### `disable_option_using`

`Select::disable_option_using` disables matching choices while leaving them visible. Saving a disabled value fails. The closure receives values as strings, including `"true"` and `"false"`.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier's tracking marks an order delivered, never the team.
Select::new(Order::status)
    .enum_options()
    .disable_option_using(|status: &str| status == "delivered")
#     ,))
# }
# fn main() {}
```

Boot rejects combining disabled-option predicates with `options_using`. Return only permitted choices from the dependent source.

[`disable_option_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_option_using)

## Messages

These overrides replace list messages for an individual static or relationship select.

### `loading_message`

`Select::loading_message` sets the text displayed while the initial options load.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### `searching_message`

`Select::searching_message` sets the text displayed during a server search.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### `no_search_results_message`

`Select::no_search_results_message` sets the text displayed when a search returns no choices.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer, Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::relationship(Order::customer_id, Customer::name)
    .no_search_results_message("No customer by that name. Add them from Customers first.")
#     ,))
# }
# fn main() {}
```

[`no_search_results_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_search_results_message)

### `no_options_message`

`Select::no_options_message` sets the text displayed when the list has no choices.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### `search_prompt`

`Select::search_prompt` sets the invitation to type into an empty search.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look



### `without_selectable_placeholder`

`Select::without_selectable_placeholder` hides the empty option and clear button on nullable selects. Once a choice is made, those controls cannot clear it.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### `position`

`Select::position` fixes the opening side with `halogen::schema::SelectPosition::Top` or `Bottom`. Otherwise the list opens below when space permits and flips above when needed.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use halogen::schema::SelectPosition;
# use crate::models::{Customer};
# const COUNTRIES: [&str; 2] = ["Canada", "United States"];
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::country)
    .options(COUNTRIES.map(|country| (country, country)))
    .position(SelectPosition::Top)
#     ,))
# }
# fn main() {}
```

[`position` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.position)

### `without_option_label_wrapping`

`Select::without_option_label_wrapping` keeps long labels on one line and truncates the overflow.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### `prefix`

`prefix` places text before the control without adding it to the stored value:

```rust,standalone_crate {preview="A Discount select showing 10 with Discount text before the control."}
# use app::*;
use crate::models::Customer;
use halogen::form::*;
fn form(form: Form<Customer>) -> Form<Customer> {
    form.components((Select::new(Customer::discount)
        .options([(0, "0"), (5, "5"), (10, "10"), (15, "15")])
        .prefix("Discount"),))
}
# fn main() {}
```

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix)

### `suffix`

`Select::suffix` displays text after the control without storing it in the value.

```rust,standalone_crate {preview="A Discount select on 10 with a % off add-on after it."}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::discount)
    .options([(0, "0"), (5, "5"), (10, "10"), (15, "15")])
    .suffix("% off")
#     ,))
# }
# fn main() {}
```

[`suffix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix)

### `prefix_icon`

`Select::prefix_icon` places an icon between prefix text and the control.

```rust,standalone_crate {preview="A Status select showing Shipped with a truck icon before the control."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Select::new(Order::status)
        .enum_options()
        .prefix_icon(halogen::Icon::Truck),))
}
# fn main() {}
```

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix_icon)

### `suffix_icon`

`Select::suffix_icon` places an icon between the control and suffix text.

```rust,standalone_crate {preview="A Status select showing Shipped with a truck icon after the control."}
# use app::*;
use crate::models::Order;
use halogen::form::*;
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Select::new(Order::status)
        .enum_options()
        .suffix_icon(halogen::Icon::Truck),))
}
# fn main() {}
```

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix_icon)

## Testing

Submit a value outside the options and assert its field error, then verify the record retains its value. The [form testing guide](../testing/forms.md) covers these assertions.

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Customer, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_unshipped_country_is_refused(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let input = FormData::new()
        .set(Customer::name, "Ada Lovelace")
        .set(Customer::email, "ada@example.com")
        .set(Customer::country, "Atlantis");

    app.halogen()
        .store::<CustomerResource>(input)
        .acting_as(&staff)
        .submitted_from(&app.halogen().create_url::<CustomerResource>())
        .await
        .assert_redirect_back_with_errors(&["country"]);
    app.assert_database_missing("customers", json!({ "email": "ada@example.com" }))
        .await;
    Ok(())
}
```

## See also

- Reference: [Relationship selects](relationship-select.md), for a related record
- Reference: [`Radio`](radio.md) and [`CheckboxList`](checkbox-list.md), which show every option at once
- How-to: [Make options follow other fields](dependent-options.md)
- Testing: [Test forms](../testing/forms.md)
- [`Select` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html)
