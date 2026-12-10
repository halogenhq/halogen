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

Tell users the result of a write with a toast from an action, resource hook or handler.

Before you start: [The life of a write](../core-concepts/writes.md) explains when hooks and actions run.

## Show a toast after an action

Return an `ActionResult` from `handle`. This **Mark as shipped** action confirms the order it shipped:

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

The result shows a success toast titled **Order #… shipped.** Use `ActionResult::danger` for a danger toast or `ActionResult::notify` for a [`Notification`](#fill-in-a-notification) with other content. Resource writes provide **Created.** after creation and **Saved.** after a save.

## Send a toast from any code in the request

Call `Notification::send()` from a hook, listener, handler or schema page’s `submit` method. This product hook warns about saving an active product with no stock:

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

The response after **Save** shows the warning together with **Saved.** Halogen collects toasts in send order and flashes them together to the page the response leads to.

`send` has no visible effect outside a request that leads to a page. From a queued job, use [Database notifications](database.md) to retain the message or [Broadcast notifications](broadcast.md) to reach open pages.

## Fill in a notification

`Notification::new` takes the title and defaults to `Status::Info`. Build the notification separately when several callers share its content:

```rust,standalone_crate {preview="An info toast titled Saved."}
# use app::*;
use halogen::Notification;

fn saved_notification() -> Notification {
    Notification::new("Saved.")
}
# fn main() {}
```

Use these methods to configure the notification:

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

### Status

`Status::Success` confirms completion:

```rust,standalone_crate {preview="A success toast titled Order #10263 shipped."}
# use app::*;
use halogen::{Notification, Status};

fn notification() -> Notification {
    Notification::new("Order #10263 shipped.").status(Status::Success)
}
# fn main() {}
```

`Status::Warning` calls attention to a condition:

```rust,standalone_crate {preview="A warning toast titled Pulse Sport Earbuds is out of stock."}
# use app::*;
use halogen::{Notification, Status};

fn notification() -> Notification {
    Notification::new("Pulse Sport Earbuds is out of stock").status(Status::Warning)
}
# fn main() {}
```

`Status::Danger` reports failure:

```rust,standalone_crate {preview="A danger toast titled Order #10263 could not be shipped."}
# use app::*;
use halogen::{Notification, Status};

fn notification() -> Notification {
    Notification::new("Order #10263 could not be shipped").status(Status::Danger)
}
# fn main() {}
```

Danger toasts use immediate screen-reader announcements. Other statuses use polite announcements.

### Body and background

`body` places plain text beneath the title:

```rust,standalone_crate {preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."}
# use app::*;
use halogen::Notification;

fn stock_notification() -> Notification {
    Notification::new("Stock received")
        .body("Added 20 units of Pulse Sport Earbuds.")
}
# fn main() {}
```

`markdown_body` supports Markdown, including tables and strikethrough. `color` tints the background:

```rust,standalone_crate {preview="An info-tinted Gift order toast with order number #10263 in bold in its body."}
# use app::*;
use halogen::{Color, Notification, Status};

fn gift_notification() -> Notification {
    Notification::new("Gift order")
        .markdown_body("Order **#10263** asks for gift wrap.")
        .status(Status::Info)
        .color(Color::Info)
}
# fn main() {}
```

The last `body` or `markdown_body` call replaces the other body. Halogen renders Markdown on the server and sanitizes its HTML with the [RichEditor](../forms/rich-editor.md) rules, preventing scripts in user-written content.

### Icon

`icon` replaces the status icon:

```rust,standalone_crate {preview="An Order #10263 shipped toast with a truck icon."}
# use app::*;
use halogen::{Icon, Notification};

fn shipping_notification() -> Notification {
    Notification::new("Order #10263 shipped").icon(Icon::Truck)
}
# fn main() {}
```

`icon_color` replaces its color:

```rust,standalone_crate {preview="An Order #10263 shipped toast with a primary-colored truck icon."}
# use app::*;
use halogen::{Color, Icon, Notification};

fn shipping_notification() -> Notification {
    Notification::new("Order #10263 shipped")
        .icon(Icon::Truck)
        .icon_color(Color::Primary)
}
# fn main() {}
```

## Add actions to a toast

Pass `NotificationAction` values to `Notification::actions`. Actions appear as links unless configured as buttons:

```rust,standalone_crate {preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

fn order_notification() -> Notification {
    Notification::new("Order #10263 created")
        .status(Status::Success)
        .actions([
            NotificationAction::new("View order").url("/admin/orders/10263"),
            NotificationAction::new("Dismiss").button().close(),
        ])
}
# fn main() {}
```

