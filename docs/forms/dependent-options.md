---
title: Make options follow other fields
description: Load select options from other fields on the server and validate each choice against its parents.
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

Load choices from other form values so users can select a region appropriate to their chosen country.

Before you start: this guide uses [`Select`](select.md).

## Load options from another field's value

Give `Select::options_using` a parent column and an async function returning `(value, label)` pairs:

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
                .options_using(Customer::country, regions),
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

Selecting **Canada** loads its provinces. Selecting **Germany** returns no options; the nullable region can then save empty.

The function runs at the server's field-options route and can query a database or service. It receives the parent's typed value, with `Option` unwrapped. An empty parent supplies no options and does not call the function. Parent changes reload choices after a short delay and clear a selection absent from the result.

## Query the database for the options

Use an ordinary async query to load choices from models:

```rust,standalone_crate {title="src/admin/resources/categories.rs"}
# use app::*;
use crate::models::Category;
/// The categories under `parent`, by name.
async fn subcategories(parent: i64) -> laravel::Result<Vec<(i64, String)>> {
    let categories = Category::query()
        .filter(Category::parent_id.eq(parent))
        .order_by(Category::name.asc())
        .get()
        .await?;
    Ok(categories.into_iter().map(|category| (category.id, category.name)).collect())
}
# fn main() {}
```

The query runs with the scope you write. Apply access restrictions yourself; a resource's [scope](../resources/scoping.md) is not added automatically. A [relationship select](relationship-select.md) handles related-resource scope and server search when the choice is a foreign key.

## Depend on several fields

Pass a tuple of up to four columns. The function receives their values as a tuple and runs when all parents are filled:

```rust,standalone_crate {title="src/admin/resources/customers.rs"}
# use app::*;
use halogen::form::Select;
use serde::{Deserialize, Serialize};

#[derive(halogen::Input, Serialize, Deserialize)]
struct ShippingInput {
    country: String,
    region: String,
    carrier: Option<String>,
}
async fn carriers(
    (country, region): (String, String),
) -> laravel::Result<Vec<(&'static str, &'static str)>> {
    let options = match (country.as_str(), region.as_str()) {
        ("Canada", "ON" | "QC") => vec![("standard", "Standard"), ("express", "Express")],
        _ => vec![("standard", "Standard")],
    };
    Ok(options)
}
# fn main() { let _ =
Select::new(ShippingInput::carrier)
    .options_using((ShippingInput::country, ShippingInput::region), carriers)
# ; }
```

Here express shipping depends on both country and region. Changing either reloads the choices.

## What the server checks

On save, the server reruns the options function using submitted parent values or, for omitted edit parents, the record's values. An invalid selection produces a field error and prevents the write. An edit may retain an existing choice when both it and its parents remain unchanged, even if that choice is absent from the returned options.

Repeater items and builder blocks resolve parents within the same item.

## Choose between a dependent select and a live field

Use a dependent select to load one field's options. Use a [live field](live-fields.md) when a change should also fill values or adjust several fields. A hook's `set_options` can narrow available choices, but the save still validates against the select's configured source. Use an [expression](conditions.md) for visibility decisions that need only form values.

## Troubleshooting

### The select never offers anything

Check whether every parent has a value and whether the function returns options. Empty text is an empty parent. Enums submit serde values such as `"pending"`, rather than their labels.

### The panel doesn't boot after adding `options_using`

Remove other option sources and `disable_option_using`; a dependent select has one source. Its own column also cannot be its parent.

## See also

- Reference: [`Select`](select.md)
- Reference: [Relationship selects](relationship-select.md)
- How-to: [React to input on the server](live-fields.md)
- Testing: [Test forms](../testing/forms.md)
