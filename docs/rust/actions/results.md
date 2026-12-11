---
title: Return an action's result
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

Report what an action accomplished, send the user to the next task or return a file. A handler returns `ActionResult`; start with [Write an action](write-an-action.md) for the handler and access checks.

## Pick the kind of result

| Result | User sees |
|---|---|
| `success(title_or_notification)` | Success toast |
| `danger(title_or_notification)` | Danger toast |
| `notify(notification)` | Toast preserving its status |
| `none()` | No action toast |
| `download(download)` | A file |
| `partial(completed, incomplete)` | A warning describing partial work |

Choose a result after the work completes. A success constructor doesn't perform or commit a write. Return an application error with `?` when the transaction must roll back.

## Write a toast with buttons

Pass a `Notification` when a title alone doesn't explain the outcome:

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

Notification styling, duration, body formatting and button options belong to [Notification options](../notifications/reference.md). An action result uses the same notification builder as other deliveries.

## Run an action from a toast

Use a typed notification button to offer the next operation:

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

`NotificationAction::run::<R, A>` builds the record action URL. Following it repeats the action's authorization. It doesn't reuse the authority of the action that created the toast.

## Choose a destination

Add `redirect(url)` to the result for an Inertia visit. Use `redirect_external(url)` for a full page load and `open_in_new_tab()` to retain the current page. Unsafe redirect schemes are refused. Prefer the resource's typed URL helpers to assembling panel paths.

A list redirect can retain the originating list query. This keeps the team's search and filters while returning them to their work.

## Hand the user a file

Declare `downloads()` on a record action and return the framework's download:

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

The initial action request obtains a short-lived download link. Following it runs the handler and repeats access checks, password confirmation and throttling. The link belongs to the user and resource. Queued actions cannot use this result.

Keep generated files on an appropriate disk and apply the retention described in [generated-file storage](../deployment/files.md).

## Report partial work

Represent completed and incomplete external steps explicitly:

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

`ActionStep::reason` explains an unfinished step. This is useful when an external carrier accepted a shipment but a later operation failed. A warning cannot undo an external request; arrange retries and idempotency in application code.

## Return application data

`data(value)` adds serializable data beside the result. `data_value()` reads it as JSON or returns its serialization error. Returning data doesn't change the resource's projection or permit otherwise hidden fields.

## See also

- How-to: [Let users undo](undo.md)
- Reference: [Action definitions and results](reference.md)
- Explanation: [The life of a write](../concepts/writes.md)
- Testing: [Test actions](../testing/actions.md)
