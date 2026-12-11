---
title: "Content components"
description: Display notices, empty states, text, icons, images and lists alongside form inputs without writing values.
type: reference
related:
  - forms/form-actions
  - layouts/section-and-fieldset
  - forms/expressions
  - infolists
prerequisites:
  - forms
filament: Callout
---

Content components display notices, images and text among fields without submitting a value.

## Usage

```rust,standalone_crate {title="src/admin/resources/orders.rs" preview="An order form with a shipping-address warning for United States deliveries and a muted reminder that the total includes shipping."}
# use app::*;
use halogen::Status;
use halogen::form::{Callout, DateTimePicker, Form, Select, TextInput, field, prime};
use halogen::table::{Table, TextColumn};

use crate::models::{Customer, Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            Callout::new("Check the shipping address")
                .description("Confirm the state and ZIP code before buying a shipping label.")
                .status(Status::Warning)
                .visible_when(field(Order::shipping_country).eq("United States")),
            TextInput::new(Order::number).prefix("#").required().unique(),
            Select::relationship(Order::customer_id, Customer::name).required(),
            TextInput::new(Order::total).prefix("$").required().min_value(0.0),
            prime::Text::new("The total includes shipping."),
            TextInput::new(Order::shipping_country).required().max_length(100),
            DateTimePicker::new(Order::placed_at).required(),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).searchable(),))
    }
}
# fn main() {}
```

**Binds to:** no stored column. Expressions and actions use the containing form's model. **Compiles only on:** content implementing that form's component trait.

