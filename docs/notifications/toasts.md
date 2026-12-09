---
title: Toasts
description: Show the result of a write with a toast, and give the user links or record actions to follow.
type: how-to
related:
  - actions/results
  - notifications/database
  - notifications/broadcast
  - panels/errors-and-breadcrumbs
  - testing/actions
prerequisites:
  - core-concepts/writes
filament: Notification
---

Show users the result of a write with a toast sent from an action, a resource hook or a handler.

Before you start: [The life of a write](../core-concepts/writes.md) explains when actions and hooks run.

## Show a toast after an action

Return an `ActionResult` from the action's `handle` method. This **Mark as shipped** action confirms which order it shipped:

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

The user sees a success toast titled **Order #… shipped.** `ActionResult::danger` produces a danger toast; `ActionResult::notify` takes a [`Notification`](#fill-in-a-notification) with your choice of content. Resource writes supply their own confirmations: **Created.** after creation and **Saved.** after a save.

## Send a toast from any code in the request

Call `Notification::send()` in a hook, listener, schema page's `submit` method or handler. This product resource warns the user when they save an active product with no stock:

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

After **Save**, the page shows both the warning and **Saved.** Halogen collects the request's toasts in send order and flashes them together to the page the response leads to.

`send` has no visible effect outside a request that leads to a page. For delivery from a queued job, use [Database notifications](database.md) to keep a message for the user, or [Broadcast notifications](broadcast.md) to reach their open pages.

## Fill in a notification

`Notification::new` takes a title and defaults to `Status::Info`. Use its builder methods to set the content and appearance:

