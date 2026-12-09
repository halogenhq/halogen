---
title: Database notifications
description: Keep notifications for each user behind a bell with an unread count, send them from anywhere, and let users read, remove and act on them.
type: how-to
related:
  - notifications/toasts
  - notifications/broadcast
  - testing/events-and-notifications
  - production/doctor
prerequisites:
  - core-concepts/writes
filament: Database notifications
---

Keep messages for a user until they read them, behind a bell that counts the unread ones, such as a product that runs low or an export that finished.

Before you start: a database notification is a [`Notification`](toasts.md#fill-in-a-notification), built as a toast is. [Toasts](toasts.md) covers its methods and actions.

## Add the bell to the panel

The notifications live in a table of your application. `halogen:install --notifications` writes its model and migration:

```sh
laravel halogen:install --notifications
laravel migrate
```

The model is an ordinary model, marked `#[halogen::database_notification]`, which implements the store that the panel reads and writes through:

```rust,standalone_crate {title="src/models/database_notification.rs"}
# mod models {
#     use laravel::auth::{Authenticatable, RememberToken};
#     use laravel::hash::PasswordHash;
#     use laravel::model::model;
#     #[model]
#     #[derive(Authenticatable)]
#     pub struct User {
#         pub id: i64,
#         pub email: String,
#         #[serde(skip)]
#         pub password: PasswordHash,
#         #[serde(skip)]
#         pub remember_token: Option<RememberToken>,
#     }
# }
use halogen::schema::Notification;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A notification that a member of the team keeps behind the panel's bell until they
/// remove it, such as a product that runs low, which `halogen::Database` stores.
#[model(table = "notifications")]
#[halogen::database_notification(user = User)]
pub struct DatabaseNotification {
    pub id: Ulid,
    pub user_id: i64,
    pub data: Json<Notification>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
# fn main() {}
```

`user_id` takes the type of your users' key, and its foreign key deletes a user's notifications with the user. Then register the model on the panel:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::{DatabaseNotification, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel).database_notifications::<DatabaseNotification>()
}
# fn main() {}
```

The bar above each page shows a bell with the count of the user's unread notifications.

## Send a notification to a user

`send_to_database` stores a notification in a user's notifications. Shop tells an admin when a product runs low, with a link to restock it:

```rust,standalone_crate {title="src/admin/stock.rs"}
# use app::*;
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::ProductResource;
use crate::models::{Product, User};

/// Tells `admin` that `product` has five units or fewer left.
pub async fn tell_low_stock(admin: &User, product: &Product) -> laravel::Result<()> {
    let url = ProductResource::url(ResourcePage::Edit(&product.slug))?;
    Notification::new(format!("{} is running low", product.name))
        .body(format!("{} left in stock.", product.stock))
        .status(Status::Warning)
        .icon(Icon::Package)
        .actions([NotificationAction::new("Restock").url(url).mark_as_read()])
        .send_to_database(admin)
        .await
}
# fn main() {}
```

`send_to_database` stores the notification at once. To send to several users, or to wait for the current transaction, queue it with Laravel for Rust's `notification::to`, since a `Notification` is a notification of the `halogen::Database` channel:

```rust,standalone_crate {title="src/admin/stock.rs"}
# use app::*;
use halogen::{Notification, Status};
use laravel::notification;

use crate::models::{Product, Role, User};

/// Tells every admin that `product` sold out.
pub async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    notification::to(admins.as_slice()).queue(sold_out).await?;
    Ok(())
}
# fn main() {}
```

A notification queued inside a write's transaction is stored only when the write commits, and never if it rolls back. A queued notification needs a [queue worker](../production/workers.md) unless the queue runs jobs as they're dispatched.

Both fail, and store nothing, when one of the notification's actions opens a URL outside the `http`, `https`, `mailto` and `tel` schemes. `send_to_database` also fails when the store fails.

## Add the bell to a notification of your own

A notification type of your application, one that already mails or texts its user, adds the bell to its channels with a `#[via(halogen::Database)]` method that returns the `Notification` to store:

```rust,standalone_crate {title="src/notifications/order_cancelled.rs"}
# use app::*;
use halogen::Status;
use laravel::notification;

use crate::models::{Order, User};

pub struct OrderCancelled {
    pub order: Order,
}

#[notification]
impl OrderCancelled {
    #[via(halogen::Database)]
    fn database(&self, _user: &User) -> halogen::Notification {
        halogen::Notification::new(format!("Order #{} was cancelled", self.order.number))
            .status(Status::Danger)
    }
}
# fn main() {}
```

