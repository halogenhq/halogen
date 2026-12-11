---
title: Make options follow other fields
description: Load select choices from other field values and validate the selected value against its parents.
type: how-to
related:
  - forms/form-state
  - forms/field-basics
  - forms/validation-rules
  - testing/forms
prerequisites:
  - forms/form-state
filament: Dependent select options
---

Load select choices from other field values and validate the selected value against its parents.

Before you start, declare the parent fields and a [Select](select.md) for the dependent value.

## Load options from another field's value

Pass a typed parent column and async options function to `Select::options_with`. The function returns `(value, label)` pairs and may query a database or service. A nullable parent is unwrapped for the callback; an empty parent skips it and offers no choices. Selecting Canada loads its provinces, while selecting Germany leaves this nullable region empty. Changing a parent reloads options and clears a selection absent from them.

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
                .options_with(Customer::country, regions),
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

## Query the database for the options

Use ordinary async queries inside the options function. Its query has only the scope you write; Halogen does not add a resource scope to an arbitrary callback. Apply application access restrictions explicitly. For a foreign key whose choices should follow a related resource, use a [relationship select](relationship-select.md) instead.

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

## Depend on several fields

Pass a tuple of up to four parent columns. The callback receives their unwrapped values as a tuple and runs only when all parents are filled. Here both country and region decide whether Express is offered.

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
    .options_with((ShippingInput::country, ShippingInput::region), carriers)
# ; }
```

## What the server checks

Save reloads the valid options from the submitted parents. An omitted Edit parent uses the record’s value. A choice outside those results attaches an error to the dependent field and prevents the write. An unchanged Edit choice can be retained with its unchanged parents even if the source omits it. Repeater and builder parents resolve inside the same item.

## Choose between a dependent select and a live field

Use an options function when only a select’s choices depend on a parent. A [live hook](live-fields.md) can additionally set values or adjust several controls. Its option patch cannot broaden the choices accepted by the declared source. Use an [expression](expressions.md) for visibility derived entirely from form values.

## Troubleshooting

A dependent select needs exactly one option source and filled parents. Inspect the callback’s result before changing the field’s presentation.

### The select never offers anything

Check every parent, including empty text and nullable values. Enum callbacks receive values decoded from serde names rather than display labels.

### The option source prevents boot

Remove a second source or `disabled_options_with`, and make sure the select is not its own parent. The source must define all of its permitted options.

## See also

- Reference: [Field basics](field-basics.md)
- Reference: [Validation rules](validation-rules.md)
- Explanation: [Form values and their lifecycle](form-state.md)
- Testing: [Test forms](../testing/forms.md)