For a record action, build the endpoint from the resource and action types. This function offers to ship an order after creation:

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

Picking **Ship now** posts to the record action’s endpoint and closes the toast.

`NotificationAction::new` takes a label and derives a kebab-case name. Use `button()` or `icon_button()` for another appearance. `icon`, `color` and `tooltip` configure the [action trigger](../actions/placing-actions.md).

| Method | Effect |
|---|---|
| `url(url)` | Opens a URL. |
| `open_url_in_new_tab()` | Opens the URL in another tab. |
| `run::<R, A>(&key)?` | Runs resource `R`'s record action `A` without a modal. |
| `close()` | Dismisses the notification when the user picks the action. |
| `mark_as_read()`, `mark_as_unread()` | Changes a stored notification's read state in the database drawer. |

A link, or an action with neither a URL nor a run, dismisses the toast automatically. A record action keeps it visible unless it sets `close()`. [Undo](../actions/undo.md) buttons use these controls too.

Runs enforce the resource scope, authorization, visibility, disabled state, [password confirmation](../users-and-access/password-confirmation.md) and [rate limit](../actions/rate-limits.md). The response includes the action’s result and redirect. The compiler requires `A: Action<R, Input = ()>` because the notification collects no input. List the action in the resource’s `record_actions`; otherwise it returns `404`. Building a run URL fails when the resource’s panel is unregistered.

URLs must be relative or use `http`, `https`, `mailto` or `tel`. An unsafe action URL makes `send` fail without flashing anything. The renderer also omits unsafe URLs.

## Keep a toast until it's dismissed

Use `persistent()` to leave time for the user to follow a link:

```rust,standalone_crate {preview="A success toast titled Price list ready with a Download link and a close button."}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

fn price_list_notification() -> Notification {
    Notification::new("Price list ready")
        .status(Status::Success)
        .persistent()
        .actions([NotificationAction::new("Download").url("/admin/price-list.csv")])
}
# fn main() {}
```

The toast remains until the user dismisses it or picks **Download**. To close a toast after a set time, use `duration`:

```rust,standalone_crate
# use app::*;
use std::time::Duration;

use halogen::Notification;

fn saved_notification() -> Notification {
    Notification::new("Saved.").duration(Duration::from_secs(10))
}
# fn main() {}
```

This toast closes after ten seconds. The renderer supplies the timeout when neither method is set.

## Show toasts from your own components

Call `toast` from `@halogenhq/react` with the title and status:

```tsx {title="resources/js/components/stock-counter.tsx"}
import { toast } from '@halogenhq/react';

export function confirmRecount(product: string) {
    void toast({ status: 'success', title: `${product} recounted` });
}
```

This confirmation uses the panel’s toast stack, appearance and placement.

## Place the toasts

Choose an edge and alignment with `Panel::notifications_position`:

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

`NotificationsPosition` accepts `TopStart`, `TopCenter`, `TopEnd`, `BottomStart`, `BottomCenter` and `BottomEnd`, which is the default. Start and end follow the writing direction. Alignment takes effect from the `sm` breakpoint upward. Bottom toasts sit above the sticky form action bar so **Save** stays accessible. The toast region’s accessible name is **Notifications** in the panel’s language.

## Word the toasts of failed requests

Set an HTTP error status’s title and body with `Panel::error_notification`:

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

Failed saves retain the form and show an error toast. The renderer also handles failures outside panel handlers, including `405`, `413` and `503`. This example configures the `413` message; upload limits are separate.

Policy denials and other errors with user-facing messages retain their wording. Server errors use the panel’s wording or a generic failure message. With `APP_DEBUG`, the body includes error details and a source location when available. Invalid input produces field errors. Configuring a non-error status or `422` fails boot.

`without_error_notifications()` disables this handling. Failed saves render an error page; expired pages return the framework’s `403` with `X-CSRF-Error: token-mismatch`. Requests refused before the panel handlers use Inertia’s error dialog. [Error pages and breadcrumbs](../panels/errors-and-breadcrumbs.md) describes error pages.

## Troubleshooting

### The send fails: "a notification's action opens a relative URL"

```text
the `open` action of the notification `Ready` opens `javascript:alert(1)`: a notification's action opens a relative URL, or one whose scheme is `http`, `https`, `mailto` or `tel`
```

Replace the unsafe address with a resource’s `url`, a `ListUrl` or a URL using an allowed scheme.

### A run under a toast answers 404

Check that `record_actions` includes the action and the URL identifies a record within the user’s resource scope.

## See also

- Guide: [Show the result](../actions/results.md)
- Reference: [`Action` and `ActionDefinition`](../actions/reference.md)
- Testing: [Test actions](../testing/actions.md)
