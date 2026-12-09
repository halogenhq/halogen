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

`Select` is a field that picks one value, or several, from a list of options.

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

The select takes its label from the column, so `Customer::country` reads **Country**. It allows only the values of its options: the server refuses any other with the field's error, and the column never sees it.

**Binds to:** any column that a form writes: text, a number, a `bool`, an enum, or an `Option` of one; a list such as `Json<Vec<String>>` or `Json<Vec<Newsletter>>` for several values. A select of a related record is a [relationship select](relationship-select.md).

**Compiles only where its options make sense.** `multiple`, `min_items`, `max_items` and `reorderable` exist on a list column alone, `boolean` on a `bool` column, and `enum_options` on a column of a type that implements `HasOptions`:

<details>
<summary><code>multiple()</code> on a column that holds one value</summary>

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

An option whose value the column can't hold stops the panel's boot, naming the select: `Select::new(Customer::discount).options([("ten", "10%")])` fails with "the option `ten` of the `discount` select isn't a value of its column".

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

`Select` also takes every [field option](field-basics.md), such as `label`, `required`, `helper_text` and `hidden_on`, and the [rules](validation.md) that any field takes.

## Options and values

### `options`

Sets the options as `(value, label)` pairs, shown in the order given. A value serializes to a string or a number that the column takes: a `Customer::country` option is text, an `Order::status` option is an `OrderStatus`.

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

The select writes the value, never the label. A value that the column can't hold, or two options with one value, stop the panel's boot with a message that names the select, and so does setting the options twice.

