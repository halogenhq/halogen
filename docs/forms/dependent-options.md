---
title: Make options follow other fields
description: Load a select's options from another field's value on the server, so a region follows its country, and check every choice against them.
type: how-to
related:
  - forms/select
  - forms/relationship-select
  - forms/live-fields
  - forms/conditions
  - testing/forms
prerequisites:
  - forms
filament: Dependent select options
---

Offer the options that fit what the user already chose, such as the regions of the country they picked, loaded on the server.

Before you start: this page builds on [`Select`](select.md).

## Load options from another field's value

`Select::options_from` takes the column the options depend on and an async function that returns them for its value, as `(value, label)` pairs. A customer's region follows their country:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::{Form, Select, TextInput};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, CustomerPolicy};

#[halogen::resource(
    model = Customer,
    policy = CustomerPolicy,
    record_title_attribute = Customer::name
)]
impl CustomerResource {
    fn form(form: Form<Customer>) -> Form<Customer> {
        form.columns(2).components((
            TextInput::new(Customer::name).required().max_length(255),
            TextInput::new(Customer::email).email().required().unique(),
            Select::new(Customer::country)
                .options(COUNTRIES.map(|country| (country, country)))
                .searchable()
                .required(),
            Select::new(Customer::region)
                .label("State, province or territory")
                .options_from(Customer::country, regions),
        ))
    }

    fn table(table: Table<Customer>) -> Table<Customer> {
        table.columns((TextColumn::new(Customer::name).searchable(),))
    }
}

/// The countries the shop ships to.
const COUNTRIES: [&str; 5] = ["Australia", "Canada", "Germany", "Japan", "United States"];

/// The regions the shop ships to in `country`, or none where an address names none.
async fn regions(country: String) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    let regions: &[&str] = match country.as_str() {
        "Australia" => &["ACT", "NSW", "NT", "QLD", "SA", "TAS", "VIC", "WA"],
        "Canada" => &[
            "AB", "BC", "MB", "NB", "NL", "NS", "NT", "NU", "ON", "PE", "QC", "SK", "YT",
        ],
        "United States" => &["AL", "AK", "AZ", "CA", "CO", "FL", "NY", "TX", "WA"],
        _ => &[],
    };
    Ok(regions.iter().map(|region| (*region, *region)).collect())
}
# fn main() {}
```

When the user picks **Canada**, the region select loads Canada's provinces. Picking **Germany** leaves it with no options, and since the column is an `Option`, the customer is saved without a region.

- The function runs on the server, at the panel's field-options route, so it may query the database or call another service.
- While the parent field is empty, the select offers nothing, and the function isn't called.
- Shortly after the parent's value changes, the page reloads the options, and drops a choice the new options leave out.
- The function's argument is the parent's value, typed by its column: a `String` here, an `i64` for a foreign key. An `Option` column's function takes the type inside it, since an empty parent loads nothing.

## Query the database for the options

The function is ordinary async Rust, so the options can come from your models. A product's shelf under the department the team picked returns the categories whose parent it is:

```rust,standalone_crate
# use app::*;
# use crate::models::Category;
/// The shelves under `department`, by name.
async fn shelves(department: i64) -> laravel::Result<Vec<(i64, String)>> {
    let shelves = Category::query()
        .filter(Category::parent_id.eq(department))
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(shelves.into_iter().map(|shelf| (shelf.id, shelf.name)).collect())
}
# fn main() {}
```

The query runs as you write it. It isn't narrowed by any resource's [scope](../resources/scoping.md), so narrow it yourself when the options mustn't show records the user may not see. A select that picks a related record by its foreign key, with search and the related resource's scope applied for you, is a [relationship select](relationship-select.md).

## Depend on several fields

A tuple of up to four columns makes the options depend on all of them. The function then takes a tuple of their values, as in `|(country, region): (String, String)| async move { .. }`, and it runs once every parent has a value:

```rust,standalone_crate
# use app::*;
# use halogen::form::Select;
# use crate::models::Customer;
# use serde::{Deserialize, Serialize};
# #[derive(halogen::Input, Serialize, Deserialize)]
# struct ShippingInput { country: String, region: String, carrier: Option<String> }
# async fn carriers(destination: (String, String)) -> laravel::Result<Vec<(String, String)>> {
#     let (_country, _region) = destination;
#     Ok(Vec::new())
# }
# fn main() { let _ =
Select::new(ShippingInput::carrier)
    .options_from((ShippingInput::country, ShippingInput::region), carriers)
# ; }
```

A change to any of the parents reloads the options.

## What the server checks

A save may only choose among the options of the parent values it writes. The server runs the function again for those values, or on an edit that leaves a parent out, for the record's, and an error on the field refuses any other choice, so nothing is written. An edit may keep both the choice and the parents the record holds, even when the function leaves that choice out.

In a repeater's or a builder's items, the parents are fields of the same item, so each item's options follow that item's values.

## Choose between a dependent select and a live field

A dependent select changes one field's options from another field's value. When a change should do more, such as fill in the shipping country from the chosen customer, use a [live field](live-fields.md), whose server hook reads the form and sets any field. A hook's `set_options` narrows a select's options too, while the save still checks the select's own options. A choice that only shows or hides a field needs no server at all: a [condition](conditions.md) does it in the browser.

## Troubleshooting

### The select never offers anything

The parent field is empty, or the function returns no options for its value. A text parent counts as empty while it holds `""`. Check the value the parent submits: an enum parent submits its serde name, as `"pending"`, not its label.

### The panel doesn't boot after adding `options_from`

The select already has options from `options`, `enum_options` or `option_groups`, or `disable_option_when`, or names its own column as its parent. A select takes its options from one source.

## See also

- Reference: [`Select`](select.md)
- Reference: [Relationship selects](relationship-select.md)
- How-to: [React to input on the server](live-fields.md)
- Testing: [Test forms](../testing/forms.md)