The callout follows the declared shipping-country field. To display a record attribute rather than fixed text, use an [entry](../infolists/index.md).

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Heading](#new) | `Callout::new` | Text | Name the notice. |
| [Description](#description) | `description` | Text | Explain it. |
| [Status](#status) | `status` | `Status` | Supply status color and icon. |
| [Icon](#icon) | `icon` | `Icon` | Override the icon. |
| [Color](#color) | `color` | `Color` | Override the color. |
| [Footer controls](#footer_actions) | `footer_actions` | `Actions<M>` | Place controls below. |
| [Heading controls](#control_actions) | `control_actions` | `Actions<M>` | Place controls beside the heading. |
| [Empty content](#empty-state) | `EmptyState::new / description / icon` | Text and icon | Explain absent content. |
| [Text content](#primetext) | `prime::Text::new / color` | Text and color | Display fixed text. |
| [Icon content](#primeicon) | `prime::Icon::new / label / color` | Icon, label, color | Display a shape. |
| [Image content](#primeimage) | `prime::Image::new / decorative / width / height` | URL, alternative, pixels | Display an image. |
| [List content](#primeunorderedlist) | `prime::UnorderedList::new` | Strings | Display ordered input as bullets. |
| [Placement and visibility](#placement) | `column_span / column_span_full / column_start / column_order / hidden_on / visible_when / hidden_when` | Responsive values, operation, expression | Place or hide content. |

Child form actions retain their own authorization. [Field basics](../forms/field-basics.md) covers form placement and labels.

## Callouts [#callout]


### Heading [#new]

Give the notice a heading that describes the condition or task.

```rust,standalone_crate {preview="A callout headed Check the shipping address."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Callout::new("Check the shipping address"),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.new).

### Description [#description]

Explain the consequence or next step beneath the heading.

```rust,standalone_crate {preview="A Gift order callout with a reminder to leave the price off the packing slip."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((
        Callout::new("Gift order").description("Leave the price off the packing slip."),
    ))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.description).

### Status [#status]

Choose Info, Success, Warning or Danger. The status supplies an announced meaning as well as its color and icon.

```rust,standalone_crate {preview="An amber warning callout headed Check the shipping address."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Callout::new("Check the shipping address").status(Status::Warning),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.status).

### Icon [#icon]

Override the shape without changing the heading.

```rust,standalone_crate {preview="A Gift order callout with a gift icon before its heading."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Callout::new("Gift order").icon(Icon::Gift),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.icon).

### Color [#color]

Choose a semantic color. A callout without status or color uses gray.

```rust,standalone_crate {preview="A green Gift order callout."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Callout::new("Gift order").color(Color::Success),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.color).

### Footer controls [#footer_actions]

Add typed form actions below the description.

```rust,standalone_crate {preview="A Gift order callout with a Copy number button below its heading."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Callout::new("Gift order").footer_actions(
        Actions::new().add_client(ClientAction::copy("Copy number", Order::number)),
    ),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.footer_actions).

### Heading controls [#control_actions]

Place typed controls at the end of the heading row.

```rust,standalone_crate {preview="A Gift order callout with a Copy number button at the end of the heading row."}
# use app::*;
use crate::models::Order;
use halogen::action::ClientAction;
use halogen::form::*;
use halogen::{Color, Icon, Status};
fn form(form: Form<Order>) -> Form<Order> {
    form.components((Callout::new("Gift order").control_actions(
        Actions::new().add_client(ClientAction::copy("Copy number", Order::number)),
    ),))
}
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.control_actions).

## Empty content [#empty-state]

`EmptyState::new` takes a heading; `description` adds a next step and `icon` identifies the missing content. Use an expression tied to the same form to hide it when content exists:

```rust,standalone_crate {preview="An empty Addresses repeater with an Add to Addresses button above a No address yet panel with a map pin icon."}
# use app::*;
use crate::models::Address;
use halogen::Icon;
use halogen::form::*;
use laravel::db::Json;

#[derive(halogen::Input, serde::Serialize, serde::Deserialize)]
struct CustomerAddressInput {
    addresses: Option<Json<Vec<Address>>>,
}

fn form(form: Form<CustomerAddressInput>) -> Form<CustomerAddressInput> {
    form.components((
        Repeater::new(CustomerAddressInput::addresses).schema(|address: Form<Address>| {
            address.components((
                TextInput::new(Address::label).required(),
                TextInput::new(Address::street).required(),
                TextInput::new(Address::city).required(),
                TextInput::new(Address::country).required(),
            ))
        }),
        EmptyState::new("No address yet")
            .description("Add the address the customer ships to.")
            .icon(Icon::MapPin)
            .visible_when(field(CustomerAddressInput::addresses).blank()),
    ))
}
# fn main() {}
```

[EmptyState API](https://docs.rs/halogen/latest/halogen/form/struct.EmptyState.html).

## Display content


### Text content [#primetext]

`prime::Text::new` displays muted text. `color` selects a semantic treatment.

```rust,standalone_crate {preview="A line of blue text saying refunds go back to the card the customer paid with."}
# use app::*;
# use halogen::form::*;
use halogen::Color;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((

prime::Text::new("Refunds go back to the card the customer paid with.").color(Color::Info)
# ,)) }
# fn main() {}
```

[API](https://docs.rs/halogen/latest/halogen/form/prime/struct.Text.html#method.color).

### Icon content [#primeicon]

`prime::Icon::label` gives an accessible name and tooltip. Without a label the icon is decorative. `color` selects a semantic role.

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
prime::Icon::new(halogen::Icon::Lock).label("Only an admin deletes an order")
# ,)) }
# fn main() {}
```

### Image content [#primeimage]

`prime::Image::new(url, alt)` requires an alternative; `decorative(url)` supplies an empty alternative for an uninformative image. `width` and `height` take CSS-pixel counts. Serve the image from a CSP-permitted origin.

### List content [#primeunorderedlist]

`prime::UnorderedList::new` keeps the supplied strings in order and draws bullets:

```rust,standalone_crate {preview="A bulleted list of two packing steps: check every item against the packing slip, then seal the parcel and print the label."}
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
prime::UnorderedList::new([
    "Check every item against the packing slip.",
    "Seal the parcel and print the label.",
])
# ,)) }
# fn main() {}
```

[Display content API](https://docs.rs/halogen/latest/halogen/form/prime/index.html).

## Placement and visibility [#placement]

Content accepts parent-grid spans, starts and order. `hidden_on` takes an operation, and expression setters follow current form values. A hidden notice is presentation rather than an authorization check for the operation it describes.

## Testing

Request the form and inspect notices and visibility expressions. Use a browser assertion for the visible text; these components write no value:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn an_order_form_opens(app: Application) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;

    app.halogen()
        .edit::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_ok();
    Ok(())
}
```

## See also

- How-to: [Compose sections, columns and tabs](compose.md)
- Reference: [Field basics](../forms/field-basics.md)
- Explanation: [Layout components](index.md)
- Testing: [Test forms](../testing/forms.md)
