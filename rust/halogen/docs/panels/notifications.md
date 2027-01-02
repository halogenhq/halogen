# Notifications

Show a message after an action, keep messages for a user and reach the tabs they have open.

## Introduction

A notification is a short message for the user. You create one with a title:

```rs title="src/notifications/saved.rs" preview="An info toast titled Saved."
use halogen::Notification;

pub fn saved_notification() -> Notification {
    Notification::new("Saved")
}
```

There are three ways to deliver it:

- **As a toast**, for the person whose click caused it. It appears in a corner and goes away by itself.
- **To the bell**, for a message the user should find later. It stays in your database until they remove it.
- **To open tabs**, for something that just happened. The user sees a toast in every tab they have open.

You may change [how the message looks](#options) in the same way for all three.

## Showing a toast

### After an action

Most toasts come from an [action](../actions/index.md). Return one with `ActionResult::success`, or with `ActionResult::danger` if something went wrong:

```rs title="src/admin/actions/mark_as_shipped.rs"
use halogen::{Action, ActionDefinition, ActionResult, Icon};
use laravel::auth::Access;

use crate::models::{Order, OrderPolicy, OrderStatus, User};

#[derive(Action)]
pub struct MarkAsShipped;

impl Action for MarkAsShipped {
    type Model = Order;
    type User = User;
    type Input = ();

    fn definition(
        definition: ActionDefinition<Order, ()>,
    ) -> ActionDefinition<Order, ()> {
        definition.icon(Icon::Truck)
    }

    async fn authorize(user: &User, order: &Order) -> laravel::Result<Access> {
        Ok(OrderPolicy::ship(user, order))
    }

    async fn handle(
        order: &mut Order,
        _user: &User,
        _input: (),
    ) -> laravel::Result<ActionResult> {
        order
            .update()
            .status(OrderStatus::Shipped)
            .shipped_at(laravel::now())
            .await?;
        Ok(ActionResult::success(format!(
            "Order #{} shipped.",
            order.number
        )))
    }
}
```

If you need more than a title, pass a whole notification to `ActionResult::notify`.

### From other code

In a hook or a handler, use the `send` method. In this example, someone saves a product that has no stock left:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, TextInput};
use halogen::table::{Table, TextColumn};
use halogen::{Notification, Status};

use crate::models::{Product, ProductPolicy, ProductStatus, User};

#[halogen::resource(model = Product, policy = ProductPolicy)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components([TextInput::new(Product::name)])
    }
    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name)])
    }
    async fn after_save(
        product: &Product,
        _input: &(),
        _user: &User,
    ) -> laravel::Result<()> {
        if product.status == ProductStatus::Active && product.stock == 0 {
            Notification::new(format!("{} is out of stock", product.name))
                .body("The store shows it as sold out until you restock it.")
                .status(Status::Warning)
                .send()?;
        }
        Ok(())
    }
}
```

You may send several during one request. They appear on the next page, in the order you sent them.

Outside a request of the panel, such as in a queued job, there is no page to show it on, so `send` does nothing. Use the bell or a broadcast there.

If a save fails, the user sees a toast without any work of yours. You may [change its text](index.md#errors). Validation errors appear on the fields instead.

### Moving the toasts

By default, toasts appear at the bottom of the page, at the end of the line: on the right in English, and on the left in Arabic. You may move them using `notifications_position`:

```rs title="src/admin/mod.rs"
.notifications_position(NotificationsPosition::TopCenter)
```

Choose the top or the bottom, and the start, the center or the end.

## Designing a notification

### Status

The status gives a notification its icon and color. By default it is an info message, and you may change that using `status`. Use success for something that worked:

```rs preview="A success toast titled Order #10263 shipped."
use halogen::{Notification, Status};

pub fn notification() -> Notification {
    Notification::new("Order #10263 shipped.").status(Status::Success)
}
```

Use warning for something that needs attention soon:

```rs preview="A warning toast titled Pulse Sport Earbuds is out of stock."
use halogen::{Notification, Status};

