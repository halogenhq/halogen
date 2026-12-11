---
title: Broadcast a notification
description: Deliver a toast to a user’s connected panel pages and refresh their unread notification count.
type: how-to
related:
  - notifications/database
  - notifications/reference
  - realtime/set-up
  - testing/events-and-notifications
prerequisites:
  - notifications
  - realtime
filament: Broadcast notifications
---

Broadcast a notification when a user should see an event while their panel is open. Store the message too when it must survive a closed page.

Before you start, [set up broadcasting](../realtime/set-up.md) and its queue worker. [Notifications and delivery](index.md) explains the delivery choices.

## Enable reception on the panel

Register database notifications and broadcasting on each receiving panel:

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

The unread-count prop subscribes the page to the private `halogen-user.{key}` channel. Channel authorization admits only that user, through the panel's middleware and broadcast auth route, such as `POST /admin/broadcasting/auth`.

## Send durable and live feedback

`Notification::broadcast(&user)` sends the message through the application's default broadcast connection and queue. To retain the message too, store it before broadcasting a clone:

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

The connected page displays the content as a toast:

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

A live event also refreshes the unread database count after any write in progress finishes. Storing first lets that refresh include the message. The operations are separate: a broadcast failure doesn't undo successful storage.

The recipient receives the event in each connected panel configured for delivery. Closed or disconnected pages miss it. A notification grants no access to the record its link opens.

## Address several recipients

`broadcast` takes one recipient. Query the intended audience and clone the content for each user:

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

The message appears with danger styling:

```rust,standalone_crate {preview="The broadcast notification shown as a danger toast titled Pulse Sport Earbuds sold out."}
# use app::*;
use halogen::{Notification, Status};

fn sold_out_notification() -> Notification {
    Notification::new("Pulse Sport Earbuds sold out").status(Status::Danger)
}
# fn main() {}
```

Each recipient gets a separate private-channel delivery. The admin predicate excludes staff, so test that audience separately from the notification's wording.

## Handle delivery failures

Broadcasting checks action URLs before dispatch. Only relative URLs and `http`, `https`, `mailto` and `tel` schemes are allowed. An unsafe URL, missing connection or queue failure returns an error.

With `BROADCAST_CONNECTION=log`, the connection logs the event when its job runs. Panel pages connect through Reverb; a logged event produces no browser toast. Database messages remain available on subsequent visits or polls. [Run realtime in production](../deployment/realtime.md) covers the server and worker.

## Test the recipient

Use `broadcast::fake()` to record events without a Reverb server. Halogen's testing extension asserts the notification's recipient and title:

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

The test exercises the helper's dispatch. Follow [Test events, notifications and realtime](../testing/events-and-notifications.md) for the remaining assertions.

## Troubleshooting

For a missing toast, check both panel registrations, the browser's Reverb connection, the queue worker and whether the recipient's page was connected at delivery. For an error returned by `broadcast`, inspect the reported connection, queue or action URL failure before retrying.


## See also

- How-to: [Keep database notifications](database.md)
- Reference: [Notification options](reference.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
