---
title: Discuss records and pages
description: Give records and pages a discussion thread with replies and mentions, whose notifications and emails reach only those who may read it.
type: how-to
related:
  - notifications/database
  - users-and-access/policies
  - realtime-and-collaboration/set-up
  - testing/events-and-notifications
prerequisites:
  - core-concepts/authorization
---

Let the team talk about an order beside the order itself: a member of the staff asks an admin whether to refund a damaged parcel, mentions her, and she gets a notification and an email, while nobody who can't read the order hears of it.

Before you start: the panel needs [database notifications](../notifications/database.md), through which a message notifies its readers.

## Keep the messages

`laravel halogen:install --discussions` writes the discussions' model to `src/models/discussion_message.rs`, exports it from `crate::models`, and writes the migration of its table, `halogen_discussion_messages`. The model is marked `#[halogen::discussion(user = User)]`, which implements the store's queries for it and lets `User` receive the discussions' notifications:

```rust,standalone_crate {title="src/models/discussion_message.rs"}
# mod models {
#     use laravel::auth::{Authenticatable, RememberToken};
#     use laravel::hash::PasswordHash;
#     use laravel::time::Timestamp;
#     #[laravel::model::model]
#     #[derive(Authenticatable)]
#     pub struct User {
#         pub id: i64,
#         pub name: String,
#         pub email: String,
#         #[serde(skip)]
#         pub password: PasswordHash,
#         #[serde(skip)]
#         pub remember_token: Option<RememberToken>,
#         pub created_at: Timestamp,
#         pub updated_at: Timestamp,
#     }
# }
use halogen::json::Value;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A message of the discussion of a record or a page, in Markdown, which may reply to another and
/// mention members of the team.
#[model(table = "halogen_discussion_messages")]
#[halogen::discussion(user = User)]
pub struct DiscussionMessage {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub context_type: String,
    pub context_key: String,
    pub parent_id: Option<Ulid>,
    pub body: String,
    pub mentions: Json<Vec<Value>>,
    pub edited_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
# fn main() {}
```

The author's key is nullable and set to null when the user is deleted, so a discussion outlives the account and shows the message as a **Former user**'s. The context is the resource's slug and the record's key, or the page's slug and, in a panel with tenants, the key of the tenant it's held under. The macro names a missing column, or an author's key that isn't nullable, as it compiles.

## Turn discussions on

`Panel::discussions::<DiscussionMessage>()` turns them on, after `database_notifications`:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;

use crate::models::{DatabaseNotification, DiscussionMessage, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .discussions::<DiscussionMessage>()
        .broadcasting()
}
# fn main() {}
```

A panel that calls `discussions` without database notifications fails to boot with:

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

## Give a resource's records a discussion

A resource asks for its records' discussions with `discussions` in its attribute. The discussion shows on the record's View and edit pages: the header's **Discussion** button counts the messages the user hasn't seen, and opens the thread in a sheet beside the page, so the order stays in view:

```rust,standalone_crate {title="src/admin/resources/orders.rs"}
# use app::*;
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    discussions
)]
impl OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number).prefix("#").required().max_length(20),
            Textarea::new(Order::notes).rows(3),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns((TextColumn::new(Order::number).prefix("#").searchable(),))
    }
}
# fn main() {}
```

The discussion's routes hang under the record, at `{panel}/{resource}/{key}/discussion`, so no record page can take `discussion` as its slug.

## Give a page a discussion

A schema page asks for its own with `discussions` in `#[halogen::page]`. The shipping desk below shows the orders waiting to leave, and its discussion is where the team plans the day's pickups. A page's `moderate_discussion` names who may edit and delete the others' messages:

```rust,standalone_crate {title="src/admin/pages/shipping_desk.rs"}
# use app::*;
use halogen::entries::TextEntry;
use halogen::form::Form;
use halogen::{Icon, Input};
use serde::{Deserialize, Serialize};

use crate::models::{Order, OrderStatus, User};
use crate::policies::AdminPolicy;

/// What the shipping desk shows of the day's work.
#[derive(Input, Serialize, Deserialize)]
pub struct ShippingDesk {
    pub to_ship: u64,
}

#[halogen::page(
    slug = "shipping-desk",
    title = "Shipping desk",
    policy = AdminPolicy::view_panel,
    navigation_icon = Icon::Truck,
    discussions
)]
impl ShippingDeskPage {
    fn components(form: Form<ShippingDesk>) -> Form<ShippingDesk> {
        form.components((TextEntry::new(ShippingDesk::to_ship).label("Orders to ship"),))
    }

    async fn mount(_user: &User) -> laravel::Result<ShippingDesk> {
        let to_ship = Order::query()
            .filter(Order::status.eq(OrderStatus::Processing))
            .count()
            .await?;
        Ok(ShippingDesk { to_ship })
    }

    fn moderate_discussion(user: &User) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

A page's discussion is at `{panel}/{page}/discussion`. In a panel with tenants it is one thread per tenant: each store's team has its own on the same page, and neither reads the other's.

## Decide who reads and who writes

Reading a discussion takes what reading its context takes. For a record, that's the record in the user's [query scope](../resources/scoping.md) and the policy's `view`, or its `update` for a user who reaches the record through its edit page alone. For a page, it's the page's own access. A record outside the user's scope answers `404`, so nobody learns that a thread exists on a record they can't see.

Posting and replying take the policy's optional `discuss`, which defaults to the read access. A message is its author's to edit or delete, and a moderator's, whom the policy's optional `moderate_discussion` names: nobody by default. Every request asks again, so a user who loses access to a record loses its discussion at once:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    /// The whole team talks an order over while it's on its way; a closed order's thread is read-only.
    pub fn discuss(_user: &User, order: &Order) -> Access {
        if order.status.is_open() {
            Access::allow()
        } else {
            Access::deny("A shipped or cancelled order's discussion is closed.")
        }
    }

    /// Admins tidy up any message.
    pub fn moderate_discussion(user: &User, _order: &Order) -> bool {
        user.is_admin()
    }
}
# fn main() {}
```

