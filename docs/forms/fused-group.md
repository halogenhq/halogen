---
title: FusedGroup
description: Several fields fused into one control under one label, such as a postal code and a city, each still validated and written on its own.
type: reference
related:
  - forms/grid-and-flex
  - forms/section-and-fieldset
  - forms/text-input
  - forms/repeater
prerequisites:
  - forms
filament: FusedGroup
---

`FusedGroup` places several fields inside one shared box with a single visible label.

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs" preview="A customer's form with two addresses, Home and Office, each with its postal code and city fused into one control under one label."}
# use app::*;
use halogen::form::{Form, FusedGroup, Repeater, TextInput};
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
                    address.components((
                        TextInput::new(Address::label).required().max_length(50),
                        TextInput::new(Address::street).required(),
                        FusedGroup::new("Postal code and city").columns(3).schema((
                            TextInput::new(Address::postal_code).max_length(20),
                            TextInput::new(Address::city)
                                .required()
                                .max_length(100)
                                .column_span(2),
                        )),
                        TextInput::new(Address::country).required().max_length(100),
                    ))
                })
                .item_label(Address::label),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}
# fn main() {}
```

Shop joins each address's postal code and city. The controls retain separate accessible labels, validation rules and saved values. Errors appear beneath the box with their individual paths, such as `addresses.0.city`.

## Options

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the group under its label |
| [`schema`](#schema) | fields | Sets the fused fields |
| [`columns`](#columns) | `impl Into<Columns>` | Sets the columns the fields share |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | `Responsive` | Its place in its parent's grid |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

## Fields and placement

### `new`

`FusedGroup::new` supplies the visible label for the combined control.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.new)

### `schema`

`FusedGroup::schema` appends child fields in their display order.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.schema)

### `columns`

`FusedGroup::columns` accepts numeric or responsive counts using [`Grid`](grid-and-flex.md#columns) sizing. Children span one column unless they set a span. Without a count, the group gives each child an equal column in one row.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.columns)

### `column_span`

`FusedGroup::column_span` controls the group's width in its parent grid. Use `column_span_full()` to occupy every column.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_span)

### `column_start`

`FusedGroup::column_start` selects the parent-grid column where the group begins.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_start)

### `column_order`

`FusedGroup::column_order` changes visual order with fixed or responsive values, following [`Grid` components](grid-and-flex.md#column_order).

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_order)

The group passes [section visibility restrictions](section-and-fieldset.md#visibility) to its children. A shared condition can hide the box and its fields together.

[`FusedGroup` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html)

## Testing

Submit the address fields through [`FormData`](../testing/forms.md). The city rule still reports the indexed child path even though its input shares a box:

```rust,no_run,test_harness {title="tests/customers.rs"}
use app::admin::resources::CustomerResource;
use app::models::{Address, Customer, User};
use halogen::testing::prelude::*;
use laravel::db::Json;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_address_needs_its_city(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let customer = Customer::factory().create().await?;
    let address = Address {
        label: "Home".to_owned(),
        street: "1 Market Street".to_owned(),
        city: String::new(),
        postal_code: Some("94105".to_owned()),
        country: "United States".to_owned(),
        primary: true,
    };

    app.halogen()
        .update::<CustomerResource>(
            customer.id,
            FormData::new().set(Customer::addresses, Some(Json(vec![address]))),
        )
        .acting_as(&staff)
        .await
        .assert_unprocessable()
        .assert_invalid(&["addresses.0.city"]);
    Ok(())
}
```

## See also

- Reference: [`Grid`, `Flex` and container sizes](grid-and-flex.md)
- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- Reference: [`Repeater`](repeater.md)
- Testing: [Test forms](../testing/forms.md)
