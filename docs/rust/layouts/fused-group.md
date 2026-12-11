---
title: "FusedGroup"
description: Present related inputs as one control with a shared label while preserving each field’s validation and value.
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

`FusedGroup` combines several inputs into one visible control while validating and writing each field separately.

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

**Binds to:** the child fields' columns, including fields inside a repeater item. **Compiles only on:** children implementing the containing form's component trait.

The postal code and city share a visible label and border. Each child keeps its own accessible name and error path. Where the row cannot fit, the controls stack separately.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Label](#new) | `new` | Text | Name the shared control. |
| [Children](#schema) | `schema` | Components | Append individually bound fields. |
| [Columns](#columns) | `columns` | `u8` | Divide the fused row. |
| [Column span](#column_span) | `column_span / column_span_full` | Fixed or responsive span | Place the group. |
| [Starting column](#column_start) | `column_start` | Fixed or responsive `u8` | Choose a grid position. |
| [Visual order](#column_order) | `column_order` | Fixed or responsive `i16` | Choose visual order. |
| [Visibility](#visibility) | `hidden_on / visible_when / hidden_when / visible_for` | Operation, expression or ability | Restrict all children. |

[Field basics](../forms/field-basics.md) covers child labels, validation and placement. [Section visibility](section-and-fieldset.md#visibility) defines the inherited restrictions.

## Composition


### Label [#new]

`FusedGroup::new` takes the shared visible label. Child labels remain available to assistive technology.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.new).

### Children [#schema]

`schema` appends fields. Each field retains its own required, validation and write behavior; the group has no combined stored value.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.schema).

### Columns [#columns]

Set a column count of at least one. The fused row keeps its chosen ratios rather than stepping through the regular grid thresholds. A city spanning two columns can sit beside a one-column postal code.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.columns).

### Column span [#column_span]

Choose the group’s span in its parent grid; `column_span_full` fills a row.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_span).

### Starting column [#column_start]

Set a fixed or responsive starting column in the parent grid.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_start).

### Visual order [#column_order]

Use fixed or responsive order values. Keep the declaration order appropriate for keyboard navigation.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.column_order).

### Visibility [#visibility]

Apply an operation, expression or ability to the whole group. Restrictions reach its fields, including server validation and writes.

[API](https://docs.rs/halogen/latest/halogen/form/struct.FusedGroup.html#method.visible_for).

## Testing

Assert errors on each child’s indexed path. Sharing a border does not combine the fields:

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

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