These methods go beside the policy's others. A user who may read but not post sees the thread with **You can read this discussion but not post in it.** in place of the composer, and a post from them answers `403`.

## Write messages

A message is Markdown of up to 10,000 characters, with GitHub's strikethrough, tables and task lists. The server renders it to HTML, where raw HTML shows as the text it is, then sanitizes it with the rich editor's allow-list, which drops a link or an image whose URL has a scheme the panel doesn't allow, such as `javascript:`.

- The sheet shows the newest 50 messages and loads older ones on **Load older messages**.
- A reply joins its thread one level deep: replying to a reply adds to the thread of the message that started it. A message whose parent was deleted can't be replied to, and the composer says why.
- Its author edits a message in place, which marks it **edited**. Deleting it leaves **This message was deleted.** in its place, so the replies under it keep their thread.
- Each user posts and edits at most 30 messages a minute.

The **Discussion** button counts the others' messages that the user hasn't seen in this browser. The server counts them only when the newest message is one the user hasn't seen, so a page with nothing new costs nothing more.

## Mention someone

Typing `@` in the composer opens the mention picker, which offers the users who may read the context, by name, eight at a time, the author aside. Each candidate passes the same policy check as a reader, and in a panel with tenants belongs to the discussion's tenant. A message mentions at most 20 users.

A message notifies the users it mentions, and a reply its thread's participants too, each under that check. A mention of anyone else, typed by hand or forged in the request, notifies nobody, and the author reads why under the composer: **Chi Vo wasn't notified, because they can't see this.** An edit notifies only the mentions it added.

A notification reads **Sam Rivera mentioned you in 10263**, quotes the start of the message, and its **Open** action leads each reader to the page they reach the discussion on: the record's View page when they may open it, or else its edit page.

Notifications are queued. As each is delivered, the panel checks the user's access again, in the panel and under the tenant the message was posted in, and drops a notification to a user who lost access in between.

## Mail the notifications too

`Panel::discussion_mail` sends the notifications of the reasons it names by email as well: `DiscussionReason::Mention` for the users a message mentions, `DiscussionReason::Reply` for a thread's participants. Shop mails a mention, so the admin hears of a refund question away from the desk, and keeps replies to the bell:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{DiscussionReason, Panel};

use crate::models::{DatabaseNotification, DiscussionMessage, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .database_notifications::<DatabaseNotification>()
        .discussions::<DiscussionMessage>()
        .discussion_mail([DiscussionReason::Mention])
}
# fn main() {}
```

It comes after `discussions`, and a panel that calls it without them fails to boot. The address comes from the user type, through `From<&User> for Address`, as Shop's `User` gives it:

```rust,standalone_crate {title="src/models/user.rs"}
use laravel::mail::Address;

pub struct User {
    pub name: String,
    pub email: String,
}

impl From<&User> for Address {
    fn from(user: &User) -> Self {
        Address::new(&user.email).with_name(&user.name)
    }
}
# fn main() {}
```

Once a notification is stored, the panel queues a `halogen::discussions::SendDiscussionEmail` for it, which holds the user's key and the delivery, never a rendered email. As a worker runs it, it loads the user again, checks again that they may open the panel and read the discussion, and only then renders the email and sends it through the application's mailer. A user who loses access while the email waits gets none. A failed send tries again, check included, up to three attempts, ten seconds and then a minute apart.

The email is a `halogen::mail::DiscussionEmail`, whose subject is the notification's title and whose button is its **Open** link, on the view `halogen::mail.discussion-notification`.

## Run discussions in several panels and under tenants

Each panel holds its own discussions. A context names its panel, so when two [panels](../panels/multiple-panels.md) show one record, each has its own thread of it under its own access rule, and each delivers its own notifications, leading back into itself.

In a panel with [tenants](../panels/tenancy.md), a record's discussion is its tenant's alone, and a notification remembers the tenant its message was posted under. As it and its email go out, the panel checks that the reader still belongs to that tenant and reads the discussion under it, and **Open** leads under the tenant, as `/admin/acme/orders/10263/edit`.

## See messages as they're posted

In a panel that [broadcasts](set-up.md), each post, edit and delete broadcasts a `DiscussionChanged` on the context's private channel, carrying the message's ID alone. Each open sheet reloads the discussion as its own user, back to the oldest message it loaded, so an edit or a deletion of an older message shows too. A new message from someone else is announced to screen readers. In a panel that doesn't broadcast, an open sheet polls.

`halogen:prune` deletes the messages of records that were deleted. Otherwise a record's discussion lasts as long as the record.

## Test it

`app.halogen().post_message::<R>(key, MessageInput::new(body))` posts as a browser does, and, under the framework's notification fake, `assert_discussion_notified` and `assert_not_notified` read who was notified:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::notification;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_mention_notifies_the_admin(app: Application) -> laravel::Result<()> {
    let (admin, staff) = (User::factory().create().await?, User::factory().staff().create().await?);
    let order = Order::factory().create().await?;
    let notifications = notification::fake();

    app.halogen()
        .post_message::<OrderResource>(
            order.id,
            MessageInput::new("@Olivia, refund or reship?").mention(&admin),
        )
        .acting_as(&staff)
        .await
        .assert_created();
    notifications.assert_discussion_notified(&admin);
    Ok(())
}
```

[Test events, notifications and realtime](../testing/events-and-notifications.md) covers delivery under a tenant, the email and the broadcast.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- Guide: [Database notifications](../notifications/database.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
