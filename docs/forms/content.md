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

Content components place notices, placeholders, text, icons, images and lists among form fields without writing values.

![An order's form with a yellow callout, "This order has shipped", above its fields, and a gray line of text under the total](/previews/forms/content.png)

## Usage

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

This warning appears when the order has shipped. Use an [entry](../infolists/index.md) when displaying a record value within the form.

## Options

All content components support [grid placement](grid-and-flex.md#column_span) and form-value [conditions](conditions.md):

| Method | Takes | Does |
|---|---|---|
| `column_span`, `column_span_full`, `column_start`, `column_order` | `Responsive` | Its place in its grid, as a [`Grid`'s components](grid-and-flex.md#column_span) |
| `hidden_on` | `Operation` | Leaves it off a page |
| `visible_when`, `hidden_when` | `Condition` | Shows or hides it as the form's values change (see [conditions](conditions.md)) |

## Callout

Callouts combine a heading, description and optional status:

| Method | Takes | Does |
|---|---|---|
| [`new`](#new) | `impl Into<String>` | Creates the callout under its heading |
| [`description`](#description) | `impl Into<String>` | Text under the heading |
| [`status`](#status) | `Status` | Its color and icon, which screen readers announce |
| [`icon`](#icon), [`color`](#color) | `Icon`, `Color` | Replaces the status's icon or color |
| [`footer_actions`](#footer_actions) | `Actions<M>` | Form actions under the description |
| [`control_actions`](#control_actions) | `Actions<M>` | Form actions at the end of the heading's row |

### `new`

Creates the notice with its heading.

### `description`

Adds text beneath the heading.

### `status`

Sets `Status::Info`, `Success`, `Warning` or `Danger`, supplying a color and icon. Assistive technology announces the status before the heading.

### `icon`

Overrides the status icon.

### `color`

Overrides the status color. Without a status or explicit color, the callout is gray.

### `footer_actions`

Places a [form-action](form-actions.md) row beneath the description.

### `control_actions`

Places actions at the end of the heading row.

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

Empty states explain an absence and what the user can do about it:

| Method | Takes | Does |
|---|---|---|
| `new` | `impl Into<String>` | Creates it under its heading |
| `description` | `impl Into<String>` | Text under the heading |
| `icon` | `Icon` | An icon above the heading |

This placeholder appears until the customer has an address:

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

`new` sets its heading, `description` adds supporting text and `icon` places an icon above it.

[`EmptyState` on docs.rs](https://docs.rs/halogen/latest/halogen/form/struct.EmptyState.html)

## Prime components

The `halogen::form::prime` module supplies individual display elements.

### `prime::Text`

Displays a line of text. It is muted unless `color` specifies a `Color`.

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

Displays an icon with an optional color. `label` gives it an accessible name and tooltip; without a label it is decorative.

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

Displays an image at its column width, or at `width` and `height` in CSS pixels. `new(url, alt)` requires alternative text. `decorative(url)` explicitly opts out of an accessible description.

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

Displays supplied text items as a bulleted list in their declared order.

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

Open the form to check that its schema builds. Content has no submitted value; use browser assertions for notices and conditional display. [Test forms](../testing/forms.md) covers page requests.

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
