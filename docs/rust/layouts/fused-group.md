---
title: FusedGroup
description: Several fields joined into one control on one row, such as a postal code and a city, each validated and written on its own.
type: reference
related:
  - layouts/grid-and-flex
  - layouts/section-and-fieldset
  - forms/text-input
  - forms/repeater
prerequisites:
  - forms
filament: FusedGroup
---

`FusedGroup` joins several fields into one control on one row, under a single visible label.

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

Shop joins each address's postal code and city into one control. The postal code takes one of the row's three columns and the city the other two. Each field keeps its own accessible label, validation rules and saved value, and their errors show together under the box, each under its own path, such as `addresses.0.city`.

## Options

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the group under its label |
| [`schema`](#schema) | fields | Sets the fused fields |
| [`columns`](#columns) | `u8` | Sets the columns of the fields' row |
| [`column_span`](#column_span), [`column_start`](#column_start), [`column_order`](#column_order) | `Responsive` | Places the group in its parent's grid |
| `hidden_on`, `visible_when`, `hidden_when`, `visible_for` | | Show and hide the group as they do a [section](section-and-fieldset.md#visibility) |

## One control on one row

A fused group is one control, so its fields share one row at every width the form gives them. Their boxes join: each field after the first overlaps the border before it, and only the row's outer corners are rounded. The row draws a single focus ring around the whole control while any of its fields has the keyboard's focus. When a field fails validation, the row's ring turns to the danger colour and that field's border shows which part failed.

Where the group's container is narrower than 20rem, one row can't hold the fields. There they stack as separate fields, each with its own border, corners and focus ring, rather than as two boxes sharing one border.

Each field's label stays for screen readers, and each control announces its own error through `aria-describedby`. The list of errors under the box is for sighted users.

## Fields and placement

### `new`

`FusedGroup::new` takes the visible label of the combined control, which the panel shows above the box.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.new)

### `schema`

`FusedGroup::schema` sets the fused fields, in the order the row shows them.

[`schema` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.schema)

### `columns`

`FusedGroup::columns` sets how many columns the fields' row has, at least one. The row keeps that count at every container width, unlike a [`Grid`](grid-and-flex.md#columns), whose columns step down as its container narrows. Each field spans one column unless it sets `column_span`, as the city's `column_span(2)` does beside the postal code. Without `columns`, each field takes an equal column.

[`columns` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.columns)

### `column_span`

`FusedGroup::column_span` sets how many of its parent grid's columns the group spans. `column_span_full()` spans all of them, which is the default.

[`column_span` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_span)

### `column_start`

`FusedGroup::column_start` sets the column of the parent grid where the group begins.

[`column_start` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_start)

### `column_order`

`FusedGroup::column_order` moves the group in the parent grid's visual order, with a fixed or responsive value, as it does for the [`Grid`'s children](grid-and-flex.md#column_order).

[`column_order` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_order)

## Visibility

The group's visibility applies to its fields as a [section's](section-and-fieldset.md#visibility) does to its own. One expression on the group hides the box and every field in it, and a hidden field's value isn't validated or written.

[`FusedGroup` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html)

## Testing

Submit the address fields through [`FormData`](../testing/forms.md). The city's rule reports the indexed path of its own field, even though its input shares a box with the postal code:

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
- Reference: [`Repeater`](../forms/repeater.md)
- Testing: [Test forms](../testing/forms.md)
