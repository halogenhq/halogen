---
title: CheckboxList
description: CheckboxList presents multiple selections as a visible list of checkboxes.
type: reference
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation
  - testing/forms
prerequisites:
  - forms/form-state
filament: CheckboxList
---

`CheckboxList` presents multiple selections as a visible list of checkboxes.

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

**Binds to:** typed list columns such as `Json<Vec<Newsletter>>`, including nullable variants, or a typed many-to-many relation.

**Compiles only on:** `List` columns for the column constructor. The server rejects values outside the declared choices. The processing cap defaults to 500; excess values return `422` before item processing.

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

| Option | Method | Takes | Does |
|---|---|---|---|
| [Declared choices](#options-1) | `options` | `(value, label)` pairs | Supply ordered `(value, label)` pairs. |
| [Enum choices](#enum_options) | `enum_options` | — | Use the column enum’s `HasOptions` values and `HasLabel` labels in declaration order. |
| [Initial value](#default) | `default` | A value compatible with the column | Use a fixed Create value, including when a writable field is omitted from the create request. |
| [Initial value from the user](#default_with) | `default_with` | `Fn(&User) -> V`, with a compatible return type | Compute the Create value with a typed `Fn(&User) -> V` closure. |
| [Option descriptions](#descriptions) | `descriptions` | `(value, text)` pairs | Place supporting text beneath matching option labels. |
| [Unavailable choices](#disabled_options_with) | `disabled_options_with` | `Fn(&str) -> bool` | Leave matching choices visible but disabled. |
| [Minimum count](#min_items) | `min_items` | `u32` | Require at least the configured item count when a value is supplied. |
| [Maximum count](#max_items) | `max_items` | `u32` | Reject a list above the configured count and stop the control offering further items once it reaches that count. |
| [Processing limit](#max_items_for_processing) | `max_items_for_processing` | `usize` | Cap the number of values processed independently of the user-facing count rule. |
| [Unbounded processing](#without_max_items_for_processing) | `without_max_items_for_processing` | — | Remove the processing-count cap. |
| [Option columns](#columns) | `columns` | a number, or `Responsive` | Arrange choices in fixed or responsive columns. |
| [Column filling order](#grid_direction) | `grid_direction` | `GridDirection` | Fill across rows with `GridDirection::Row` or down columns with `GridDirection::Column`. |
| [Search input](#searchable) | `searchable` | — | Add a search input that filters the choices by label. |
| [Selecting all choices](#bulk_toggleable) | `bulk_toggleable` | — | Offer a control to check or clear enabled options. |
| [Many-to-many records](#checkboxlistbelongs_to_many) | `CheckboxList::belongs_to_many` | a relation, a title column | Show the first 50 scoped related records as checkboxes and synchronize checked keys in the save transaction. |

[Field basics](field-basics.md) lists shared labels, access restrictions and placement. See [Validation rules](validation-rules.md) for constraints.

## Options and values

Choose one option source. Option labels describe choices; the submitted values must decode into the column or list item type.

### Declared choices [#options-1]

Supply ordered `(value, label)` pairs. Values must fit the column or list item type. Duplicate values, incompatible values and repeated sources stop boot.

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

### Enum choices [#enum_options]

Use the column enum’s `HasOptions` values and `HasLabel` labels in declaration order. Stored values follow serde names.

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

### Initial value [#default]

Use a fixed Create value, including when a writable field is omitted from the create request. Edit uses the stored value.

```rust,standalone_crate {title="src/admin/resources/products.rs"}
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

### Initial value from the user [#default_with]

Compute the Create value with a typed `Fn(&User) -> V` closure. The result must fit the column; an incompatible result is a server error.

[`default_with` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.default_with)

## Describing and disabling options

Supporting descriptions explain a choice. Disabled choices remain visible and fail server validation if submitted.

### Option descriptions [#descriptions]

Place supporting text beneath matching option labels. Declare options first; descriptions for unknown values stop boot.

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

### Unavailable choices [#disabled_options_with]

Leave matching choices visible but disabled. The `Fn(&str) -> bool` predicate receives serialized option values; the server rejects those choices too.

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

Count rules validate the chosen values. A processing cap separately bounds work before values are processed.

### Minimum count [#min_items]

Require at least the configured item count when a value is supplied. Add `required` when an empty selection must fail.

[`min_items` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.min_items)

### Maximum count [#max_items]

Reject a list above the configured count and stop the control offering further items once it reaches that count.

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

### Processing limit [#max_items_for_processing]

Cap the number of values processed independently of the user-facing count rule. The default is 500.

[`max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.max_items_for_processing)

### Unbounded processing [#without_max_items_for_processing]

Remove the processing-count cap. Set a finite cap when requests must bound their per-item work.

[`without_max_items_for_processing` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.without_max_items_for_processing)

## Layout

Choose the arrangement for the space the field occupies. Responsive values follow container width.

### Option columns [#columns]

Arrange choices in fixed or responsive columns. Numeric counts adapt to leave at least 14 rem per column; `Responsive` uses container thresholds.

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

### Column filling order [#grid_direction]

Fill across rows with `GridDirection::Row` or down columns with `GridDirection::Column`.

[`grid_direction` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.grid_direction)

### Search input [#searchable]

Add a search input that filters the choices by label. Relationship selects search their server-side source.

[`searchable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.searchable)

### Selecting all choices [#bulk_toggleable]

Offer a control to check or clear enabled options. Search limits it to matching choices; a maximum count suppresses the bulk control.

[`bulk_toggleable` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.bulk_toggleable)

## Many-to-many records [#checkboxlistbelongs_to_many]

Show the first 50 scoped related records as checkboxes and synchronize checked keys in the save transaction. Use a relationship select to search beyond that set.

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

[`CheckboxList::belongs_to_many` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.CheckboxList.html#method.belongs_to_many)

## Testing

Submit an accepted value and a rejected value, then reload the record to check what persisted. The [form testing guide](../testing/forms.md) covers typed data and field-error assertions.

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

- How-to: [Validate input](validation.md)
- Reference: [Field basics](field-basics.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
