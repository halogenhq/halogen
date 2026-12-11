---
title: "Content: Callout, EmptyState and prime components"
description: Components that show a notice, a placeholder, text, an icon, an image or a list among a form's fields, and write nothing.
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

Content components place notices, text and other display elements among a form’s inputs. They submit no values.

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

The warning appears when **Shipping country** is **United States** and disappears when that field changes to another country. The expression reads a field declared in the form. To display a record value rather than fixed text, use an [entry](../infolists/index.md).

## Options

Use [grid placement](grid-and-flex.md#column_span) to arrange content beside inputs, and [expressions](../forms/expressions.md) to follow the form’s values:

| Method | Takes | Does |
|---|---|---|
| `column_span`, `column_span_full`, `column_start`, `column_order` | `Responsive` | Its place in its grid, as a [`Grid`'s components](grid-and-flex.md#column_span) |
| `hidden_on` | `Operation` | Leaves it off a page |
| `visible_when`, `hidden_when` | `Expression` | Shows or hides it as the form's values change (see [expressions](../forms/expressions.md)) |

## Callout

A callout combines a heading, description, optional status and action rows:

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the callout under its heading |
| [`description`](#description) | `impl Into<String>` | Text under the heading |
| [`status`](#status) | `Status` | Its color and icon, which screen readers announce |
| [`icon`](#icon), [`color`](#color) | `Icon`, `Color` | Replaces the status's icon or color |
| [`footer_actions`](#footer_actions) | `Actions<M>` | Form actions under the description |
| [`control_actions`](#control_actions) | `Actions<M>` | Form actions at the end of the heading's row |

### `new`

`Callout::new` sets the heading.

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

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.new)

### `description`

`description` places supporting text beneath the heading.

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

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.description)

### `status`

`status` chooses `Status::Info`, `Success`, `Warning` or `Danger`. It supplies a color and icon, and screen readers announce the status before the heading.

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

[`status` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.status)

### `icon`

`icon` replaces the status icon.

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

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.icon)

### `color`

`color` replaces the status color. Without either setting a callout uses gray.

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

[`color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.color)

### `footer_actions`

`footer_actions` places [form actions](../forms/form-actions.md) beneath the description.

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

[`footer_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.footer_actions)

### `control_actions`

`control_actions` places [form actions](../forms/form-actions.md) at the end of the heading row.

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

[`control_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.control_actions)

[`Callout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html)

## EmptyState

`EmptyState` explains missing content and gives the user a next step. `new` sets the heading, `description` adds supporting text and `icon` appears above it. This form starts with no addresses:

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

The panel has a dashed border and centered content. Its [expression](../forms/expressions.md) reads the repeater in the same form, so adding an address hides the prompt.

[`EmptyState` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.EmptyState.html)

## Prime components

The `halogen::form::prime` module supplies individual pieces of display content.

### `prime::Text`

`prime::Text` draws muted text. Set `color` to use a semantic `Color`:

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

### `prime::Icon`

Give `prime::Icon` a `label` for its accessible name and tooltip. An unlabelled icon is decorative to assistive technology. `color` sets its semantic color:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
prime::Icon::new(halogen::Icon::Lock).label("Only an admin deletes an order")
# ,)) }
# fn main() {}
```

### `prime::Image`

`prime::Image::new(url, alt)` requires a text alternative and a URL your application serves. `decorative(url)` uses an empty alternative for an image carrying no information. Images fill their column unless `width` sets a CSS-pixel width; `height` sets a height.

### `prime::UnorderedList`

`prime::UnorderedList` draws strings as bullets in their supplied order:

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

[`prime` on docs.rs](https://docs.rs/halogen/latest/halogen/form/prime/index.html)

## Testing

Request the page to check schema construction, then assert notice text and expressions in a browser. Content writes no form value. [Test forms](../testing/forms.md) describes the page helpers.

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

- Reference: [Form actions](../forms/form-actions.md), which callouts hold
- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- How-to: [Show, hide and disable fields](../forms/expressions.md)
- Reference: [Entry basics](../infolists/entry-basics.md), for values of the record in a form
