---
title: Select
description: Select chooses one value or a list of values from labelled options.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: Select
roadmap: [P28]
---

`Select` chooses one value or a list of values from labelled options.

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

**Binds to:** supported scalar columns and lists such as `Json<Vec<String>>`, including nullable variants.

**Compiles only on:** list columns for multiple selection, count rules and reordering; `HasOptions` types for enum choices. Values must decode into the column. Boot rejects invalid options, including “the option `ten` of the `discount` select isn’t a value of its column”.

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

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Supply ordered `(value, label)` pairs. |
| [Enum choices](#enum_options) | `enum_options` | — | Use the column enum’s `HasOptions` values and `HasLabel` labels in declaration order. |
| [Grouped choices](#option_groups) | `option_groups` | `(heading, options)` pairs | Place option pairs under headings. |
| [Boolean choices](#boolean) | `boolean` | — | Offer Yes and No from the request’s `values.true` and `values.false` catalog keys. |
| [Dependent choices](#options_with) | `options_with` | another field, `Fn(value) -> Future` | Load option pairs asynchronously from one parent column or a tuple of up to four. |
| [Remote search](#search_results_with) | `search_results_with` | `Fn(String) -> Future` | Load option pairs through an async search-text closure. |
| [Selected labels](#option_label_with) | `option_label_with` | `Fn(value) -> Future` | Resolve a selected value’s label. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Multiple selection](#multiple) | `multiple` | — | State the intent to select several values. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require at least the configured item count when a value is supplied. |
| [Maximum count](#max_items) | `max_items` | `u32` | Reject a list above the configured count and stop the control offering further items once it reaches that count. |
| [Stored order](#reorderable) | `reorderable` | — | Expose movement controls and save the chosen sequence in the list column. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Cap the number of values processed independently of the user-facing count rule. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | — | Remove the processing-count cap. |
| [Choices used by siblings](#disable_options_when_selected_in_sibling_repeater_items) | `disable_options_when_selected_in_sibling_repeater_items` |  | Disable choices selected in another repeater item and enable `distinct` validation. |
| [Search input](#searchable) | `searchable` | — | Add a search input that filters the choices by label. |
| [Search delay](#search_debounce) | `search_debounce` | `Duration` | Wait for the supplied `Duration` of typing inactivity before sending a server search. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Place supporting text beneath matching option labels. |
| [Option icons](#icons) | `icons` | `(value, Icon)` pairs | Draw icons for matching option values. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Leave matching choices visible but disabled. |
| [Initial loading text](#loading_message) | `loading_message` | `impl Into<String>` | Replace the select’s message while its first options load. |
| [Search progress text](#searching_message) | `searching_message` | `impl Into<String>` | Replace the message displayed while a server search runs. |
| [No matching choices](#no_search_results_message) | `no_search_results_message` | `impl Into<String>` | Replace the message displayed when a search returns no matching options. |
| [Empty choice list](#no_options_message) | `no_options_message` | `impl Into<String>` | Replace the message displayed when the source has no choices. |
| [Search invitation](#search_prompt) | `search_prompt` | `impl Into<String>` | Replace the invitation shown while the search input is empty. |
| [Clearing a choice](#without_selectable_placeholder) | `without_selectable_placeholder` | — | Remove the empty option and clear button so users cannot return to an empty choice through those controls. |
| [Opening side](#position) | `position` | `SelectPosition` | Force `SelectPosition::Top` or `Bottom`. |
| [Single-line labels](#without_option_label_wrapping) | `without_option_label_wrapping` | — | Truncate wide option labels instead of wrapping them across lines. |
| [Leading text](#prefix) | `prefix` | `impl Into<String>` | Display text before the control without including that text in the submitted value. |
| [Trailing text](#suffix) | `suffix` | `impl Into<String>` | Display text after the control without including that text in the submitted value. |
| [Leading icon](#prefix_icon) | `prefix_icon` | `Icon` | Draw an `Icon` before the input value, after any leading text. |
| [Trailing icon](#suffix_icon) | `suffix_icon` | `Icon` | Draw an `Icon` after the input value, before any trailing text. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Options and values

Choose one option source. Option labels describe choices; the submitted values must decode into the column or list item type.

### Declared choices [#options-1]

Supply ordered `(value, label)` pairs. Values must fit the column or list item type. Duplicate values, incompatible values and repeated sources stop boot.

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

Use the column enum’s `HasOptions` values and `HasLabel` labels in declaration order. Stored values follow serde names.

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

Place option pairs under headings. Values must remain unique across every group; ungrouped options appear first.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Offer Yes and No from the request’s `values.true` and `values.false` catalog keys. The column must satisfy the boolean bound.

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

Load option pairs asynchronously from one parent column or a tuple of up to four. Empty parents yield no options; saving validates against the submitted parents.

[`options_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_with)

### Remote search [#search_results_with]

Load option pairs through an async search-text closure. Pair it with a selected-label resolver so validation does not depend on the last search results.

```rust,ignore {title="src/admin/resources/products.rs"}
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

Select::new(Order::shipping_country).search_results_with(countries_matching)
```

[`search_results_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_with)

### Selected labels [#option_label_with]

Resolve a selected value’s label. Static remote selects use an async value resolver; relationship selects use a typed related-record closure.

```rust,ignore {title="src/admin/resources/products.rs"}
Select::new(Order::shipping_country)
    .search_results_with(countries_matching)
    .option_label_with(|country: String| async move {
        Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
    })
```

[`option_label_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_with)

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

A list column selects multiple values automatically. The request-processing cap defaults to 500 and an oversized submission returns `422` before item processing. Many-to-many choices have no list-order controls because their join table carries no order.

### Multiple selection [#multiple]

State the intent to select several values. The method requires a list column, which already stores selections as a list.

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

Require at least the configured item count when a value is supplied. Add `required` when an empty selection must fail.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### Maximum count [#max_items]

Reject a list above the configured count and stop the control offering further items once it reaches that count.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Expose movement controls and save the chosen sequence in the list column.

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

Cap the number of values processed independently of the user-facing count rule. The default is 500.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

Remove the processing-count cap. Set a finite cap when requests must bound their per-item work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### Choices used by siblings [#disable_options_when_selected_in_sibling_repeater_items]

Disable choices selected in another repeater item and enable `distinct` validation. A duplicate submission fails on the later item.

[`disable_options_when_selected_in_sibling_repeater_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_options_when_selected_in_sibling_repeater_items)

## Searching

Filter loaded choices in the browser or search the relationship source on the server.

### Search input [#searchable]

Add a search input that filters the choices by label. Relationship selects search their server-side source.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Wait for the supplied `Duration` of typing inactivity before sending a server search.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Declare the option source before assigning descriptions or icons to individual values.

### Option descriptions [#descriptions]

Place supporting text beneath matching option labels. Declare options first; descriptions for unknown values stop boot.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Draw icons for matching option values. Declare the options first; an unknown value stops boot.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Leave matching choices visible but disabled. The `Fn(&str) -> bool` predicate receives serialized option values; the server rejects those choices too.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Override the words for a particular select’s loading and empty states.

### Initial loading text [#loading_message]

Replace the select’s message while its first options load.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### Search progress text [#searching_message]

Replace the message displayed while a server search runs.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### No matching choices [#no_search_results_message]

Replace the message displayed when a search returns no matching options.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Replace the message displayed when the source has no choices.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### Search invitation [#search_prompt]

Replace the invitation shown while the search input is empty.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

These options change the control’s presentation. They do not change the value stored by the model.

### Clearing a choice [#without_selectable_placeholder]

Remove the empty option and clear button so users cannot return to an empty choice through those controls.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### Opening side [#position]

Force `SelectPosition::Top` or `Bottom`. Without an override, available space determines whether the list flips above the control.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

Truncate wide option labels instead of wrapping them across lines.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### Leading text [#prefix]

Display text before the control without including that text in the submitted value.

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

Display text after the control without including that text in the submitted value.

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

Draw an `Icon` before the input value, after any leading text.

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

Draw an `Icon` after the input value, before any trailing text.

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

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
