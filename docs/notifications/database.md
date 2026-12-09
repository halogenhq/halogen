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

Keep messages for a user behind a bell with an unread count, including low-stock warnings and export results.

Before you start: [Toasts](toasts.md) introduces the content and actions shared by all notification delivery methods.

## Add the bell to the panel

Generate the notification model and migration, then migrate the database:

```sh
laravel halogen:install --notifications
laravel migrate
```

The generated model uses `#[halogen::database_notification]` to implement the notification store:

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

The `user_id` column matches the user's key type. Its foreign key deletes the user's notifications when the user is deleted. Register the model with `Panel::database_notifications`:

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

The panel's topbar shows a bell with the logged-in user's unread count. Each store query is scoped to that user's key. Requests to mark or remove another user's notification return `404` without changing it.

Notifications belong to users across [tenants](../panels/tenancy.md). The bell shows the same messages in each tenant; a notification's URL determines which tenant a link opens.

## Send a notification to a user

Build a [`Notification`](toasts.md#fill-in-a-notification) and call `send_to_database` to store it immediately. This function tells an admin about a low-stock product and links to its edit page:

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

The bell keeps the warning until the admin removes it. **Restock** marks it read and opens the product.

To reach several users through the queue, pass a slice to Laravel for Rust's `notification::to`:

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

A `Notification` uses the `halogen::Database` channel. Queuing inside a database transaction waits for commit; a rollback discards the queued delivery. Run a [queue worker](../production/workers.md) unless the queue executes jobs during dispatch.

Immediate and queued delivery reject unsafe action URLs before storing a notification. Relative URLs and the `http`, `https`, `mailto` and `tel` schemes are allowed. Store errors also propagate to the caller.

## Add the bell to a notification of your own

Add a `#[via(halogen::Database)]` method to an application's notification type. Return the `halogen::Notification` that the bell should display:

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

The model's `#[halogen::database_notification(user = User)]` attribute makes `User` a recipient of this channel. [Laravel for Rust's notifications](https://laravel.com/rust/docs/0.x/notifications.md) describes sending these notification types and combining channels.

## Read, act on and clear notifications

Opening the bell loads the user's notifications, most recent first, in batches of 20 as they scroll. Each item shows an icon, title, body, relative time and actions. The drawer fills the screen below the `sm` breakpoint, and long words wrap within it.

Users can mark individual messages read or unread, remove them, mark all read or clear the list. These changes appear immediately in the drawer and unread count. A failed request rolls them back and shows an error toast.

[Notification actions](toasts.md#add-actions-to-a-toast) use the same links and record-action endpoints as toasts. In the drawer, `mark_as_read()` and `mark_as_unread()` finish their request before a same-tab link opens or a record action runs. A link to another tab opens immediately while the read-state request proceeds. Picking a link closes the drawer; a run closes it when its action has `close()`.

Queued exports and imports use the bell for completion messages and download links. [Discussions](../realtime-and-collaboration/discussions.md) use it to notify mentioned users.

## Refresh the unread count

The count loads with each page and polls every 30 seconds. Set `database_notifications_polling_interval` to change the timer:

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

Polling pauses while a write is in flight. A poll that finds a higher count announces it to screen readers. The open drawer reloads its list when the count rises.

An interval below one millisecond fails the boot check. `without_database_notifications_polling()` disables the timer. [Broadcast notifications](broadcast.md) can refresh the count through a live event, including when polling is disabled.

## Move the bell

Set `database_notifications_position` to place the bell above the sidebar's user menu:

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

A collapsed sidebar shows the icon with an accessible label that includes the count. Panels with [top navigation or without navigation](../panels/navigation.md) place the bell in the topbar. Panels without a topbar place it in the sidebar.

To open the drawer from your own component, call `openDatabaseNotifications` from `@halogenhq/core`:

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

This opens the same drawer as the bell. It has no effect in a panel without database notifications.

## Prune old notifications

Schedule a model query to remove messages after their read date. This task deletes notifications read more than 90 days ago:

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

Unread messages remain in the table. [Laravel for Rust's scheduling](https://laravel.com/rust/docs/0.x/scheduling.md) describes registering and running scheduled tasks.

## Test the notifications you send

Use `notification::fake()` to record delivery without storing notifications. Import `DatabaseNotificationAssertions` through `halogen::testing::prelude` to assert on the recipients and content. This test exercises `tell_sold_out` above:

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

The assertions check that the admin receives a sold-out message and the staff user receives none.

## Troubleshooting

### The bell doesn't show

Check that the panel registers `database_notifications::<DatabaseNotification>()`. If the unread-count query fails, Halogen reports the error and renders the page without the bell. Inspect the application log and run [`halogen:doctor`](../production/doctor.md) to check for a missing table, then run the migrations.

### A notification doesn't arrive

For queued delivery, check that the transaction committed and the queue worker is running. For either delivery method, inspect the returned error for an unsafe action URL or a store failure.

## See also

- Guide: [Run long actions in the background](../actions/queued-actions.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
- Reference: [Console commands](../reference/commands.md)
