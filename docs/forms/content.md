---
title: "Content: Callout, EmptyState and prime components"
description: Components that show a notice, a placeholder, text, an icon, an image or a list among a form's fields, and write nothing.
type: reference
related:
  - forms/form-actions
  - forms/section-and-fieldset
  - forms/conditions
  - infolists/index
prerequisites:
  - forms
filament: Callout
---

Content components display notices, empty states and individual visual elements among fields without submitting values.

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

The warning appears when **Shipping country** is **United States** and disappears when that field changes to another country. The condition reads a field declared in the form. To display a record value rather than fixed text, use an [entry](../infolists/index.md).

## Options

Content uses [grid placement](grid-and-flex.md#column_span) to sit among fields and [conditions](conditions.md) to respond to their values:

| Method | Takes | Does |
|---|---|---|
| `column_span`, `column_span_full`, `column_start`, `column_order` | `Responsive` | Its place in its grid, as a [`Grid`'s components](grid-and-flex.md#column_span) |
| `hidden_on` | `Operation` | Leaves it off a page |
| `visible_when`, `hidden_when` | `Condition` | Shows or hides it as the form's values change (see [conditions](conditions.md)) |

## Callout

A `Callout` groups a notice heading with supporting text, an optional status and action rows:

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the callout under its heading |
| [`description`](#description) | `impl Into<String>` | Text under the heading |
| [`status`](#status) | `Status` | Its color and icon, which screen readers announce |
| [`icon`](#icon), [`color`](#color) | `Icon`, `Color` | Replaces the status's icon or color |
| [`footer_actions`](#footer_actions) | `Actions<M>` | Form actions under the description |
| [`control_actions`](#control_actions) | `Actions<M>` | Form actions at the end of the heading's row |

### `new`

`Callout::new` sets the notice heading.

[`new` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.new)

### `description`

`Callout::description` places explanatory text below the heading.

[`description` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.description)

### `status`

`Callout::status` selects `Status::Info`, `Success`, `Warning` or `Danger`. Each status supplies an icon and color, and screen readers announce it before the heading.

[`status` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.status)

### `icon`

`Callout::icon` selects an icon in place of the status icon.

[`icon` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.icon)

### `color`

`Callout::color` selects a color in place of the status color. A callout with neither option uses gray.

[`color` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.color)

### `footer_actions`

`Callout::footer_actions` places a [form-action](form-actions.md) row below the description.

[`footer_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.footer_actions)

### `control_actions`

`Callout::control_actions` places actions at the end of the heading row. The following callout instead uses a footer row for its copy action:

```rust,standalone_crate {preview="A blue Gift order callout with an info icon, a note to leave the price off the packing slip and a Copy number button."}
# use app::*;
# use halogen::form::*;
use halogen::Status;
use halogen::action::ClientAction;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((

Callout::new("Gift order")
    .description("Leave the price off the packing slip.")
    .status(Status::Info)
    .footer_actions(
        Actions::new().add_client(ClientAction::copy("Copy number", Order::number)),
    )
# ,)) }
# fn main() {}
```

[`control_actions` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html#method.control_actions)

[`Callout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html)

## EmptyState

Use `EmptyState` to explain missing content and the next step the user can take:

| Method | Takes | Does |
|---|---|---|
| `new` | `impl Into<String>` | Creates it under its heading |
| `description` | `impl Into<String>` | Text under the heading |
| `icon` | `Icon` | An icon above the heading |

This example displays an address prompt while the customer's address list is blank:

```rust,standalone_crate {preview="An empty state in a bordered panel with a map pin icon, the heading No address yet and a prompt to add a primary address."}
# use app::*;
# use halogen::form::*;
use halogen::Icon;
# use crate::models::Customer;
# fn form(form: Form<Customer>) -> Form<Customer> { form.components((

EmptyState::new("No address yet")
    .description("Add the address the customer ships to, and mark it primary.")
    .icon(Icon::MapPin)
    .visible_when(field(Customer::addresses).blank())
# ,)) }
# fn main() {}
```

`EmptyState::new` supplies the heading. `description` explains the next step, and `icon` draws an icon above the heading. The component occupies a centered panel with a dashed border.

[`EmptyState` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.EmptyState.html)

## Prime components

For individual pieces of display content, use the types in `halogen::form::prime`.

### `prime::Text`

`prime::Text` displays a line in muted text. Its `color` option chooses a `Color` instead:

```rust,standalone_crate {preview="A line of blue text on an order’s form saying refunds go back to the card the customer paid with."}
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

`prime::Icon` draws an icon with an optional color. Give it a `label` to supply an accessible name and tooltip. Without a label, assistive technology treats it as decorative:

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

`prime::Image::new(url, alt)` requires a text alternative. Use `decorative(url)` when an image conveys no information. Images fill their column unless `width` sets a width in CSS pixels; `height` can set the height:

```rust,standalone_crate
# use app::*;
# use halogen::form::*;
# use crate::models::Order;
# fn form(form: Form<Order>) -> Form<Order> { form.components((
prime::Image::new("/images/packing.png", "A parcel with the packing slip on top")
    .width(320)
# ,)) }
# fn main() {}
```

### `prime::UnorderedList`

`prime::UnorderedList` renders the supplied strings as bullets in declaration order:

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

A page request checks that the form schema builds. Content submits no value, so use browser assertions for the notice text and its conditional visibility. [Test forms](../testing/forms.md) explains page requests.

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

- Reference: [Form actions](form-actions.md), which callouts hold
- Reference: [`Section`, `Fieldset` and `Group`](section-and-fieldset.md)
- How-to: [Show, hide and disable fields](conditions.md)
- Reference: [Entry basics](../infolists/entry-basics.md), for values of the record in a form
