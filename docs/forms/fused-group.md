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
preview: A customer's form with two addresses, Home and Office, each with its postal code and city fused into one control under one label.
---

`FusedGroup` joins fields inside one box under a shared visible label.

![A customer's address: the postal code and the city fused in one box under the label "Postal code and city"](/previews/forms/fused-group.png)

## Usage

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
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

Postal code and city appear together. Each control keeps its accessible label, validation and saved value. Errors retain individual paths, such as `addresses.0.city`, and appear beneath the shared box.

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

Sets the visible label identifying the joined controls.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.new)

### `schema`

Appends fields in display order.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.schema)

### `columns`

Sets a numeric or responsive column count, following [`Grid`](grid-and-flex.md#columns) sizing. Children occupy one column unless they set a span. Without an explicit count, every child gets one column in a shared row.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.columns)

### `column_span`

Sets the group span in its parent grid. `column_span_full()` fills the row.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_span)

### `column_start`

Chooses its starting parent-grid column.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_start)

### `column_order`

Changes visual placement through the same fixed or responsive ordering as [`Grid` components](grid-and-flex.md#column_order).

The group propagates [section visibility restrictions](section-and-fieldset.md#visibility) to its fields.

[`FusedGroup` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html)

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_order)

## Testing

Submit each child independently through [`FormData`](../testing/forms.md). A failed child still reports its own field path:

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
