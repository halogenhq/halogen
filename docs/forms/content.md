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

Content components show something among a form's fields and write nothing: a `Callout` for a notice, an `EmptyState` for what has nothing to show yet, and the prime components for a line of text, an icon, an image or a bulleted list.

![An order's form with a yellow callout, "This order has shipped", above its fields, and a gray line of text under the total](/previews/forms/content.png)

## Usage

An order that has shipped warns the team before they change it:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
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
            Callout::new("This order has shipped")
                .description("The customer has the tracking link. Tell them first.")
                .status(Status::Warning)
                .visible_when(field(Order::status).eq("shipped")),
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

Each content component takes these options of a component's place and visibility:

| Method | Takes | Does |
|---|---|---|
| `column_span`, `column_span_full`, `column_start`, `column_order` | `Responsive` | Its place in its grid, as a [`Grid`'s components](grid-and-flex.md#column_span) |
| `hidden_on` | `Operation` | Leaves it off a page |
| `visible_when`, `hidden_when` | `Condition` | Shows or hides it as the form's values change (see [conditions](conditions.md)) |

A value of the record belongs in an entry, which a form also takes (see [Infolists](../infolists/index.md)).

## Callout

A notice among the fields, with a heading, a description, and a status that sets its color and icon.

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the callout under its heading |
| [`description`](#description) | `impl Into<String>` | Text under the heading |
| [`status`](#status) | `Status` | Its color and icon, which screen readers announce |
| [`icon`](#icon), [`color`](#color) | `Icon`, `Color` | Replaces the status's icon or color |
| [`footer_actions`](#footer_actions) | `Actions<M>` | Form actions under the description |
| [`control_actions`](#control_actions) | `Actions<M>` | Form actions at the end of the heading's row |

### `new`

Creates the callout under a heading.

### `description`

Shows text under the heading.

### `status`

Says what kind of notice it is: `Status::Info`, `Status::Success`, `Status::Warning` or `Status::Danger`, which give it its color and icon. Screen readers announce the status before the heading.

### `icon`

Shows another icon beside the text, rather than the status's.

### `color`

Colors the callout, rather than in the status's color. A callout with neither a status nor a color is gray.

### `footer_actions`

Sets [form actions](form-actions.md) under the description, as a row of `Actions`.

### `control_actions`

Sets form actions at the end of the heading's row.

```rust,standalone_crate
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

[`Callout` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.Callout.html)

## EmptyState

A placeholder for what has nothing to show yet, with a heading, a description and an icon.

| Method | Takes | Does |
|---|---|---|
| `new` | `impl Into<String>` | Creates it under its heading |
| `description` | `impl Into<String>` | Text under the heading |
| `icon` | `Icon` | An icon above the heading |

A customer without an address yet shows what to do, until the team adds one:

```rust,standalone_crate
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

[`EmptyState` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.EmptyState.html)

## Prime components

The primes live in `halogen::form::prime`. Each takes the place and visibility options above.

### `prime::Text`

A line of text, muted unless `color` sets a `Color`.

```rust,standalone_crate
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

An icon, in the muted text's color unless `color` sets one. It is decorative unless `label` says what it means, which assistive technology reads and a tooltip shows.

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

An image, as wide as its column unless `width` and `height` size it in CSS pixels. `prime::Image::new(url, alt)` takes its text alternative, and `prime::Image::decorative(url)` makes one that assistive technology passes over, so no image goes without a decision about it.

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

A bulleted list of lines, such as the checks before an order ships.

```rust,standalone_crate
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

Content writes nothing, so a save never sends it. A test that opens the form checks that it builds. See [Test forms](../testing/forms.md):

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_shipped_order_opens(app: Application) -> laravel::Result<()> {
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
