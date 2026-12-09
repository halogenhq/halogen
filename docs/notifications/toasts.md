---
title: Toasts
description: Tell the user how a write went with a toast, from an action, a hook or any handler, with links and record actions under it.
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

Show the user a toast after a write: a title, a body, a status, and links or record actions under it, from wherever your code runs during the request.

Before you start: [The life of a write](../core-concepts/writes.md) explains where actions and hooks run, and [Show the result](../actions/results.md) covers what an action's result does besides its toast.

## Show a toast after an action

An action's `handle` returns an `ActionResult`, and its toast comes from it. Shop's **Mark as shipped** confirms the order it shipped:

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

    async fn handle(order: &mut Order, _user: &User, _input: ()) -> laravel::Result<ActionResult> {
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

`ActionResult::success` shows a success toast, `ActionResult::danger` a danger toast for a run that did none of what the user asked, and `ActionResult::notify` any [`Notification`](#fill-in-a-notification) you built. The panel's own writes toast in the same way: a save shows "Saved.", a create "Created.".

## Send a toast from any code in the request

`Notification::send()` adds a toast to the page that the response leads to, from anywhere in the request: a resource's hook, a listener, a schema page's `submit`, a handler of your own. The page shows every toast that the request sent, in the order they were sent, so a hook's toast appears beside the save's own.

Shop warns whoever saves an active product with no stock left that the store shows it sold out:

```rust,standalone_crate {title="src/admin/resources/products.rs"}
# use app::*;
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Notification, Status};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required(),
            TextInput::new(Product::stock).required().min_value(0),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns((TextColumn::new(Product::name), TextColumn::new(Product::stock)))
    }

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

After **Save**, the edit page shows "Saved." and the warning side by side.

`send` shows a toast only when the request's response leads to a page. Anywhere else, such as in a queued job, no page would show it, so `send` does nothing there. To reach a user outside a request, store the notification in their [bell](database.md) or [broadcast](broadcast.md) it.

## Fill in a notification

A toast is a `Notification`. `Notification::new` starts one from a title, with the `Info` status, and these methods fill it in:

| Method | Gives the notification |
|---|---|
| `body("..")` | Text under the title, shown as written. |
| `markdown_body("..")` | Markdown under the title, with GitHub's tables and strikethrough. |
| `status(Status::Success)` | Its status, `Success`, `Warning`, `Danger` or `Info`, which sets its icon and the icon's color. |
| `icon(Icon::Truck)`, `icon_color(Color::Primary)` | An icon, and its color, in place of the status's. |
| `color(Color::Info)` | A background tinted in one of the panel's colors, so a toast that matters stands out from the stack. |
| `duration(Duration::from_secs(10))` | How long the toast shows before it closes on its own. |
| `persistent()` | A toast that stays until the user closes it. |
| `actions([..])` | [Links and record actions](#add-actions-to-a-toast) under the body. |

`body` and `markdown_body` replace each other, so whichever is called last wins. The server renders a Markdown body into HTML that keeps only the elements and link schemes that a [rich editor's](../forms/rich-editor.md) content keeps, so a body built from what users wrote, such as a customer's note, can't run script in the panel:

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

A danger toast is announced at once to screen readers, interrupting what they were reading. The other toasts wait their turn.

## Add actions to a toast

`actions([..])` places `NotificationAction`s under the body. Each starts from its label, whose kebab case gives its name, and shows as a link unless `button()` or `icon_button()` asks otherwise. `icon`, `color` and `tooltip` shape it as they shape any [action's trigger](../actions/placing-actions.md).

When a member of the team creates an order by hand, Shop's toast offers to ship it at once:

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
                .run::<OrderResource, MarkAsShipped>(&order.number)?
                .close(),
        ])
        .send()
}
# fn main() {}
```

What each action does comes from these methods:

| Method | Does |
|---|---|
| `url(url)` | Opens a link. |
| `open_url_in_new_tab()` | Opens the link in another tab, and keeps the panel's page open. |
| `run::<R, A>(&key)?` | Runs the record action `A` of the resource `R` on the record with that key, without a modal. |
| `close()` | Closes the toast once the user picks the action. |
| `mark_as_read()`, `mark_as_unread()` | Marks a [database notification](database.md) as read or unread before the link opens or the run is sent. |

Picking a link, or an action with neither a URL nor a run, closes the toast in any case. After a run, the toast stays unless the action says `close()`.

What Halogen checks:

- **A run goes through the action's every check.** `run::<R, A>` posts to the record action's own endpoint, `/admin/orders/{key}/actions/mark-as-shipped`, so the run meets the resource's scope, the action's `authorize`, `visible` and `disabled`, its [password confirmation](../users-and-access/password-confirmation.md) and its [rate limit](../actions/rate-limits.md). It answers with the action's own toast and redirect. A user whom the action refuses on that record gets the refusal's toast, and the record stays as it was.
- **A run takes no input.** A notification has no modal, so the compiler accepts only an action of `R` whose `type Input` is `()`. `A` must be one of the actions that `R` lists, or its endpoint answers `404`. `run` fails when the panel of `R`'s users isn't registered.
- **A link opens only safe URLs.** A URL that is neither relative nor of the `http`, `https`, `mailto` or `tel` scheme makes `send` fail and show nothing, and the renderer leaves such an action out as well.

The panel's own toasts use the same buttons to offer an [undo](../actions/undo.md) after an undoable run.

## Keep a toast until it's dismissed

A toast closes on its own after the panel's usual time. `duration` sets another, and `persistent()` keeps the toast until the user closes it, for a result with a link they should not miss:

```rust,standalone_crate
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

## Show toasts from your own components

Your own components push to the same stack with `toast` from `@halogenhq/react`, which takes the shape of a notification:

```tsx {title="resources/js/components/stock-counter.tsx"}
import { toast } from '@halogenhq/react';

export function confirmRecount(product: string) {
    void toast({ status: 'success', title: `${product} recounted` });
}
```

A component can open the [database notifications'](database.md) drawer too, with `openDatabaseNotifications()` from `@halogenhq/core`.

## Place the toasts

Toasts stack at the bottom of the window, at its end from the `sm` breakpoint up, which is the right edge in a left-to-right language, in a region that screen readers know as Notifications. On a create or edit page, they rise above the form's sticky bar of buttons, so **Save** stays in reach. `notifications_position` moves them to the top or the bottom edge, at its start, center or end, which follow the writing direction:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{NotificationsPosition, Panel};

use crate::models::User;
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).notifications_position(NotificationsPosition::TopCenter)
}
# fn main() {}
```

`NotificationsPosition` has `TopStart`, `TopCenter`, `TopEnd`, `BottomStart`, `BottomCenter` and `BottomEnd`, the default.

## Word the toasts of failed requests

A save that fails stays on its form and shows a toast rather than an error page. So does a request that the server refuses before the panel sees it: a method the route doesn't accept (`405`), a body over the limit (`413`), or a timeout (`503`). `error_notification` words a status's toast in your terms, as Shop does to tell its team how large a product photo may be:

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

An error that carries a message for the user, such as a policy's refusal, keeps its message. A server error's toast says only that the save failed. With `APP_DEBUG` on, it adds the error's message and the file, line and column it came from, so you find it without opening a log. The panel fails to boot when the status isn't an error, or is `422`, whose fields show their own errors.

`without_error_notifications()` turns these toasts off. Each failure then renders as it would without them: a failed save as the error page, an expired page as the framework's `403` with its `X-CSRF-Error: token-mismatch` header, and a refused request in Inertia's error dialog. [Error pages and breadcrumbs](../panels/errors-and-breadcrumbs.md) covers the pages.

## Troubleshooting

### A toast from a job never shows

`send` shows a toast on the page that the request's response leads to. A queued job has no such page. Send the notification [to the database](database.md) or [broadcast](broadcast.md) it instead.

### The send fails: "a notification's action opens a relative URL"

```text
the `open` action of the notification `Ready` opens `javascript:alert(1)`: a notification's action opens a relative URL, or one whose scheme is `http`, `https`, `mailto` or `tel`
```

An action's URL has a scheme that could run script. Build the URL with a resource's `url` or `ListUrl`, or another `http` or `https` address.

### A run under a toast answers 404

The action isn't among those that the resource lists in `record_actions`. Add it there, or run it on the resource that lists it.

## See also

- Guide: [Show the result](../actions/results.md)
- Guide: [Database notifications](database.md)
- Reference: [`Action` and `ActionDefinition`](../actions/reference.md)
- Testing: [Test actions](../testing/actions.md)
