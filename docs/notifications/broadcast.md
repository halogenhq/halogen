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

Send a toast to every connected panel page a user has open, without waiting for another visit.

Before you start: [Set up broadcasting](../realtime-and-collaboration/set-up.md) covers the Reverb server, broadcast connection and queue worker.

## Turn broadcasting on

Configure `Panel::broadcasting` and `Panel::database_notifications` on each panel that should receive notification toasts:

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

The unread-count prop subscribes the user's pages to the private channel `halogen-user.{key}`. Only the user with that key may join it. Channel authorization uses the panel's middleware and broadcasting auth route, such as `POST /admin/broadcasting/auth` for a panel at `/admin`.

## Broadcast a notification

Call `Notification::broadcast(&user)` to deliver a [notification](toasts.md#fill-in-a-notification) as a toast with its body and actions. The event also refreshes the user's unread count in [Database notifications](database.md), after any write in flight finishes.

Broadcasting does not store the message. To keep it for a user whose page is closed, [send it to the database](database.md#send-a-notification-to-a-user) before broadcasting:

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

Connected pages show the low-stock toast. The stored warning remains in the bell, and storing before broadcasting lets the refreshed count include it. The two calls are separate deliveries: if broadcasting fails after storage succeeds, the notification remains stored.

The user receives the toast in each connected panel configured for notification delivery, including tabs open on different panels. A closed or disconnected page misses the event.

Before sending, `broadcast` checks action URLs. Relative URLs and the `http`, `https`, `mailto` and `tel` schemes are allowed; an unsafe URL returns an error without broadcasting. A missing broadcast connection or a queue failure also returns an error.

## Send a toast to several users

`broadcast` takes one user. Clone the notification for each recipient:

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

Each admin receives the message on their own private channel. Staff users are excluded by the query.

## Develop without a Reverb server

Delivery uses the application's default broadcast connection and queue. A queued broadcast needs a [queue worker](../production/workers.md).

With `BROADCAST_CONNECTION=log`, the log connection records the message when the job executes. Panel pages connect only when the connection is Reverb, so the log connection produces no browser toast. Database notifications remain available through page loads and polling.

## Test the broadcasts you send

Use `broadcast::fake()` to record broadcast delivery. `BroadcastAssertions`, imported through `halogen::testing::prelude`, checks the recipient and title. This test calls `announce_sold_out` above:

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

The assertion checks the notification addressed to the admin; it does not require a running Reverb server.

## Troubleshooting

### The toast never appears

Check the delivery path in order:

1. The panel configures both `broadcasting()` and `database_notifications::<DatabaseNotification>()`.
2. The default connection is Reverb and the browser can reach the server.
3. A queue worker processes the broadcast jobs.
4. The recipient's page was connected when the event arrived.

[Run realtime in production](../production/realtime.md) covers the server and connection. Store messages in the database when they must survive a closed page.

### `broadcast` returns an error

Inspect the error for an unconfigured broadcast connection, a rejected queue job or an unsafe action URL. Correct that cause before retrying the broadcast.

## See also

- Guide: [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md)
- Guide: [Run long actions in the background](../actions/queued-actions.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
