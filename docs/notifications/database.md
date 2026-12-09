---
title: Database notifications
description: Store messages behind a notification bell so users can read, act on and remove them across visits.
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

Keep messages across visits behind a user’s notification bell, including stock warnings and export results.

Before you start: [Toasts](toasts.md) describes the content and actions shared by notification delivery methods.

## Add the bell to the panel

Generate the notification model and migration, then run the migration:

```sh
laravel halogen:install --notifications
laravel migrate
```

The model implements the store through `#[halogen::database_notification]`:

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

Match `user_id` to the user’s key type. Its foreign key deletes notifications when their user is deleted. Register this store on the panel with `Panel::database_notifications`:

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

The topbar displays a bell with the signed-in user’s unread count. Store queries use that user’s key. Attempts to mark or remove another user’s notification return `404` without changing it.

Notifications belong to users across [tenants](../panels/tenancy.md). Each tenant shows the same messages; a message’s URL determines the tenant its link opens.

## Send a notification to a user

Build a [`Notification`](toasts.md#fill-in-a-notification) and call `send_to_database` to store it immediately. This function links an admin to a low-stock product’s edit page:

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

The warning stays in the bell until removed. **Restock** marks it read and opens the product. Its content can also be built independently:

```rust,standalone_crate {preview="The database notification shown as a toast, titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."}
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

The preview shows the notification as a toast. The bell uses the same title, body, icon and action in its drawer.

For queued delivery to several users, pass a slice to Laravel for Rust’s `notification::to`:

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

The sold-out message uses the danger status:

```rust,standalone_crate {preview="The database notification shown as a danger toast titled Pulse Sport Earbuds sold out."}
# use app::*;
use halogen::{Notification, Status};

fn sold_out_notification() -> Notification {
    Notification::new("Pulse Sport Earbuds sold out").status(Status::Danger)
}
# fn main() {}
```

`Notification` uses the `halogen::Database` channel. Delivery queued inside a database transaction waits for commit; rollback discards it. Run a [queue worker](../production/workers.md) unless jobs execute during dispatch.

Both immediate and queued delivery reject unsafe action URLs before storage. Relative URLs and the `http`, `https`, `mailto` and `tel` schemes are allowed. Store errors propagate to the caller.

## Add the bell to a notification of your own

Declare a `#[via(halogen::Database)]` method on an application notification type. Return the `halogen::Notification` the bell should display:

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

For order 10263, the returned content looks like this:

```rust,standalone_crate {preview="The database notification shown as a danger toast titled Order #10263 was cancelled."}
# use app::*;
use halogen::{Notification, Status};

fn cancelled_notification() -> Notification {
    Notification::new("Order #10263 was cancelled").status(Status::Danger)
}
# fn main() {}
```

The model’s `#[halogen::database_notification(user = User)]` attribute makes `User` a recipient of the channel. [Laravel for Rust’s notifications](https://laravel.com/rust/docs/0.x/notifications.md) describes sending these types and combining channels.

## Read, act on and clear notifications

Opening the bell loads the user’s most recent notifications first, in batches of 20 while scrolling. Items show an icon, title, body, relative time and actions. The drawer fills the screen below `sm`, and long words wrap inside it.

Users can mark messages read or unread, remove individual messages, mark all read or clear the list. The drawer and count update immediately. Failed requests roll the changes back and show an error toast.

[Notification actions](toasts.md#add-actions-to-a-toast) use the same URLs and record-action endpoints as toasts. In the drawer, `mark_as_read()` and `mark_as_unread()` complete before a same-tab link opens or a record action runs. A link to another tab opens immediately while the read-state request proceeds. A link closes the drawer; a run closes it when configured with `close()`.

Queued exports and imports send completion messages and download links to the bell. [Discussions](../realtime-and-collaboration/discussions.md) use it for mentions.

## Refresh the unread count

The count loads on each page and polls every 30 seconds. Set another interval with `database_notifications_polling_interval`:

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

Polling pauses during writes. A higher count triggers a screen-reader announcement and reloads the list when the drawer is open.

Intervals below one millisecond fail boot. Disable the timer with `without_database_notifications_polling()`. [Broadcast notifications](broadcast.md) can refresh the count through live events, including with polling disabled.

## Move the bell

Use `database_notifications_position` to place the bell above the sidebar’s user menu:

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

A collapsed sidebar retains the icon and an accessible label containing the count. Panels with [top navigation or without navigation](../panels/navigation.md) put the bell in the topbar. A panel without a topbar puts it in the sidebar.

Your own component can open the drawer with `openDatabaseNotifications` from `@halogenhq/core`:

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

It opens the bell’s drawer and has no effect when the panel has no database notifications.

## Prune old notifications

Schedule a query to remove messages based on their read date. This task deletes those read more than 90 days ago:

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

The task leaves unread messages in the table. [Laravel for Rust’s scheduling](https://laravel.com/rust/docs/0.x/scheduling.md) explains task registration and execution.

## Test the notifications you send

Record delivery without storage with `notification::fake()`. Import `DatabaseNotificationAssertions` from `halogen::testing::prelude` to check recipients and content. This test calls `tell_sold_out`:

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

The assertions require a sold-out message for the admin and none for the staff user.

## Troubleshooting

### The bell doesn't show

Check the panel’s `database_notifications::<DatabaseNotification>()` registration. If the unread-count query fails, Halogen reports the error and omits the bell. Inspect the log, run [`halogen:doctor`](../production/doctor.md) for missing tables and run the migrations.

### A notification doesn't arrive

For queued messages, check the transaction committed and a worker is running. Inspect returned errors for unsafe action URLs or storage failures with either delivery method.

## See also

- Guide: [Run long actions in the background](../actions/queued-actions.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- Reference: [Console commands](../reference/commands.md)
