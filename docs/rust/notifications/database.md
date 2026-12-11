---
title: Keep database notifications
description: Store messages behind the notification bell, deliver them immediately or through a queue, and prune read messages.
type: how-to
related:
  - notifications/reference
  - notifications/broadcast
  - testing/events-and-notifications
  - deployment/doctor
prerequisites:
  - notifications
filament: Database notifications
---

Database notifications retain messages across visits so the user can return to an alert or a completed export.

Read [Notifications and delivery](index.md) before choosing storage. [Notification options](reference.md) describes the shared content and actions.

## Register the store

Generate the model and migration, then migrate the database:

```sh
laravel halogen:install --notifications
laravel migrate
```

The model's `#[halogen::database_notification]` attribute implements the store and makes the user a recipient of `halogen::Database`:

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

The user key and `user_id` must have the same type. The generated foreign key removes messages when their user is deleted. Register the model on the panel:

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

The bell shows the signed-in user's unread count. Read, delete and mark operations are restricted to that user; another user's notification returns `404`. Messages belong to a user across tenants, so include the correct tenant in resource URLs.

## Send a notification to a user

Call `Notification::send_to_database` to store the content immediately. This helper links an admin to the product that needs restocking:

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

The stored title, body, icon and action have this appearance when drawn as a toast:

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

The drawer uses the same content. **Restock** marks the stored message read before opening the product. Opening that product still checks the resource policy and scope.

## Queue delivery to several users

Use the framework's notification dispatcher to queue a message for a slice of recipients:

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

The message uses the danger status:

```rust,standalone_crate {preview="The database notification shown as a danger toast titled Pulse Sport Earbuds sold out."}
# use app::*;
use halogen::{Notification, Status};

fn sold_out_notification() -> Notification {
    Notification::new("Pulse Sport Earbuds sold out").status(Status::Danger)
}
# fn main() {}
```

Queued delivery waits for the database transaction to commit; rollback discards it. Run a [queue worker](../deployment/workers.md) for queued jobs. The channel validates action URLs before storage, and storage errors propagate rather than producing a success result.

A framework notification can combine database delivery with its other channels. Return `halogen::Notification` from a method marked `#[via(halogen::Database)]`:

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

For order #10263, that method produces:

```rust,standalone_crate {preview="The database notification shown as a danger toast titled Order #10263 was cancelled."}
# use app::*;
use halogen::{Notification, Status};

fn cancelled_notification() -> Notification {
    Notification::new("Order #10263 was cancelled").status(Status::Danger)
}
# fn main() {}
```

[Laravel for Rust notifications](https://laravel.com/rust/docs/0.x/notifications) describes dispatch and channel composition.

## Read and refresh messages

The bell opens the latest messages first and loads further batches of 20 as the user scrolls. Users can mark one message read or unread, remove it, mark all read or clear the list. Failed optimistic changes roll back and show an error toast.

The unread count loads on visits and polls every 30 seconds. Change the interval on the panel:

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

Polling waits during writes. A count increase announces the change and reloads the open drawer. An interval below one millisecond fails boot; `without_database_notifications_polling()` disables the timer. [Broadcast delivery](broadcast.md) can refresh the count without that timer.

## Place the bell

Move the bell from the header to the sidebar:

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

A collapsed sidebar retains an accessible icon and count. Top navigation and panels without navigation place it in the header. A panel without a topbar places it in the sidebar.

A custom component can request the drawer through the core package's public `openDatabaseNotifications` function. See the [JavaScript core reference](../../shared/javascript-core.md) for the client API; it has no effect without database notifications.

## Prune read messages

Choose a retention policy explicitly. This daily task removes messages read more than 90 days ago and retains unread messages:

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

Register the task with [Laravel for Rust scheduling](https://laravel.com/rust/docs/0.x/scheduling). Consider the retained unread messages when sizing storage; reading and deleting are different operations.

## Test recipients and content

Use `notification::fake()` to intercept delivery without storing messages. The Halogen assertion trait checks the database channel:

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

The test requires delivery to an admin and rejects delivery to staff. [Test events, notifications and realtime](../testing/events-and-notifications.md) covers channel assertions.

## Troubleshooting

A missing bell can mean the unread-count query failed. Inspect the log and run [the doctor](../deployment/doctor.md) for a missing table. A queued message needs a committed transaction and a worker. An unsafe action URL prevents storage for immediate and queued delivery.


## See also

- How-to: [Broadcast a notification](broadcast.md)
- Reference: [Notification options](reference.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