| Method | Effect |
|---|---|
| `body("..")` | Shows plain text below the title. |
| `markdown_body("..")` | Shows Markdown, including tables and strikethrough. |
| `status(Status::Success)` | Chooses `Success`, `Warning`, `Danger` or `Info` for the default icon and its color. |
| `icon(Icon::Truck)` | Replaces the status's icon. |
| `icon_color(Color::Primary)` | Replaces the status's icon color. |
| `color(Color::Info)` | Tints the notification's background. |
| `duration(Duration::from_secs(10))`, `persistent()` | [Controls dismissal](#keep-a-toast-until-its-dismissed). |
| `actions([..])` | Adds [links or record actions](#add-actions-to-a-toast) below the body. |

The last call to `body` or `markdown_body` replaces the other body. Halogen renders Markdown on the server and sanitizes the HTML with the same rules as [RichEditor](../forms/rich-editor.md). User-written content cannot inject scripts through it.

```rust,standalone_crate
# use app::*;
# use halogen::{Color, Notification, Status};
# use crate::models::Order;
# fn notify(order: &Order) -> laravel::Result<()> {
Notification::new("Gift order")
    .markdown_body(&format!("Order **#{}** asks for gift wrap.", order.number))
    .status(Status::Info)
    .color(Color::Info)
    .send()
# }
# fn main() {}
```

This toast shows the order number in bold, with an info icon and a tinted background. Screen readers announce danger toasts immediately; other statuses use polite announcements.

## Add actions to a toast

Pass `NotificationAction` values to `Notification::actions`. This function offers to ship an order after its creation:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

fn offer_shipping(order: &Order) -> laravel::Result<()> {
    Notification::new(format!("Order #{} created", order.number))
        .status(Status::Success)
        .actions([
            NotificationAction::new("Ship now")
                .button()
                .run::<OrderResource, MarkAsShipped>(&order.id)?
                .close(),
        ])
        .send()
}
# fn main() {}
```

The toast shows a shipping button. Picking it posts to the record action's endpoint and closes the toast.

`NotificationAction::new` takes the label and derives its name in kebab case. Actions look like links by default. Use `button()` or `icon_button()` to change their appearance, and `icon`, `color` or `tooltip` to customize the [action trigger](../actions/placing-actions.md).

| Method | Effect |
|---|---|
| `url(url)` | Opens a URL. |
| `open_url_in_new_tab()` | Opens the URL in another tab. |
| `run::<R, A>(&key)?` | Runs resource `R`'s record action `A` without a modal. |
| `close()` | Dismisses the notification when the user picks the action. |
| `mark_as_read()`, `mark_as_unread()` | Changes a stored notification's read state in the database drawer. |

A link or an action with neither a URL nor a run dismisses the toast automatically. A record action leaves it visible unless you call `close()`. Halogen uses these controls for [undo](../actions/undo.md) buttons too.

A run goes through the record action's endpoint, including the resource scope, authorization, visibility and disabled checks, [password confirmation](../users-and-access/password-confirmation.md) and [rate limit](../actions/rate-limits.md). The response carries the action's result and redirect. The compiler requires `A: Action<R, Input = ()>` because the notification collects no input. Register `A` in the resource's `record_actions`; an unlisted action returns `404`. Building the run URL fails if the resource's panel isn't registered.

Notification URLs must be relative or use `http`, `https`, `mailto` or `tel`. An unsafe action URL makes `send` fail without flashing the notification. The renderer also omits actions with unsafe URLs.

## Keep a toast until it's dismissed

Call `persistent()` when the user should have time to follow a link:

```rust,standalone_crate {preview="A success toast titled Price list ready, with a Download link and a close button."}
# use app::*;
# use halogen::{Notification, NotificationAction, Status};
# fn notify(url: String) -> laravel::Result<()> {
Notification::new("Price list ready")
    .status(Status::Success)
    .persistent()
    .actions([NotificationAction::new("Download").url(url)])
    .send()
# }
# fn main() {}
```

The **Price list ready** toast stays until the user dismisses it or picks **Download**. For a timed toast, use `duration` instead. Without either setting, the renderer supplies the timeout.

## Show toasts from your own components

Call `toast` from `@halogenhq/react` with the notification's title and status:

```tsx {title="resources/js/components/stock-counter.tsx"}
import { toast } from '@halogenhq/react';

export function confirmRecount(product: string) {
    void toast({ status: 'success', title: `${product} recounted` });
}
```

The confirmation joins the panel's toast stack and uses the same appearance and placement as server-sent notifications.

## Place the toasts

Set `Panel::notifications_position` to choose an edge and alignment:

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

`NotificationsPosition` accepts `TopStart`, `TopCenter`, `TopEnd`, `BottomStart`, `BottomCenter` and `BottomEnd`. The default is `BottomEnd`. Start and end follow the writing direction; alignment applies from the `sm` breakpoint upward. Bottom toasts sit above a form's sticky action bar so **Save** remains accessible. The toast region has the accessible name **Notifications** in the panel's language.

## Word the toasts of failed requests

Set `Panel::error_notification` to supply the title and body for an HTTP error status:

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

A failed save keeps the form and shows an error toast. The renderer also handles failures outside the panel's handlers, including `405`, `413` and `503` responses. The example changes the `413` message; it does not set an upload limit.

A policy denial or another error with a user-facing message keeps that message. Server errors use the panel's configured wording or a generic failure message. With `APP_DEBUG` enabled, their toast body includes the error detail and its source location when available. Invalid input uses field errors instead. Configuring a non-error status or `422` fails the boot check.

Call `without_error_notifications()` to disable this handling. Failed saves render an error page, expired pages return the framework's `403` with `X-CSRF-Error: token-mismatch`, and requests refused before the panel's handlers use Inertia's error dialog. [Error pages and breadcrumbs](../panels/errors-and-breadcrumbs.md) describes error pages.

## Troubleshooting

### The send fails: "a notification's action opens a relative URL"

```text
the `open` action of the notification `Ready` opens `javascript:alert(1)`: a notification's action opens a relative URL, or one whose scheme is `http`, `https`, `mailto` or `tel`
```

Replace the unsafe URL with a resource's `url`, a `ListUrl`, or an address using one of the allowed schemes.

### A run under a toast answers 404

Check that the resource lists the action in `record_actions` and that the URL identifies a record within the user's resource scope.

## See also

- Guide: [Show the result](../actions/results.md)
- Reference: [`Action` and `ActionDefinition`](../actions/reference.md)
- Testing: [Test actions](../testing/actions.md)
