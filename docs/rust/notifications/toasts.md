---
title: Show a toast
description: Send request feedback to the next panel page, choose toast placement and configure failed-request messages.
type: how-to
related:
  - notifications/reference
  - actions/results
  - notifications/database
  - notifications/broadcast
prerequisites:
  - concepts/writes
filament: Notification
---

A toast tells the panel user what their request did. Return an action result or call `Notification::send` during the request.

Before you start, read [The life of a write](../concepts/writes.md). Use [Notification options](reference.md) for message content and action controls.

## Return feedback from an action

An action returns `ActionResult::success` after its write succeeds. This order action checks the shipping ability before updating the order:

```rust,standalone_crate {title="src/admin/actions/mark_as_shipped.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct MarkAsShipped;

impl Action<OrderResource> for MarkAsShipped {
    type Input = ();

    fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::Truck)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!("Order #{} shipped.", order.number)))
    }
}
# fn main() {}
```

The title identifies the shipped order. `ActionResult::danger` produces a danger message; `ActionResult::notify` accepts a complete `Notification`. Resource creation and saving supply **Created.** and **Saved.** feedback.

## Send feedback from a hook or handler

Call `Notification::send()` when your code needs an additional message. Shop can warn when an active product has no stock:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
# use halogen::form::{Form, TextInput};
# use halogen::table::{Table, TextColumn};
use halogen::{Notification, Status};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl ProductResource {
#     fn form(form: Form<Product>) -> Form<Product> {
#         form.components((TextInput::new(Product::name),))
#     }
#     fn table(table: Table<Product>) -> Table<Product> {
#         table.columns((TextColumn::new(Product::name),))
#     }
    async fn after_save(product: &Product, _user: &User) -> laravel::Result<()> {
        if product.status == ProductStatus::Active && product.stock == 0 {
            Notification::new(format!("{} is out of stock", product.name))
                .body("The store shows it as sold out until you restock it.")
                .status(Status::Warning)
                .send()?;
        }
        Ok(())
    }
}
# fn main() {}
```

The warning appears alongside the resource's save confirmation. Each successful send adds to the request's `toasts` array in send order; later sends preserve earlier messages.

The send validates action URLs before adding anything. It returns an error for an unsafe URL. Without an Inertia request leading to a page, the send has no visible effect. Background work should use [database delivery](database.md) or [broadcast delivery](broadcast.md).

## Place the messages

Set `Panel::notifications_position` on the panel that receives the messages:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{NotificationsPosition, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .notifications_position(NotificationsPosition::TopCenter)
}
# fn main() {}
```

Choose `TopStart`, `TopCenter`, `TopEnd`, `BottomStart`, `BottomCenter` or `BottomEnd`. The default is `BottomEnd`; start and end follow the writing direction. Alignment applies from the `sm` breakpoint. Bottom messages leave room for the sticky form action bar.

The toast region is labelled **Notifications** in the panel's language. Danger messages receive immediate screen-reader announcements; the other statuses use polite announcements.

## Word failed-request messages

Configure a title and body for an HTTP error status with `Panel::error_notification`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use laravel::http::StatusCode;

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).error_notification(
        StatusCode::PAYLOAD_TOO_LARGE,
        "Too large to save",
        "Attach product photos under 5 MB.",
    )
}
# fn main() {}
```

This changes the `413` message; it doesn't set the upload limit. Failed saves retain their input and show feedback. Validation failures produce field errors. Policy denial messages retain their wording, while server errors use configured or generic wording. With `APP_DEBUG`, details can include a source location.

Boot rejects a non-error status and `422` for this configuration. `without_error_notifications()` disables the handling: failed saves can render error pages, and requests refused before panel handling use Inertia's error dialog. See [Handle errors](../panels/errors.md) for the page behaviour.

## Check delivery and follow-up actions

Use the [action assertions](../testing/actions.md) to check the flashed title and status after a write. Test the failure path with denied authorization and invalid input too. A notification action invokes the resource endpoint under that endpoint's scope and authorization; the toast doesn't bypass them.

For a missing message, check that the response leads to a panel page. For a notification action returning `404`, check the resource's `record_actions` registration and the record's scope.


## See also

- Reference: [Notification options](reference.md)
- How-to: [Show the result](../actions/results.md)
- Testing: [Test actions](../testing/actions.md)
