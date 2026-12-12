---
title: Select
description: Select chooses one value or a list of values among labelled options, declared, computed from other fields or found as the user types.
type: reference
related:
  - forms/relationship-select
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Select
---

`Select` chooses one value, or a list of values, among labelled options.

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

The country select searches its five countries by name as the user types, and the newsletters select holds a list, so it takes several values, each with its description under its label.

**Binds to:** a column of one value, such as a `String`, a number or an enum, or a list column such as `Json<Vec<String>>`, and an `Option` of either.

**Compiles only on:** a list column for `multiple`, the count rules and `reorderable`, and a `HasOptions` enum for `enum_options`. A list option on a column of one value fails to compile:

<details>
<summary>Compiler rejection</summary>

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

Each option's value must decode into the column, or into the list's item type. The panel fails to boot on an option that doesn't, as in "the option `ten` of the `discount` select isn't a value of its column".

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Offers these options, in order. |
| [Enum choices](#enum_options) | `enum_options` | | Offers the column enum's values with their labels. |
| [Grouped choices](#option_groups) | `option_groups` | `(heading, options)` pairs | Offers options under headings. |
| [Boolean choices](#boolean) | `boolean` | | Offers Yes and No. |
| [Dependent choices](#options_with) | `options_with` | other fields, `Fn(values) -> Future` | Computes the options from other fields' values. |
| [Remote search](#search_results_with) | `search_results_with` | `Fn(String) -> Future` | Finds the options on the server as the user types. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(value) -> Future` | Labels the chosen values of a remote search. |
| [Initial value](#default) | `default` | a value of the column | Starts the create form on this value. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V` | Starts the create form on a value for the user. |
| [Multiple selection](#multiple) | `multiple` | | Says that the select takes several values. |
| [Minimum count](#min_items) | `min_items` | `u32` | Requires at least this many values. |
| [Maximum count](#max_items) | `max_items` | `u32` | Takes at most this many values. |
| [Stored order](#reorderable) | `reorderable` | | Lets the user order the chosen values. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Refuses a request with more values than this. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | | Takes any number of values in a request. |
| [Choices used by siblings](#disable_options_when_selected_in_sibling_repeater_items) | `disable_options_when_selected_in_sibling_repeater_items` | | Disables the options that another repeater item chose. |
| [Search input](#searchable) | `searchable` | | Adds a search input over the options. |
| [Search delay](#search_debounce) | `search_debounce` | `Duration` | Waits this long after typing before a server search. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Adds a line under each option's label. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Shows an icon before each option's label. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Shows some options disabled. |
| [Initial loading text](#loading_message) | `loading_message` | `impl Into<String>` | Words the message while the first options load. |
| [Search progress text](#searching_message) | `searching_message` | `impl Into<String>` | Words the message while a search runs. |
| [No matching choices](#no_search_results_message) | `no_search_results_message` | `impl Into<String>` | Words the message when a search finds nothing. |
| [Empty choice list](#no_options_message) | `no_options_message` | `impl Into<String>` | Words the message when there are no options. |
| [Search invitation](#search_prompt) | `search_prompt` | `impl Into<String>` | Words the invitation of an empty search. |
| [Clearing a choice](#without_selectable_placeholder) | `without_selectable_placeholder` | | Removes the empty option and the clear button. |
| [Opening side](#position) | `position` | `SelectPosition` | Opens the list above or below the control. |
| [Single-line labels](#without_option_label_wrapping) | `without_option_label_wrapping` | | Cuts long labels to one line. |
| [Leading text](#prefix) | `prefix` | `impl Into<String>` | Shows text before the control. |
| [Trailing text](#suffix) | `suffix` | `impl Into<String>` | Shows text after the control. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Shows an icon before the value. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Shows an icon after the value. |

[Field basics](field-basics.md) describes the options that every field shares, and [Relationship selects](relationship-select.md) a select over related records. [Validation rules](validation-rules.md) lists the rules a select takes beside its options.

## Options and values

A select has one source of options. The labels are what the user reads, and the values are what the save writes, so each value must decode into the column or the list's item type.

### Declared choices [#options-1]

`options` takes `(value, label)` pairs, which the select offers in their order. The panel fails to boot on a value that the column can't hold, a value listed twice, or a second source of options:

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

### Enum choices [#enum_options]

`enum_options` offers the values of the column's `HasOptions` enum, labelled by its `HasLabel`, in the order the enum declares them. The save writes each value under its serde name:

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

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### Grouped choices [#option_groups]

`option_groups` offers its options under their headings. A value is unique across every group, and options outside a group show first:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

### Boolean choices [#boolean]

`boolean` offers Yes and No on a boolean column, worded in the request's locale by the catalog's `values.true` and `values.false`:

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

### Dependent choices [#options_with]

`options_with` computes the options from the values of other fields, one column or a tuple of up to four, with an async closure that runs on the server whenever they change. A parent without a value gives no options, and the save checks the chosen value against the options of the parents it submits.

[`options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_with)

### Remote search [#search_results_with]

`search_results_with` finds the options as the user types: its async closure takes the search text and returns `(value, label)` pairs, such as the first 50 countries whose name holds it. It runs on the server, so it may query the database or another service, and the select asks the panel's field options route for them:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::Order;
/// The countries the shop ships to, by name.
const COUNTRIES: [&str; 8] = [
    "Australia",
    "Canada",
    "France",
    "Germany",
    "Japan",
    "Spain",
    "United Kingdom",
    "United States",
];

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

/// The label of a country the shop ships to, and `None` for any other.
async fn shipping_country(country: String) -> laravel::Result<Option<String>> {
    Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
}

# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::new(Order::shipping_country)
    .search_results_with(countries_matching)
    .option_label_with(shipping_country)
#     ,))
# }
# fn main() {}
```

A select that searches this way labels its chosen values with `option_label_with`, which the edit page and every save need, so the panel fails to boot without it. It also fails to boot when the select has declared options too, or disables options.

[`search_results_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_with)

### Selected labels [#option_label_with]

`option_label_with` labels a chosen value of a remote search: its async closure takes the value as the column holds it and returns its label, or `None` for a value that the select doesn't offer. The edit page labels the record's values with it before any search, and the save takes only the values that it labels, so any other is a field error and nothing is written. The label may differ from the value:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::Order;
# const COUNTRIES: [&str; 2] = ["Canada", "United States"];
# async fn countries_matching(
#     search: String,
# ) -> laravel::Result<Vec<(&'static str, &'static str)>> {
#     let search = search.to_lowercase();
#     Ok(COUNTRIES
#         .into_iter()
#         .filter(|country| country.to_lowercase().contains(&search))
#         .map(|country| (country, country))
#         .collect())
# }
/// The country in capitals, as the carrier's labels print it.
async fn carrier_label(country: String) -> laravel::Result<Option<String>> {
    Ok(COUNTRIES
        .contains(&country.as_str())
        .then(|| country.to_uppercase()))
}

# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::new(Order::shipping_country)
    .search_results_with(countries_matching)
    .option_label_with(carrier_label)
#     ,))
# }
# fn main() {}
```

A relationship select labels its records with a closure over the related record instead, as [Relationship selects](relationship-select.md#option_label_with) shows.

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Initial value [#default]

`default` starts the create form on its value, and the create writes it when the input leaves out a field that the user may write. The edit form shows the record's value:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

### Initial value from the user [#default_with]

`default_with` computes the create form's value from the panel's user. The value must fit the column; one that doesn't is a server error:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order, OrderStatus, User};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// Admins enter the orders that a customer pays by invoice, already paid.
Select::new(Order::status)
    .enum_options()
    .default_with(|user: &User| match user.is_admin() {
        true => OrderStatus::Processing,
        false => OrderStatus::Pending,
    })
#     ,))
# }
# fn main() {}
```

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default_with)

## Several values

A select over a list column takes several values. A request with more than 500 values in it is refused with a `422` before any value is checked, a limit that the options below change. A `#[belongs_to_many]` select offers no order, since its join table keeps none.

### Multiple selection [#multiple]

`multiple` says in the declaration that the select takes several values. It compiles only on a list column, which takes several values already:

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

### Minimum count [#min_items]

`min_items` requires at least its count of values when the select has any. Add `required` to refuse an empty select too.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### Maximum count [#max_items]

`max_items` refuses more than its count of values, and the select stops offering options once it holds that many:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

### Stored order [#reorderable]

`reorderable` lists the chosen values again below the select, with buttons that move each one, and the save writes them in that order:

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

### Processing limit [#max_items_for_processing]

`max_items_for_processing` refuses a request with more values than its count before any value is checked, 500 unless it says otherwise. It bounds the server's work, apart from `max_items`, which the user reads.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

`without_max_items_for_processing` takes any number of values in a request. Keep a finite limit wherever the request's work must stay bounded.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### Choices used by siblings [#disable_options_when_selected_in_sibling_repeater_items]

`disable_options_when_selected_in_sibling_repeater_items` disables, in each item of a repeater, the options that another item chose, and adds the `distinct` rule, so the save refuses a value chosen twice on its later item.

[`disable_options_when_selected_in_sibling_repeater_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_options_when_selected_in_sibling_repeater_items)

## Searching

A select with declared options filters them in the browser. A relationship select and a remote search ask the server, which answers a page of options at a time.

### Search input [#searchable]

`searchable` adds a search input that filters the options by their label as the user types:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

### Search delay [#search_debounce]

`search_debounce` waits for the user to stop typing for its `Duration` before it asks the server:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

Descriptions and icons attach to values, so declare the options before them.

### Option descriptions [#descriptions]

`descriptions` adds a line under the label of each option whose value it names. The panel fails to boot on a value that isn't an option:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### Option icons [#icons]

`icons` shows an icon before the label of each option whose value it names, and the panel fails to boot on a value that isn't an option:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

### Unavailable choices [#disabled_options_with]

`disabled_options_with` shows each option for which its closure returns `true` disabled, and the save refuses it. The closure takes the option's value as the schema writes it, the enum's serde name for an enum:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier's tracking marks an order delivered, never the team.
Select::new(Order::status)
    .enum_options()
    .disabled_options_with(|status: &str| status == "delivered")
#     ,))
# }
# fn main() {}
```

[`disabled_options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disabled_options_with)

## Messages

The panel's catalog words the select's messages in the request's locale. These options word them for one select.

### Initial loading text [#loading_message]

`loading_message` words the message that shows while the first options load.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### Search progress text [#searching_message]

`searching_message` words the message that shows while a search runs on the server.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### No matching choices [#no_search_results_message]

`no_search_results_message` words the message that shows when a search finds no option:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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

### Empty choice list [#no_options_message]

`no_options_message` words the message that shows when the select has no options at all.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### Search invitation [#search_prompt]

`search_prompt` words the invitation that shows while the search input is empty.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

These options change how the control shows, and never the value that the save writes.

### Clearing a choice [#without_selectable_placeholder]

`without_selectable_placeholder` removes the empty option and the clear button, so a user who chose a value can't go back to none through the control.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### Opening side [#position]

`position` opens the list on `SelectPosition::Top` or `SelectPosition::Bottom` of the control. Without it, the list opens below and flips above when there is no room:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

### Single-line labels [#without_option_label_wrapping]

`without_option_label_wrapping` cuts a long option label to one line, where it wraps without it.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### Leading text [#prefix]

`prefix` shows its text before the control, outside the value that the save writes:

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

### Trailing text [#suffix]

`suffix` shows its text after the control, outside the value that the save writes:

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

### Leading icon [#prefix_icon]

`prefix_icon` shows its `Icon` before the value, after any leading text:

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

### Trailing icon [#suffix_icon]

`suffix_icon` shows its `Icon` after the value, before any trailing text:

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

Submit a value outside the options, and check that the save refuses it on the field and writes nothing. [Test forms](../testing/forms.md) covers typed input, the field-error assertions and the options that `options` fetches.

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

- Reference: [Relationship selects](relationship-select.md)
- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Testing: [Test forms](../testing/forms.md)