`#[halogen::database_notification(user = User)]` on the model is what lets `User` receive it. [Laravel for Rust's notifications](https://laravel.com/rust/docs/0.x/notifications.md) cover the other channels and how to send.

## Read, act on and clear notifications

The bell opens a drawer of the user's notifications, the newest first, which loads 20 at a time as the user scrolls. Each shows its icon, title, body, how long ago it came, and its actions. There, the user marks each notification read or unread, or removes it, and marks them all read or clears them all. Each change shows at once and is rolled back if its request fails. Below the `sm` breakpoint, the drawer spans the screen's width, and a long word, such as a URL in a title, breaks rather than widening it.

A notification's actions work in the drawer as they do in a [toast](toasts.md#add-actions-to-a-toast). A link opens its URL, and `run::<R, A>(&key)` runs a record action through that action's own endpoint, policy and rate limit. `mark_as_read()` and `mark_as_unread()` mark the notification before the link opens or the run is sent, so leaving the page can't cut the mark short. A link that opens in another tab goes straight away. Picking a link closes the drawer, as does a run whose action says `close()`.

What Halogen guarantees:

- **A user sees only their own.** Every query of the store is filtered by the logged-in user's key. Marking, removing or clearing another user's notification by its ID answers `404` and changes nothing.
- **A notification belongs to its user, not to a tenant.** The bell shows the same notifications under every [tenant](../panels/tenancy.md), and a link that leads under one opens that tenant's page.
- **A failing store doesn't break the page.** A store that fails to count, as when its table is missing, goes to Laravel for Rust's error reporting, and the pages render without the bell. [`halogen:doctor`](../production/doctor.md) names the missing table.

Queued exports and imports tell their user they finished in the same way, with a link to the file, and [discussions](../realtime-and-collaboration/discussions.md) tell the users a message mentions.

## Refresh the unread count

The bell refreshes its count every 30 seconds, never while a save is in flight, and announces a rise to screen readers. Each page load refreshes it too. `database_notifications_polling_interval` sets another interval, and `without_database_notifications_polling()` refreshes the count only as pages load:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use std::time::Duration;

use halogen::Panel;

use crate::models::{DatabaseNotification, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .database_notifications_polling_interval(Duration::from_secs(60))
}
# fn main() {}
```

An interval shorter than a millisecond fails the boot. In a panel that broadcasts, a notification that you also [broadcast](broadcast.md) refreshes the count at once.

## Move the bell

`database_notifications_position(DatabaseNotificationsPosition::Sidebar)` moves the bell from the bar above the page into the sidebar, above the user menu, with the unread count beside it. A collapsed sidebar shows the bell alone, whose label still gives the count. The bell stays in the bar when the [navigation](../panels/navigation.md) is in the bar or left out, and sits in the sidebar of a panel without the bar.

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{DatabaseNotificationsPosition, Panel};

use crate::models::{DatabaseNotification, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .database_notifications_position(DatabaseNotificationsPosition::Sidebar)
}
# fn main() {}
```

Your own components open the drawer as the bell does, with `openDatabaseNotifications()` from `@halogenhq/core`, such as from a widget that says something waits there:

```tsx {title="resources/js/components/low-stock-card.tsx"}
import { openDatabaseNotifications } from '@halogenhq/core';

export function LowStockCard({ count }: { count: number }) {
    return (
        <button type="button" onClick={() => openDatabaseNotifications()}>
            {count} products running low
        </button>
    );
}
```

## Prune old notifications

A notification stays until its user removes it. To keep the table small, delete the read ones after a while from a [scheduled task](https://laravel.com/rust/docs/0.x/scheduling.md), through the model:

```rust,standalone_crate {title="src/console/mod.rs"}
# use app::*;
use laravel::schedule::{self, Schedule};
use laravel::time::ToSpan;

use crate::models::DatabaseNotification;

#[schedule::tasks]
fn schedule(schedule: &mut Schedule) {
    schedule.call(prune_notifications).daily();
}

/// Deletes the notifications read more than 90 days ago.
async fn prune_notifications() -> laravel::Result<()> {
    let cutoff = laravel::now() - 90.days();
    DatabaseNotification::query()
        .filter(DatabaseNotification::read_at.lt(&cutoff))
        .delete()
        .await?;
    Ok(())
}
# fn main() {}
```

## Test the notifications you send

Laravel for Rust's `notification::fake()` records what a test sends, and `DatabaseNotificationAssertions` from `halogen::testing::prelude` asserts on it. This test calls `tell_sold_out` from above:

```rust,no_run,test_harness {title="tests/stock.rs"}
use app::models::{Product, User};
use halogen::Notification;
use halogen::testing::prelude::*;
use laravel::notification;
use laravel::testing::prelude::*;
# use app::models::Role;
# use halogen::Status;
# async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
#     let admins = User::query().filter(User::role.eq(Role::Admin)).get().await?;
#     let sold_out = Notification::new(format!("{} sold out", product.name))
#         .status(Status::Danger);
#     notification::to(admins.as_slice()).queue(sold_out).await?;
#     Ok(())
# }

#[laravel::test]
async fn the_admins_hear_of_a_sold_out_product(_app: Application) -> laravel::Result<()> {
    let notifications = notification::fake();
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let product = Product::factory().create().await?;

    tell_sold_out(&product).await?;

    notifications
        .assert_database_notification_sent::<Notification>(&admin, |sent| {
            sent.title.ends_with("sold out")
        })
        .assert_database_notification_not_sent::<Notification>(&staff);
    Ok(())
}
```

[Test events, notifications and realtime](../testing/events-and-notifications.md) covers the rest.

## Troubleshooting

### The bell doesn't show

The panel has no `database_notifications::<..>()`, or its store failed to count, which the application's error log records. Run `laravel halogen:doctor`, which names a missing table, and `laravel migrate`.

### A notification doesn't arrive

A queued notification waits for its transaction to commit and for a queue worker. A notification whose action opens a URL outside the allowed schemes fails to send and stores nothing.

## See also

- Guide: [Toasts](toasts.md)
- Guide: [Broadcast notifications](broadcast.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- Reference: [Console commands](../reference/commands.md)