pub fn notification() -> Notification {
    Notification::new("Pulse Sport Earbuds is out of stock").status(Status::Warning)
}
```

And danger for something that failed:

```rs preview="A danger toast titled Order #10263 could not be shipped."
use halogen::{Notification, Status};

pub fn notification() -> Notification {
    Notification::new("Order #10263 could not be shipped").status(Status::Danger)
}
```

### Body

You may add more text below the title using `body`:

```rs preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."
use halogen::Notification;

pub fn stock_notification() -> Notification {
    Notification::new("Stock received").body("Added 20 units of Pulse Sport Earbuds.")
}
```

If part of the text should stand out, use `markdown_body` instead. Halogen turns the Markdown into HTML on the server and removes anything unsafe, so you may include text that users wrote. In this example, the `color` method also gives the toast a colored background:

```rs preview="An info-tinted Gift order toast with order number #10263 in bold in its body."
use halogen::{Color, Notification, Status};

pub fn gift_notification() -> Notification {
    Notification::new("Gift order")
        .markdown_body("Order **#10263** asks for gift wrap.")
        .status(Status::Info)
        .color(Color::Info)
}
```

### Icon

You may replace the icon of the status using `icon`, and its color using `icon_color`:

```rs preview="An Order #10263 shipped toast with a truck icon in the primary color."
use halogen::{Color, Icon, Notification};

pub fn shipping_notification() -> Notification {
    Notification::new("Order #10263 shipped")
        .icon(Icon::Truck)
        .icon_color(Color::Primary)
}
```

### Duration

By default, a toast closes by itself after five seconds. A danger one stays until the user closes it, since it often says that something wasn't saved. To choose the time yourself, use the `duration` method:

```rs title="src/notifications/saved.rs"
use std::time::Duration;

use halogen::Notification;

fn saved_notification() -> Notification {
    Notification::new("Saved").duration(Duration::from_secs(10))
}
```

If the user must not miss a toast of another status, you may keep it open until they close it using `persistent`:

```rs preview="A success toast titled Price list ready with a Download link and a close button."
use halogen::{Notification, NotificationAction, Status};

pub fn price_list_notification() -> Notification {
    Notification::new("Price list ready")
        .status(Status::Success)
        .persistent()
        .actions([NotificationAction::new("Download").url("/admin/price-list.csv")])
}
```

### Links and buttons

You may add actions below the message using `actions`. Each one has a label. It may open an address with `url`, close the toast with `close` or [run an action](#running-an-action-from-a-notification):

```rs preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."
use halogen::{Notification, NotificationAction, Status};

pub fn order_notification() -> Notification {
    Notification::new("Order #10263 created")
        .status(Status::Success)
        .actions([
            NotificationAction::new("View order").url("/admin/orders/10263"),
            NotificationAction::new("Dismiss").button().close(),
        ])
}
```

An address may be a path of your application, or start with `https`, `http`, `mailto` or `tel`. Halogen refuses anything else.

By default, an action is a link. You may make it a `button` or an `icon_button`, and turn it back using `link`. To change its text later, use `label`. You may also set its `icon` and `tooltip`, and open the address in another tab with `open_url_in_new_tab`:

```rs preview="A toast titled Order #10263 was cancelled with a Refund button and a printer icon in the primary color."
Notification::new("Order #10263 was cancelled").actions([
    NotificationAction::new("Refund")
        .url("/admin/orders/10263/edit")
        .button(),
    NotificationAction::new("Print")
        .url("/admin/orders/10263/print")
        .open_url_in_new_tab()
        .icon(Icon::Printer)
        .icon_button()
        .color(Color::Primary)
        .tooltip("Print the order"),
])
```

The `color` method changes a link or an icon button. A button keeps its neutral color. An icon button still needs a label, because people who use a screen reader hear it.

### Running an action from a notification

A button may also run an [action](../actions/index.md) of a resource on a record, using `run`. The action must be one of the resource's record actions. In this example, the user ships the order without opening it:

```rs title="src/admin/orders.rs"
use halogen::{Notification, NotificationAction, Status};

use crate::admin::actions::MarkAsShipped;
use crate::admin::resources::OrderResource;
use crate::models::Order;