[`options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options)

### `enum_options`

Offers every variant of the column's enum, in declaration order, each labelled by its `HasLabel`. The enum derives `halogen::HasLabel` and `halogen::HasOptions`; the select writes each variant's serde name.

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

A variant reads as its `#[label("…")]`, or else as its name in sentence case, so `OrderStatus::Pending` reads **Pending**. `enum_options()` is `options(OrderStatus::options())`; call `options` when the labels on this form differ from the enum's.

[`enum_options` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.enum_options)

### `option_groups`

Files the options under headings, as `(heading, options)` pairs, each group's options as `options` takes them. The groups follow any options set without one.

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

A value belongs to one option across all the groups.

[`option_groups` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_groups)

### `boolean`

Offers **Yes** and **No** on a `bool` column and sends them as booleans. The labels are the panel's messages `values.true` and `values.false`, so they follow the request's [language](../panels/languages.md).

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

For words of your own, set the options instead: `options([(true, "On the home page"), (false, "In the catalog only")])`.

[`boolean` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.boolean)

### `options_from`

Loads the options from an async function of another field's value, or of a tuple of up to four fields' values. The function runs on the server, so it may query the database. While the field it depends on is empty, the select offers nothing; a moment after that field changes, the page reloads the options and drops a choice that they leave out. A write may choose only among the options of the values it writes.

[Make options follow other fields](dependent-options.md) walks through it. [`options_from` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.options_from)

### `search_results_using`

Finds the options on the server as the user types, for a list too long to send with the page, such as every country in the world. The closure receives the search text and returns `(value, label)` pairs, as `options` takes them. It makes the select [`searchable`](#searchable).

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

The page never holds the whole list, so the server checks a written value with [`option_label_using`](#option_label_using): a value that it doesn't label is the field's error.

[`search_results_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_results_using)

### `option_label_using`

Labels a value that the page holds without its option, such as the stored value when the edit page opens. The closure receives the value and returns its label, or `None` for a value that isn't an option, which the server then refuses.

```rust,ignore
Select::new(Order::shipping_country)
    .search_results_using(countries_matching)
    .option_label_using(|country: String| async move {
        Ok(COUNTRIES.contains(&country.as_str()).then_some(country))
    })
```

[`option_label_using` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.option_label_using)

### `default`

The option a create page starts with, which a create also writes when its input leaves the field out. On a list column, it takes a list.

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

A default that the column can't hold stops the panel's boot. A column that the model requires needs a default unless the field is required on create.

[`default` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default)

### `default_with`

Works the default out when the create page opens, from the user who opens it. The closure takes the panel's user type.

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

A value that the column can't hold is a server error when the page opens. [Field basics](field-basics.md) covers defaults on every field.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.default_with)

## Several values

### `multiple`

Lets the user pick several options, which the field writes as a list. Only on a list column, which a select always fills with a list, so `multiple()` states on the form what the column already says.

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

Requires at least this many options, through the `min_items` rule. Only on a list column.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.min_items)

### `max_items`

Allows at most this many options, through the `max_items` rule. Once the user has chosen that many, the list offers no more. Only on a list column.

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

Lets the user put the chosen options in order with buttons that move each one up or down, and writes them in that order. Only on a list column. A [`Select::belongs_to_many`](relationship-select.md#selectbelongs_to_many) shows no buttons, since its join table keeps no order.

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

A request that sends a multiple select more than 500 values is a `422` on the field before the server reads a single one, so a hostile request can't make the server decode a million values. `max_items_for_processing(n)` moves that cap. It is separate from `max_items`, which validates what the user chose.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.max_items_for_processing)

### `without_max_items_for_processing`

Removes the cap, for a list whose size another rule already bounds.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_max_items_for_processing)

### `disable_options_when_selected_in_sibling_repeater_items`

In the items of a [`Repeater`](repeater.md), shows the options that another item chose without letting the user pick them again, and refuses a write that picks one option in two items, with the error on the later item. It makes the field `distinct`.

[`disable_options_when_selected_in_sibling_repeater_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_options_when_selected_in_sibling_repeater_items)

## Searching

### `searchable`

Adds a search box to the list, which keeps the options whose label holds what the user types. The search runs in the browser, over the options the page holds. A relationship select needs no `searchable`: it always searches on the server.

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

Waits until the user's typing pauses for this long before a search goes to the server, in place of the renderer's own pause.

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

Sets a line of text under the labels of some options, as `(value, text)` pairs, most often an enum's `descriptions()` from `#[derive(halogen::HasDescription)]`:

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

Set the options first: a pair whose value isn't among them stops the panel's boot with "a description of the `newsletters` select isn't for one of its options".

[`descriptions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.descriptions)

### `icons`

Shows an icon before the labels of some options, as `(value, Icon)` pairs, such as an enum's `icons()` from `#[derive(halogen::HasIcon)]`. Like `descriptions`, it follows the options.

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

Shows the options for which the closure holds without letting the user pick them, and the server refuses them in a write. The closure gets each option's value as the browser sends it: the text of a string or a number, and `"true"` or `"false"` on a `boolean` select.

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

A select whose options come from `options_from` can't disable some, since the server loads them for a parent's value; the panel fails to boot when it tries.

[`disable_option_when` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.disable_option_when)

## Messages

Each of these replaces the panel's own words for one select. A relationship select takes them too.

### `loading_message`

Shows while the first options load.

[`loading_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.loading_message)

### `searching_message`

Shows while a search runs.

[`searching_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.searching_message)

### `no_search_results_message`

Shows when a search finds nothing.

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

Shows when the select has no option at all.

[`no_options_message` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.no_options_message)

### `search_prompt`

Shows while the search box is empty, inviting the user to type.

[`search_prompt` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.search_prompt)

## Look

### `without_selectable_placeholder`

On a nullable column, a select offers an empty choice and a clear button. `without_selectable_placeholder()` takes both away, so once the user chooses an option, the field keeps a value.

[`without_selectable_placeholder` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_selectable_placeholder)

### `position`

The list opens below the select, or above it when there is no room below. `position(SelectPosition::Top)` or `SelectPosition::Bottom` fixes the side. `SelectPosition` is in `halogen::schema`.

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

Cuts an option's label that is wider than the list short on one line, rather than wrapping it.

[`without_option_label_wrapping` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.without_option_label_wrapping)

### `prefix`

Text before the select, outside its value, as a text input has.

[`prefix` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix)

### `suffix`

Text after the select.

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

An icon before the select, after its prefix.

[`prefix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.prefix_icon)

### `suffix_icon`

An icon after the select, before its suffix.

[`suffix_icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Select.html#method.suffix_icon)

## Testing

Send the form's values with `FormData` and check the answer. A value outside the options comes back as the field's error, and the database stays as it was. [Test forms](../testing/forms.md) covers the helpers.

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
