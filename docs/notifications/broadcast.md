---
title: Broadcast notifications
description: Show a notification as a toast in every panel page a user has open, the moment it happens, and refresh their bell's count.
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

Show a notification as a toast in each page of the panel that a user has open, as soon as it's sent, without waiting for their next visit.

Before you start: the panel must broadcast, through a Reverb server. [Set up broadcasting](../realtime-and-collaboration/set-up.md) covers the server, the connection and the queue worker that delivers broadcasts.

## Turn broadcasting on

`broadcasting()` makes the panel broadcast its writes and listen for each user's notifications:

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

Each page that a logged-in user has open subscribes to their own private channel, `halogen-user.{key}`, which only the user whose key it is may join. The panel authorizes it at `POST /admin/broadcasting/auth`, behind its own middleware.

## Broadcast a notification

`broadcast(&user)` sends a [`Notification`](toasts.md#fill-in-a-notification) to that channel. Each open page of a panel that broadcasts shows it as a toast, with its body and actions, and refreshes the count of the user's [bell](database.md).

A page that is closed misses a broadcast. A notification that must wait for the user goes to their bell too. Shop's `tell_low_stock`, which [Database notifications](database.md#send-a-notification-to-a-user) stores in the bell, does both: the toast reaches the admin at once if they're at work in the panel, and the bell keeps it if they aren't:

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

Store it first and broadcast it second, so the bell's refreshed count includes it.

What Halogen guarantees:

- **Only its user sees it.** The notification travels on the user's private channel, which the panel lets no one else join.
- **Every panel the user has open shows it.** A user with two panels open in two tabs gets the toast in both, as long as each panel broadcasts.
- **Unsafe links never leave the server.** `broadcast` fails, and sends nothing, when one of the notification's actions opens a URL outside the `http`, `https`, `mailto` and `tel` schemes. It also fails when the application's broadcast connection isn't configured or the queue refuses the job.

## Send a toast to several users

`broadcast` takes one user. Loop over the users to reach each of them:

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

## Develop without a Reverb server

Broadcasts go through the application's default broadcast connection and its queue, so a [queue worker](../production/workers.md) delivers them. With any connection other than Reverb's, as with `BROADCAST_CONNECTION=log` in development or in tests, the pages connect to nothing. `broadcast` still succeeds, the log connection records the message, and no toast appears. The bell keeps refreshing its count on its timer, so a notification also sent to the database still shows there.

## Test the broadcasts you send

Laravel for Rust's `broadcast::fake()` records what a test broadcasts, and `BroadcastAssertions` from `halogen::testing::prelude` asserts that a notification reached its user. This test calls `announce_sold_out` from above:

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

[Test events, notifications and realtime](../testing/events-and-notifications.md) covers the rest.

## Troubleshooting

### The toast never appears

Check, in order:

- the panel calls `broadcasting()`;
- the default broadcast connection is Reverb's, and the browser reaches the Reverb server, which [Run realtime in production](../production/realtime.md) covers;
- a queue worker runs, since broadcasts go through the queue;
- the user had the page open when the notification was sent. A closed page misses it, so send it to the database as well.

### `broadcast` returns an error

The broadcast connection isn't configured, the queue refused the job, or an action's URL has a scheme other than `http`, `https`, `mailto` or `tel`. The error names which.

## See also

- Guide: [Database notifications](database.md)
- Guide: [Set up broadcasting](../realtime-and-collaboration/set-up.md)
- Guide: [Keep lists, records and widgets live](../realtime-and-collaboration/live-data.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
