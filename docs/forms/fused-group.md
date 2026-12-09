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

`FusedGroup` is a layout component that fuses several fields into one control under one label, side by side in one box.

![A customer's address: the postal code and the city fused in one box under the label "Postal code and city"](/previews/forms/fused-group.png)

## Usage

An address reads its postal code and its city together, so its form fuses them:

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

The fields sit in one box under the group's label, one column each unless `columns` sets the columns they share. Each field keeps its own label for assistive technology, and is validated and written on its own, so an error still belongs to its field, as `addresses.0.city`. The page shows the fields' errors together under the box.

## Options

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the group under its label |
| [`schema`](#schema) | fields | Sets the fused fields |
| [`columns`](#columns) | `impl Into<Columns>` | Sets the columns the fields share |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | `Responsive` | Its place in its parent's grid |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_to` | | Shows and hides it as a [section](section-and-fieldset.md#visibility) does |

### `new`

Creates the group under a label, which heads the box as a field's label does.

### `schema`

Sets the fields fused in the box, in their order.

### `columns`

Sets the columns the fields share: a number, of which the container shows as many as keep 14 rem each, or a `Responsive` count, as on a [`Grid`](grid-and-flex.md#columns). Each field spans one of them unless its `column_span` says otherwise. Without it, the fields share one row, one column each.

### `column_span`

How many of its parent grid's columns the group spans. `column_span_full()` spans them all.

### `column_start`

The column of its parent's grid the group starts at.

### `column_order`

Moves the group in its grid's order at every size or at some, as a [`Grid`'s components](grid-and-flex.md#column_order) move.

[`FusedGroup` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html)

## Testing

Each fused field is a field of its own in [`FormData`](../testing/forms.md) and in the errors:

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