fn offer_shipping(order: &Order) -> laravel::Result<()> {
    Notification::new(format!("Order #{} created", order.number))
        .status(Status::Success)
        .actions([NotificationAction::new("Ship now")
            .button()
            .run::<OrderResource, MarkAsShipped>(&order.number)?
            .close()])
        .send()
}
```

Halogen checks that the user may run the action when they press the button, and shows its result. The action's rate limit applies too. The first message stays open unless you add `close`.

It runs at once, without a confirmation or a form, so only use it for actions that need neither. An action that [requires a version](../actions/results-and-undo.md#requiring-the-version-the-user-saw) doesn't work here either, because a message doesn't say which version the user saw. `run` returns an error for it.

## Keeping notifications in the bell

A bell in the top bar shows how many messages the user hasn't read. It opens a list where they can read, mark and remove them. The list loads 20 messages at a time, the latest first.

The messages are in your database. To create the table, run this command:

```bash
laravel halogen:install --notifications
```

It writes a model and a migration:

```rs title="src/models/database_notification.rs"
use halogen::schema::Notification;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// A notification that a member of the team keeps behind the panel's bell until they
/// remove it, such as a product that runs low, which `halogen::Database` stores.
#[model(table = "notifications")]
#[derive(halogen::DatabaseNotificationStore)]
pub struct DatabaseNotification {
    pub id: Ulid,
    pub user_id: i64,
    pub data: Json<Notification>,
    pub read_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
```

Run `laravel migrate`, then add the bell to the panel using `database_notifications`:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
```

Halogen uses the bell too. It tells users when an import, a [queued export](../resources/exporting.md), an Excel export or a queued action is done, and when a colleague [mentions them](collaboration.md#discussions). A panel with one of these features needs the bell, and doesn't start without it.

### Sending to a user

You may store the notification for one user at once using the `send_to_database` method:

```rs title="src/admin/stock.rs"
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
```

This is how it looks:

```rs preview="A warning toast titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."
use halogen::{Icon, Notification, NotificationAction, Status};

pub fn low_stock_notification() -> Notification {
    Notification::new("Pulse Sport Earbuds is running low")
        .body("5 left in stock.")
        .status(Status::Warning)
        .icon(Icon::Package)
        .actions([NotificationAction::new("Restock")
            .url("/admin/products/pulse-sport-earbuds/edit")
            .mark_as_read()])
}
```

The link here also calls `mark_as_read`, so the message counts as read once the user follows it. For the opposite, use `mark_as_unread`. In this example, **Later** closes the toast, and the message still counts as unread in the bell:

```rs title="src/notifications/review.rs"
Notification::new("Order #10263 needs a second look").actions([
    NotificationAction::new("Open order")
        .url("/admin/orders/10263")
        .mark_as_read(),
    NotificationAction::new("Later").mark_as_unread().close(),
])
```

### Sending to many users

If you write to a whole team, you may let the queue do the work using `queue_to_database`:

```rs title="src/admin/stock.rs"
use halogen::{Notification, Status};

use crate::models::{Product, Role, User};

/// Tells every admin that `product` sold out.
pub async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .get()
        .await?;
    Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger)
        .queue_to_database(admins.as_slice())
        .await
}
```

You need a running [queue worker](../production/queues-and-files.md). If you call it inside a database transaction, the messages go out once the transaction is saved.

Each user may read the message in their own language. [Translate its text](languages.md#translating-your-own-texts) as you do any other, and tell the panel [which language each user prefers](languages.md#notifications).

### Using a Laravel notification

You may already have a Laravel notification that sends an email. To show it in the bell as well, add Halogen's database channel to it:

```rs title="src/notifications/order_cancelled.rs"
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
        halogen::Notification::new(format!(
            "Order #{} was cancelled",
            self.order.number
        ))
        .status(Status::Danger)
    }
}
```

### Refreshing the count

By default, the bell asks the server for the number of unread messages every 30 seconds. You may change this using `database_notifications_polling_interval`:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.database_notifications_polling_interval(Duration::from_secs(60))
```

To ask only when the user opens another page, use `without_database_notifications_polling`:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.without_database_notifications_polling()
```

### Moving the bell

You may move the bell from the top bar to the sidebar, above the user menu, using `database_notifications_position`:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.database_notifications_position(DatabaseNotificationsPosition::Sidebar)
```

### Removing old messages

The table grows over time. You may delete the messages that users have read with a scheduled task:

```rs title="src/console/mod.rs"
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
```

Messages that nobody has read stay, because the task looks at the date they were read.

### Testing

You may check who received a message without storing it:

```rs title="tests/stock.rs"
use app::models::{Product, Role, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::notification;
use laravel::testing::prelude::*;

async fn tell_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .get()
        .await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    notification::to(admins.as_slice()).queue(sold_out).await?;
    Ok(())
}

#[laravel::test]
async fn the_admins_hear_of_a_sold_out_product(
    _app: Application,
) -> laravel::Result<()> {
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

## Reaching open tabs

A broadcast shows a toast in every tab where the user has the panel open, whichever page they are on. The panel must be [connected to a socket server](realtime.md#set-up):

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.broadcasting()
```

A user who has closed the panel never sees a broadcast. If the message matters, store it first, then send it with `broadcast`. The bell's count is updated at the same moment:

```rs title="src/admin/stock.rs"
use halogen::{Icon, Notification, NotificationAction, ResourcePage, Status};

use crate::admin::resources::ProductResource;
use crate::models::{Product, User};

/// Tells `admin` that `product` has five units or fewer left, at once and in their
/// bell.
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
```

If the broadcast fails, the stored message is still there.

Each broadcast goes to one user, on a channel that nobody else can read. To reach several, send it to each of them:

```rs title="src/admin/stock.rs"
use halogen::{Notification, Status};

use crate::models::{Product, Role, User};

/// Tells every admin who has the panel open that `product` sold out.
pub async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .get()
        .await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    for admin in &admins {
        sold_out.clone().broadcast(admin).await?;
    }
    Ok(())
}
```

You may test a broadcast like this:

```rs title="tests/stock.rs"
use app::models::{Product, Role, User};
use halogen::testing::prelude::*;
use halogen::{Notification, Status};
use laravel::broadcast;
use laravel::testing::prelude::*;

async fn announce_sold_out(product: &Product) -> laravel::Result<()> {
    let admins = User::query()
        .filter(User::role.eq(Role::Admin))
        .get()
        .await?;
    let sold_out = Notification::new(format!("{} sold out", product.name))
        .status(Status::Danger);
    for admin in &admins {
        sold_out.clone().broadcast(admin).await?;
    }
    Ok(())
}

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

## Available methods

These belong to a notification:

| Option | Method | Does |
|---|---|---|
| Title | `Notification::new` | Create a notification. |
| Status | `status` | Set its meaning, which gives the icon and color. |
| Body | `body`, `markdown_body` | Add plain text or Markdown. |
| Background | `color` | Give it a colored background. |
| Icon | `icon`, `icon_color` | Replace the icon or its color. |
| Time | `duration`, `persistent` | Close it after a time, or only when the user does. |
| Actions | `actions` | Add links and buttons. |
| Toast | `send` | Show it on the next page. |
| Bell | `send_to_database`, `queue_to_database` | Store it at once or from the queue. |
| Open tabs | `broadcast` | Show it in every open tab of a user. |

These belong to an action of a notification:

| Option | Method | Does |
|---|---|---|
| Label | `NotificationAction::new`, `label` | Set the text. |
| Address | `url`, `open_url_in_new_tab` | Open a page. |
| Record action | `run` | Run an action of a resource. |
| Bell | `mark_as_read`, `mark_as_unread` | Change whether the message counts as read. |
| Closing | `close` | Close the toast. |
| Look | `button`, `link`, `icon_button`, `icon`, `color`, `tooltip` | Choose how it appears. |

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Toasts | `notifications_position` | Move the toasts. |
| Bell | `database_notifications`, `database_notifications_position` | Add the bell and place it. |
| Count | `database_notifications_polling_interval`, `without_database_notifications_polling` | Choose how often the bell asks, or stop it. |
