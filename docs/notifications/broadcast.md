---
title: Broadcast notifications
description: Deliver notification toasts to a user’s open panel pages and refresh their unread count through broadcasting.
type: how-to
related:
  - notifications/database
  - notifications/toasts
  - realtime-and-collaboration/set-up
  - production/realtime
  - testing/events-and-notifications
prerequisites:
  - realtime-and-collaboration
filament: Broadcast notifications
---

Deliver a toast to a user’s connected panel pages without waiting for a visit.

Before you start: [Set up broadcasting](../realtime-and-collaboration/set-up.md) explains the Reverb server, broadcast connection and queue worker.

## Turn broadcasting on

Enable `Panel::broadcasting` and `Panel::database_notifications` on each panel that receives notification toasts:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::{DatabaseNotification, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .broadcasting()
}
# fn main() {}
```

The unread-count prop subscribes the user’s pages to the private `halogen-user.{key}` channel. Only that user may join it. Channel authorization runs through the panel’s middleware and broadcasting auth route, such as `POST /admin/broadcasting/auth` for `/admin`.

## Broadcast a notification

Use `Notification::broadcast(&user)` to deliver a [notification](toasts.md#fill-in-a-notification) with its body and actions. The event also refreshes the user’s [database notification](database.md) unread count after any write in flight finishes.

Broadcasting does not store messages. To retain one for a user whose page is closed, [store it](database.md#send-a-notification-to-a-user) before broadcasting:

```rust,standalone_crate {title="src/admin/stock.rs"}
# use app::*;
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::ProductResource;
use crate::models::{Product, User};

/// Tells `admin` that `product` has five units or fewer left, at once and in their bell.
pub async fn tell_low_stock(admin: &User, product: &Product) -> laravel::Result<()> {
    let url = ProductResource::url(ResourcePage::Edit(&product.slug))?;
    let low = Notification::new(format!("{} is running low", product.name))
        .body(format!("{} left in stock.", product.stock))
        .status(Status::Warning)
        .icon(Icon::Package)
        .actions([NotificationAction::new("Restock").url(url).mark_as_read()]);
    low.clone().send_to_database(admin).await?;
    low.broadcast(admin).await
}
# fn main() {}
```

Build the same content from literal values to see its appearance:

```rust,standalone_crate {preview="The broadcast notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."}
# use app::*;
use halogen::{Icon, Notification, NotificationAction, Status};

fn low_stock_notification() -> Notification {
    Notification::new("Pulse Sport Earbuds is running low")
        .body("5 left in stock.")
        .status(Status::Warning)
        .icon(Icon::Package)
        .actions([
            NotificationAction::new("Restock")
                .url("/admin/products/pulse-sport-earbuds/edit")
                .mark_as_read(),
        ])
}
# fn main() {}
```

The preview shows the broadcast content as a toast. Connected pages display that low-stock warning. Storage keeps it in the bell; storing first lets the refreshed count include it. These are separate deliveries, so a broadcast failure after storage leaves the stored notification intact.

The user receives the toast in every connected panel configured for delivery, including tabs on different panels. Closed or disconnected pages miss the event.

`broadcast` checks action URLs before sending. Relative URLs and the `http`, `https`, `mailto` and `tel` schemes are allowed. An unsafe URL, missing connection or queue failure returns an error.

## Send a toast to several users

`broadcast` accepts one user. Clone the notification for each recipient:

```rust,standalone_crate {title="src/admin/stock.rs"}
# use app::*;
use halogen::{Notification, Status};

use crate::models::{Product, Role, User};

/// Tells every admin who has the panel open that `product` sold out.
pub async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    for admin in &admins {
        sold_out.clone().broadcast(admin).await?;
    }
    Ok(())
}
# fn main() {}
```

Each admin receives the message on their private channel. The query excludes staff. The message’s danger status looks like this:

```rust,standalone_crate {preview="The broadcast notification shown as a danger toast titled Pulse Sport Earbuds sold out."}
# use app::*;
use halogen::{Notification, Status};

fn sold_out_notification() -> Notification {
    Notification::new("Pulse Sport Earbuds sold out").status(Status::Danger)
}
# fn main() {}
```

## Develop without a Reverb server

Delivery uses the default broadcast connection and queue. Queued broadcasts need a [queue worker](../production/workers.md).

With `BROADCAST_CONNECTION=log`, the log connection records the message when its job runs. Panel pages connect only to Reverb, so this connection shows no browser toast. Database notifications still work through page loads and polling.

## Test the broadcasts you send

Record delivery with `broadcast::fake()`. `BroadcastAssertions` from `halogen::testing::prelude` checks the recipient and title. This test calls `announce_sold_out`:

```rust,no_run,test_harness {title="tests/stock.rs"}
use app::models::{Product, User};
use halogen::testing::prelude::*;
use laravel::broadcast;
use laravel::testing::prelude::*;
# use app::models::Role;
# use halogen::{Notification, Status};
# async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
#     let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
#     let sold_out = Notification::new(format!("{} sold out", product.name))
#         .status(Status::Danger);
#     for admin in &admins {
#         sold_out.clone().broadcast(admin).await?;
#     }
#     Ok(())
# }

#[laravel::test]
async fn the_admins_see_a_product_sell_out(_app: Application) -> laravel::Result<()> {
    let broadcasts = broadcast::fake();
    let admin = User::factory().create().await?;
    let product = Product::factory().create().await?;

    announce_sold_out(&product).await?;

    let title = format!("{} sold out", product.name);
    broadcasts.assert_notification_broadcast(&admin, &title);
    Ok(())
}
```

The assertion checks the notification addressed to the admin without requiring a Reverb server.

## Troubleshooting

### The toast never appears

Check the delivery path in order:

1. The panel enables `broadcasting()` and `database_notifications::<DatabaseNotification>()`.
2. Reverb is the default connection and the browser can reach it.
3. A queue worker processes broadcast jobs.
4. The recipient’s page was connected when the event arrived.

[Run realtime in production](../production/realtime.md) covers the server and connection. Store messages when they must survive a closed page.

### `broadcast` returns an error

Inspect the error for an unconfigured connection, rejected queue job or unsafe action URL. Correct the reported cause before retrying.

## See also

- Guide: [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md)
- Guide: [Run long actions in the background](../actions/queued-actions.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
