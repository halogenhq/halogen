---
title: Show the result
description: Return action toasts, notification buttons, redirects, downloads, partial-work reports and data for API clients.
type: how-to
related:
  - notifications/toasts
  - notifications/database
  - actions/undo
  - actions/reference
prerequisites:
  - actions
filament: Action
---

Tell users what an action accomplished, take them to the next task or return a file through the handler's `ActionResult`.

Before you start: [Write an action](write-an-action.md) shows the handler that returns these results.

## Pick the kind of result

| Result | Presentation |
|---|---|
| `ActionResult::success(title_or_notification)` | Success toast |
| `ActionResult::danger(title_or_notification)` | Danger toast |
| `ActionResult::notify(notification)` | Toast with the notification's status |
| `ActionResult::none()` | No action toast |
| `ActionResult::download(download)` | File saved by the browser; see [downloads](#hand-the-user-a-file) |
| `ActionResult::partial(completed, incomplete)` | Warning listing completed and incomplete steps; see [partial work](#report-partial-work) |

Combine a toast with navigation using `redirect` or `redirect_external`. To offer a reversal, add [`undo::<A>()`](undo.md#undo-with-another-action).

## Write a toast with buttons

Build a `Notification` when a title alone is insufficient. This cancellation toast names the order and links to its customer:

```rust,standalone_crate {title="src/admin/actions/cancel_order.rs"}
# use app::*;
# use halogen::{Action, ActionDefinition};
# use laravel::auth::Access;
# use crate::admin::resources::OrderResource;
# use crate::models::User;
use halogen::{ActionResult, Notification, NotificationAction, ResourcePage};

use crate::admin::resources::CustomerResource;
use crate::models::{Order, OrderStatus};

# #[derive(Action)]
# pub struct CancelOrder;
# impl Action<OrderResource> for CancelOrder {
#     type Input = ();
#     fn definition(definition: ActionDefinition<Order, ()>) -> ActionDefinition<Order, ()> {
#         definition
#     }
#     async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
#         Ok(Access::allow())
#     }
async fn handle(
    order: &mut Order,
    _user: &User,
    _input: (),
) -> laravel::Result<ActionResult> {
    order.update().status(OrderStatus::Cancelled).await?;
    let customer = CustomerResource::url(ResourcePage::Edit(&order.customer_id))?;
    Ok(ActionResult::success(
        Notification::new(format!("Order #{} cancelled.", order.number))
            .body("Let the customer know why.")
            .persistent()
            .actions([NotificationAction::new("Open customer").url(customer)]),
    ))
}
# }
# fn main() {}
```

| Method | Sets |
|---|---|
| `body` | Plain body text |
| `markdown_body` | Markdown body with tables and strikethrough, rendered and sanitized on the server |
| `status` | `Success`, `Warning`, `Danger` or the default `Info`, including the status icon and its color |
| `icon`, `icon_color` | An explicit icon and icon color |
| `color` | A tinted background in a panel color |
| `duration` | Time before automatic dismissal |
| `persistent` | Keep the toast until dismissed |
| `actions` | Links or record-action buttons below the body |

`body` and `markdown_body` replace each other; the last call wins. Markdown keeps the rich editor's allowed elements and link schemes, so user content cannot inject script. [Toasts](../notifications/toasts.md) covers notifications from other handlers, and [Database notifications](../notifications/database.md) covers the bell.

## Run an action from a toast

Use `NotificationAction::run::<R, A>(&key)?` to call a record action. After receiving payment, offer **Mark as shipped** directly in the toast:

```rust,standalone_crate {title="src/payments.rs"}
# use app::*;
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

fn payment_cleared(order: &Order) -> laravel::Result<()> {
    Notification::new(format!("Order #{} is paid", order.number))
        .status(Status::Success)
        .actions([NotificationAction::new("Mark as shipped")
            .button()
            .run::<OrderResource, MarkAsShipped>(&order.number)?
            .close()])
        .send()
}
# fn main() {}
```

The request uses the action's endpoint and passes the same [scope, authorization and run checks](write-an-action.md#what-a-run-checks) as its row trigger. Refusal leaves the record unchanged and shows the reason. The action must have `Input = ()`, which the compiler checks. It must also be registered on `R`; otherwise the endpoint returns `404`.

Notification actions start from a label and default to links. `button()` and `icon_button()` change that presentation. Their behavior options are:

| Method | Behavior |
|---|---|
| `url` | Follow a relative URL or an `http`, `https`, `mailto` or `tel` URL; unsafe schemes prevent sending |
| `open_url_in_new_tab` | Open the link in another tab |
| `run::<R, A>` | Post to the record action without collecting input |
| `close` | Dismiss the toast when selected |
| `mark_as_read`, `mark_as_unread` | Change a database notification's read state when selected |

## Send the user elsewhere

Without navigation options, the user returns to the originating page. Choose a destination with:

| Method | Navigation |
|---|---|
| `.redirect(url)` | Inertia visit, such as the [phone order's edit page](modals.md#split-the-modal-into-steps) |
| `.redirect_external(url)` | Full page load |
| `.open_in_new_tab()` | Open the redirect destination separately and keep the current page with its toast |

Returning to the originating list preserves its search, filters and page. Full loads and separate tabs accept relative URLs or `http`, `https`, `mailto` and `tel`. An unsafe scheme fails the run with `500`. Build panel destinations with [resource URL helpers](../resources/linking.md).

## Hand the user a file

Declare `downloads()` on a record action, then return a `laravel::http::Download`. The warehouse can download a packing slip from an order:

```rust,standalone_crate {title="src/admin/actions/download_packing_slip.rs"}
# use app::*;
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;
use laravel::http::Download;

use crate::admin::resources::OrderResource;
use crate::models::{Order, OrderItem, Product, User};

#[derive(Action)]
pub struct DownloadPackingSlip;

impl Action<OrderResource> for DownloadPackingSlip {
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition
            .label("Packing slip")
            .icon(Icon::Download)
            .downloads()
    }

    async fn authorize(_user: &User, _order: &Order) -> laravel::Result<Access> {
        Ok(Access::allow())
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        let items = OrderItem::query()
            .filter(OrderItem::order_id.eq(order.id))
            .get()
            .await?;
        let mut slip = format!(
            "Order,{}\nShip to,{}\n\nQuantity,SKU\n",
            order.number, order.shipping_country
        );
        for item in items {
            let product = Product::query()
                .filter(Product::id.eq(item.product_id))
                .first()
                .await?;
            let sku = product
                .map(|product: Product| product.sku)
                .unwrap_or_default();
            slip.push_str(&format!("{},{sku}\n", item.quantity));
        }
        let name = format!("packing-slip-{}.csv", order.number);
        Ok(ActionResult::download(Download::new(name, slip)))
    }
}
# fn main() {}
```

`Download::new` sends existing bytes. `stream` and `try_stream` generate output while sending it. The panel uses two requests because an Inertia response cannot save a browser file:

1. The submission authorizes the action and validates its input. It returns a signed link valid once, for five minutes, for this user.
2. Following that link reloads and authorizes the record, applies the rate limit, calls `handle` and sends the file. The modal closes and no toast follows.

A reused link or another user's request returns `404`. A bulk action declaring `downloads()` prevents boot. Returning a download from an ineligible action fails with `500`.

[Nested resource](../resources/nested-resources.md) actions also fail downloads with `500` because the download URL lacks their parent record. For selected-record exports, `ExportBulkAction` uses the [export endpoint](../resources/exports.md).

## Report partial work

Report external steps separately when some succeed before another fails, such as charging an order before its carrier refuses a label:

```rust,standalone_crate {title="src/admin/actions/ship_with_carrier.rs"}
# use app::*;
use halogen::ActionResult;
use halogen::action::ActionStep;

fn label_refused() -> ActionResult {
    ActionResult::partial(
        ["Charged the card"],
        [ActionStep::new("Printed the shipping label")
            .reason("The carrier's service is down")],
    )
}
# fn main() {}
```

`ActionResult::partial` takes completed and incomplete steps. Each can be a label or an `ActionStep` with a reason. The warning toast reads **Done in part** and lists both groups, including failure reasons.

## Return data with the result

Attach serializable application data with `.data(value)`, such as `ActionResult::success("Order shipped.").data(order.shipped_at)`. The [MCP server](../ai-and-apis/mcp-tools.md) and [HTTP API](../ai-and-apis/http-api.md) return it alongside the outcome. Panel toasts, navigation and downloads do not display this data. Serialization failure fails the run with `500`.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Toasts](../notifications/toasts.md)
- Reference: [`ActionResult`](reference.md#actionresult)
- Testing: [Test actions](../testing/actions.md)
