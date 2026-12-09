---
title: Show the result
description: End an action's run with a toast, buttons on that toast, a redirect, a file to download, a report of partial work, or data for other clients.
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

Tell the user what a run did, take them where the work continues, or hand them a file, from the `ActionResult` that `handle` returns.

Before you start: [Write an action](write-an-action.md) shows where `handle` returns its result.

## Pick the kind of result

| Result | Shows |
|---|---|
| `ActionResult::success("Order cancelled.")` | A success toast, from a title or from a whole `Notification` |
| `ActionResult::danger("The carrier refused the parcel.")` | A danger toast, for a run that did none of what the user asked |
| `ActionResult::notify(notification)` | The notification, with whatever status it has, such as a warning about something the run came across |
| `ActionResult::none()` | No toast |
| `ActionResult::download(download)` | A file the browser saves while the page stays as it is (see [Hand the user a file](#hand-the-user-a-file)) |
| `ActionResult::partial(completed, incomplete)` | A warning that lists the steps the run finished and those it didn't (see [Report partial work](#report-partial-work)) |

A result then says where the run leads, with `redirect` and its kin, and may offer another action under its toast to [take the run back](undo.md#undo-with-another-action), with `undo::<A>()`.

## Write a toast with buttons

A toast is a `Notification`. `Notification::new` starts one from a title, and its methods fill it in. When the team cancels an order, the toast names the order and offers the customer's page, where they write to the customer:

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

| Method | Gives the notification |
|---|---|
| `body("..")` | Text under the title, shown as written |
| `markdown_body("..")` | Markdown under the title, with GitHub's tables and strikethrough. The server renders it into HTML that keeps only the elements and link schemes a rich editor's content keeps, so a body built from what users wrote can't run script in the panel. |
| `status(Status::Success)` | Its status, `Success`, `Warning`, `Danger` or `Info`, the default, which sets its icon and the icon's color |
| `icon(Icon::..)`, `icon_color(Color::..)` | An icon, and its color, in place of the status's |
| `color(Color::Info)` | A background tinted in one of the panel's colors, so a toast that matters stands out from the stack |
| `duration(duration)` | How long the toast shows before it closes on its own |
| `persistent()` | A toast that stays until the user dismisses it |
| `actions([..])` | Buttons under the body: links, and runs of record actions |

`body` and `markdown_body` replace each other, so the one called last wins. [Toasts](../notifications/toasts.md) shows toasts sent from anywhere in a request, and [Database notifications](../notifications/database.md) the ones that wait in the bell.

## Run an action from a toast

A `NotificationAction` starts from its label, shows as a link unless `button()` or `icon_button()` asks otherwise, and does what one of these methods says:

| Method | Does |
|---|---|
| `url(url)` | Opens a link. A URL that is neither relative nor of the `http`, `https`, `mailto` or `tel` scheme keeps the notification from sending. |
| `open_url_in_new_tab()` | Opens the link in another tab and keeps the panel's page open |
| `run::<R, A>(&key)?` | Runs the record action `A` of the resource `R` on a record, as its own trigger does, without a modal |
| `close()` | Closes the toast once the user picks the action |
| `mark_as_read()`, `mark_as_unread()` | Marks a database notification as read or unread once the user picks the action |

When a customer's payment clears, the toast that says so offers to ship the order in the same click:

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

`run` posts to the action's own endpoint, `/admin/orders/10263/actions/mark-as-shipped`, so the run goes through every step of a [record action's run](write-an-action.md#what-a-run-checks): the resource's scope, `authorize`, `visible` and `disabled`, the password confirmation and the rate limit. A user whom the action refuses gets the refusal's toast, and the record stays as it was. A toast has no modal, so the compiler accepts only an action whose `type Input` is `()`. `R` must list `A`, or its endpoint answers `404`.

## Send the user elsewhere

A run leaves the user on the page they ran it from, unless its result sends them elsewhere:

| Method | Goes |
|---|---|
| `.redirect(url)` | To another page through an Inertia visit, as the [phone order](modals.md#split-the-modal-into-steps) opens the new order's edit page |
| `.redirect_external(url)` | To another site through a full page load, such as a carrier's label printing page |
| `.open_in_new_tab()` | Opens the redirect's URL in another tab, while the current page stays and shows the run's toast |

A redirect to the list the run came from keeps the list's search, filters and page. A full page load or another tab goes only to a URL that is relative or of the `http`, `https`, `mailto` or `tel` scheme. Any other, such as a `javascript:` URL, fails the run with a `500` and leaves the page as it was. [Link to a resource's pages](../resources/linking.md) builds the URLs.

## Hand the user a file

A record action whose definition calls `downloads()` answers with a file, which `ActionResult::download` takes as a `laravel::http::Download`. The warehouse prints a packing slip from an order's row:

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

`Download::new` sends bytes the action holds, and `Download::stream` or `Download::try_stream` writes a file as it's sent. An Inertia visit can't make the browser save a file, so the run takes two requests, as the export does:

1. The trigger's request authorizes the action and validates the modal's input, then answers with a signed link to the file, which works once, within five minutes, for the user who ran the action alone.
2. The browser follows the link and saves the file, while the page stays and the modal closes. The link's request reads the record again, authorizes the action, applies its rate limit, runs `handle` and sends its file. No toast follows a download.

A second visit to the link, or another user's, answers `404`. Only record actions download: a bulk action that declares `downloads()` keeps the panel from booting, and any other kind of action that answers with a file fails its run with a `500`. A [nested resource](../resources/nested-resources.md)'s action can't download either, since the link would name the resource without its parent record, so its run fails with a `500` too. `ExportBulkAction` saves a file of a selection through the [export](../resources/exports.md)'s own endpoint.

## Report partial work

Some actions do useful work before a later step fails, such as an order that's charged but whose label the carrier refuses. A success toast would hide the failure, and a danger toast the work, so `ActionResult::partial(completed, incomplete)` reports the steps. Each step is a label, or an `ActionStep` that gives the reason it didn't finish:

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

The panel shows a warning toast titled **Done in part**, never a success, whose body lists both kinds: "Done: Charged the card. Not done: Printed the shipping label (The carrier's service is down).".

## Return data with the result

`data(value)` adds your application's data to a result, beside what the user sees, as in `ActionResult::success("Order shipped.").data(order.shipped_at)`. It takes any `Serialize` value. The panel's toast, redirect and download never show it, while the clients that read a run's outcome rather than its words, the [MCP server](../ai-and-apis/mcp-tools.md) and the [HTTP API](../ai-and-apis/http-api.md), return it. A value that doesn't serialize fails the run with a `500`.

## See also

- How-to: [Let users undo](undo.md)
- How-to: [Toasts](../notifications/toasts.md)
- Reference: [`ActionResult`](reference.md#actionresult)
- Testing: [Test actions](../testing/actions.md)
