---
title: Select
description: A field that picks one value, or several, from a list of options, from your own pairs, an enum's variants, groups, or yes and no.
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
preview: A customer's form with a searchable country select on United States and a multiple select of newsletters with two chosen.
---

`Select` chooses one or several values from a list of options.

![A customer's form: a searchable country select open on "United States", and a multiple select of newsletters with two chosen](/previews/forms/select.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

The column supplies the label. Only configured option values pass server validation; labels are never written.

**Binds to:** writable scalar columns and their nullable equivalents, or lists such as `Json<Vec<String>>` and `Json<Vec<Newsletter>>`. Use a [relationship select](relationship-select.md) for related records.

**Compiles only on:** list columns for `multiple`, item-count rules and `reorderable`; booleans for `boolean`; types implementing `HasOptions` for `enum_options`.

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

Invalid option values stop boot. For example, text `"ten"` on the numeric discount column produces "the option `ten` of the `discount` select isn't a value of its column".

## Options

| Method | Takes | Does |
|---|---|---|
| [`options`](#options-1) | `(value, label)` pairs | Sets the options, in order |
| [`enum_options`](#enum_options) | | Offers every variant of the column's enum |
| [`option_groups`](#option_groups) | `(heading, options)` pairs | Files the options under headings |
| [`boolean`](#boolean) | | Offers **Yes** and **No** on a `bool` column |
| [`options_from`](#options_from) | another field, `Fn(value) -> Future` | Loads the options for another field's value |
| [`search_results_using`](#search_results_using) | `Fn(String) -> Future` | Finds options on the server as the user types |
| [`option_label_using`](#option_label_using) | `Fn(value) -> Future` | Labels a value that no loaded option holds |
| [`default`](#default), [`default_with`](#default_with) | a value, or `Fn(&User) -> value` | The option a create form starts with |
| [`multiple`](#multiple) | | Picks several options |
| [`min_items`](#min_items), [`max_items`](#max_items) | `u32` | Bounds how many options are chosen |
| [`reorderable`](#reorderable) | | Lets the user order the chosen options |
| [`max_items_for_processing`](#max_items_for_processing), [`without_max_items_for_processing`](#without_max_items_for_processing) | `usize` | Caps the values a request may send |
| [`disable_options_when_selected_in_sibling_repeater_items`](#disable_options_when_selected_in_sibling_repeater_items) | | Keeps one option to one item of a list |
| [`searchable`](#searchable) | | Filters the options as the user types |
| [`search_debounce`](#search_debounce) | `Duration` | Waits for a pause in the typing before a search |
| [`descriptions`](#descriptions) | `(value, text)` pairs | A line of text under an option's label |
| [`icons`](#icons) | `(value, Icon)` pairs | An icon before an option's label |
| [`disable_option_when`](#disable_option_when) | `Fn(&str) -> bool` | Shows some options without letting the user pick them |
| [`loading_message`](#loading_message), [`searching_message`](#searching_message), [`no_search_results_message`](#no_search_results_message), [`no_options_message`](#no_options_message), [`search_prompt`](#search_prompt) | `impl Into<String>` | Replaces the panel's words in the list |
| [`without_selectable_placeholder`](#without_selectable_placeholder) | | Keeps the user from going back to no choice |
| [`position`](#position) | `SelectPosition` | Fixes the side the list opens on |
| [`without_option_label_wrapping`](#without_option_label_wrapping) | | Cuts long labels short on one line |
| [`prefix`](#prefix), [`suffix`](#suffix) | `impl Into<String>` | Text outside the select |
| [`prefix_icon`](#prefix_icon), [`suffix_icon`](#suffix_icon) | `Icon` | An icon outside the select |

`Select` also takes every [field option](field-basics.md) and shared [validation rule](validation.md).

## Options and values

### `options`

Declares `(value, label)` pairs in display order. Values must serialize compatibly with the scalar column or list item type.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::new(Order::status).options([
    (OrderStatus::Pending, "Waiting for payment"),
    (OrderStatus::Processing, "Being packed"),
])
#     ,))
# }
# fn main() {}
```

Invalid values, duplicates and repeated option-source declarations stop boot with an error identifying the select.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options)

### `enum_options`

Lists variants in declaration order. Derive `HasLabel` and `HasOptions`; labels use an explicit `#[label]` or the sentence-case variant name, while saved values use serde names.

```rust,standalone_crate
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

This is shorthand for `options(Enum::options())`. Supply pairs yourself when this form needs different labels.

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### `option_groups`

Organizes options under headings. Each pair contains a group heading and its option pairs. Ungrouped options appear first; values must remain unique across the entire list.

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

Offers **Yes** and **No** and submits JSON booleans. The request's [language](../panels/languages.md) supplies `values.true` and `values.false` labels. For different wording, declare boolean option pairs yourself.

```rust,standalone_crate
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

### `options_from`

Loads options through an async function of a parent column, or a tuple of up to four parents. Empty parents produce no options. Parent changes reload choices and clear invalid selections; saves recheck the parent-dependent choices. [Make options follow other fields](dependent-options.md) covers setup and validation.

[Make options follow other fields](dependent-options.md) walks through it. [`options_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_from)

### `search_results_using`

Searches on the server rather than sending every option with the page. The closure receives search text and returns option pairs. This enables [`searchable`](#searchable).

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

Configure `option_label_using` to validate submitted values independently of the loaded search results.

[`search_results_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_using)

### `option_label_using`

Resolves the label of a selected value, including a stored value absent from loaded results. Return `None` to reject it as an invalid choice.

```rust,ignore
Select::new(Order::shipping_country)
    .search_results_using(countries_matching)
    .option_label_using(|country: String| async move {
        Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
    })
```

[`option_label_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_using)

### `default`

Sets the create selection, using a list for list columns. An omitted create value uses it while the field is writable. Incompatible defaults stop boot.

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

### `default_with`

Computes the create selection from the panel user when the page opens. An incompatible result causes a server error.

```rust,standalone_crate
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

### `multiple`

Expresses multiple selection on a list column. List columns already select and write lists.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Customer};
# fn form(form: Form<Customer>) -> Form<Customer> {
#     form.components((
Select::new(Customer::newsletters).enum_options().multiple()
#     ,))
# }
# fn main() {}
```

[`multiple` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.multiple)

### `min_items`

Requires a minimum count on a list column. Add `required` when an empty selection must also fail.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### `max_items`

Caps selection count on the server and prevents additional choices in the browser once reached.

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

Adds up/down buttons and preserves the selected list's order. Available only on list columns. [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many) omits the controls because its join table carries no order.

```rust,standalone_crate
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

Sets the request-processing cap, which defaults to 500 values. An oversized multiple selection returns `422` before item processing. This is separate from the user-facing `max_items` rule.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes the processing cap.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### `disable_options_when_selected_in_sibling_repeater_items`

Disables choices already used by another [`Repeater`](repeater.md) item. It also applies `distinct`, so a submitted duplicate fails on the later item.

[`disable_options_when_selected_in_sibling_repeater_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_options_when_selected_in_sibling_repeater_items)

## Searching

### `searchable`

Adds label filtering over options loaded in the browser. Relationship selects always search on the server and need no explicit call.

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

Sets how long typing must pause before a server search begins.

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

Adds supporting text beneath labels from `(value, text)` pairs or an enum's `descriptions()`.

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

Declare options first. An unknown value stops boot with "a description of the `newsletters` select isn't for one of its options".

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### `icons`

Adds icons with `(value, Icon)` pairs, such as an enum's `icons()`. Declare the options first.

```rust,standalone_crate
# use app::*;
# use halogen::HasIcon;
# use halogen::form::{Form, Select};
# use crate::models::{Order, OrderStatus};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
Select::new(Order::status)
    .enum_options()
    .icons(OrderStatus::icons())
#     ,))
# }
# fn main() {}
```

[`icons` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.icons)

### `disable_option_when`

Leaves matching options visible but unavailable and rejects them on save. The closure receives the string form of the option value, including `"true"` and `"false"`.

```rust,standalone_crate
# use app::*;
# use halogen::form::{Form, Select};
# use crate::models::{Order};
# fn form(form: Form<Order>) -> Form<Order> {
#     form.components((
// The carrier's tracking marks an order delivered, never the team.
Select::new(Order::status)
    .enum_options()
    .disable_option_when(|status: &str| status == "delivered")
#     ,))
# }
# fn main() {}
```

Combining this with `options_from` stops boot; a dependent source must return only the choices it permits.

[`disable_option_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_option_when)

## Messages

Override these messages for one select, including relationship selects.

### `loading_message`

Supplies text for the initial options request.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### `searching_message`

Supplies text while a server search runs.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### `no_search_results_message`

Supplies text for an empty search result.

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

Supplies text when no options are available.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### `search_prompt`

Supplies the invitation shown before search text is entered.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

### `without_selectable_placeholder`

Removes a nullable select's empty option and clear button. After choosing a value, users cannot return to an empty choice through those controls.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### `position`

Fixes the list to `SelectPosition::Top` or `Bottom` from `halogen::schema`. Without it, the list prefers below and flips above when needed.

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

Truncates long option labels onto one line instead of wrapping.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### `prefix`

Places text before the control, outside its value.

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix)

### `suffix`

Places text after the control, outside its value.

```rust,standalone_crate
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

Adds an icon before the control, after prefix text.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix_icon)

### `suffix_icon`

Adds an icon after the control, before suffix text.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix_icon)

## Testing

Submit an unlisted value and assert a field error while the record remains unchanged. [Test forms](../testing/forms.md) covers the helpers.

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
