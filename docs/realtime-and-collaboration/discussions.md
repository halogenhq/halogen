---
title: Discuss records and pages
description: Add record and page discussions with replies, mentions and queued notifications that check each recipient’s access before delivery.
type: how-to
related:
  - notifications/database
  - users-and-access/policies
  - realtime-and-collaboration/set-up
  - testing/events-and-notifications
prerequisites:
  - core-concepts/authorization
---

Give the shop's team a discussion beside each order, where they can ask about refunds, reply and mention a colleague without exposing the conversation to other users.

Before you start: configure [database notifications](../notifications/database.md) for discussion deliveries.

## Turn discussions on

Run `laravel halogen:install --discussions` to generate the message model, its export from `crate::models` and the `halogen_discussion_messages` migration. Register the store after database notifications:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::Panel;
use halogen_react::React;

use crate::models::{DatabaseNotification, DiscussionMessage, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .discussions::<DiscussionMessage>()
        .broadcasting()
}
# fn main() {}
```

Broadcasting keeps connected discussions live; it isn't required to store or read messages. Without database notifications, the panel fails to boot with:

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

## Keep the messages

The generated model uses `#[halogen::discussion(user = User)]` to implement its storage queries and let `User` receive discussion notifications. Its columns are:

| Column | Type | Purpose |
|---|---|---|
| `id` | `Ulid` | Message identifier |
| `user_id` | `Option<i64>` | Author's key |
| `panel` | `String` | Panel path |
| `context_type`, `context_key` | `String` | Resource slug and primary key, or page slug and tenant key |
| `parent_id` | `Option<Ulid>` | Thread's root message |
| `body` | `String` | Markdown source |
| `mentions` | `Json<Vec<Value>>` | Mentioned user keys |
| `edited_at`, `deleted_at` | `Option<Timestamp>` | Edit and deletion times |
| `created_at` | `Timestamp` | Posting time |

A page without tenants has an empty context key. The author key becomes null when the account is deleted, and the message shows **Former user**. The macro reports missing columns and a non-nullable author key at compile time.

## Give a resource's records a discussion

Add `discussions` to the resource attribute:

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

The record's View and edit pages show a **Discussion** header button. It opens a sheet beside the record and counts messages from others that the user hasn't seen in this browser. Discussion requests use `{panel}/{resource}/{key}/discussion`; `discussion` is therefore reserved as a record-page slug.

## Give a page a discussion

Add `discussions` to `#[halogen::page]`. This shipping desk shows the orders awaiting shipment and gives the team a place to coordinate pickups:

```rust,standalone_crate {title="src/admin/pages/shipping_desk.rs"}
# use app::*;
use halogen::entries::TextEntry;
use halogen::form::Form;
use halogen::{Icon, Input};
use serde::{Deserialize, Serialize};

use crate::admin::resources::OrderResource;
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

    async fn mount(user: &User) -> laravel::Result<ShippingDesk> {
        let to_ship = OrderResource::scoped_query(user)?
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

The page's discussion uses `{panel}/{page}/discussion`. `moderate_discussion` allows admins to edit or delete other authors' messages. Under tenancy, the same page holds a separate thread for each tenant.

## Decide who reads and who writes

A record discussion requires the record to be in the user's [query scope](../resources/scoping.md) and accessible through `view` or `update`. A record outside the scope returns `404`. A page discussion uses the page's access check.

Posting and replying use the optional `discuss` policy method, which defaults to read access. Authors can edit and delete their messages. The optional `moderate_discussion` permits those operations on other authors' messages and denies everyone by default. Add these methods beside the resource policy's other abilities:

```rust,standalone_crate {title="src/models/order.rs"}
# use app::*;
use laravel::auth::{Access, policy};

use crate::models::{Order, User};

pub struct OrderPolicy;

#[policy]
impl OrderPolicy {
    /// The team talks an open order over; a closed order's thread is read-only.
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

A reader denied posting sees **You can read this discussion but not post in it.** instead of the composer; a posting request returns `403`. Each request repeats the access checks.

## Write messages

Messages accept Markdown up to 10,000 characters, including strikethrough, tables and task lists. The server escapes raw HTML and sanitizes rendered content with the rich editor's allow-list. Unsafe URL schemes such as `javascript:` are removed.

The sheet loads the latest 50 messages. **Load older messages** retrieves earlier pages. Replies are one level deep: a reply to a reply belongs to the original root thread. A deleted parent can't receive replies.

Editing marks a message **edited**. Deleting leaves **This message was deleted.** in its place and preserves the thread. Each user can post and edit at most 30 messages per minute.

The browser stores the latest message seen per user and context. The button requests an unread count only when the context's latest message is beyond that marker.

## Mention someone

Type `@` to search for readers by name. The picker offers eight users at a time, excluding the author. Each candidate passes the context's read check and, under tenancy, belongs to its tenant. A message can mention up to 20 users.

A mention notifies its recipient; a reply also notifies the thread's participants. Ineligible mentions notify nobody, including keys forged in a request. The composer reports them with text such as **Sam Rivera wasn't notified, because they can't see this.** Editing notifies only the mentions added by the edit.

A notification contains the author's name, the context title and the beginning of the message. Its **Open** action leads to the recipient's accessible record page: View when allowed, otherwise edit.

Notifications are queued. Delivery reloads the recipient and checks panel access, tenant membership and discussion access before storing the notification. A user who loses access while it waits receives nothing.

## Mail the notifications too

Set `Panel::discussion_mail` after `discussions` to choose which delivery reasons also send email:

```rust,standalone_crate {title="src/admin/mod.rs"}
# use app::*;
use halogen::{DiscussionReason, Panel};
use halogen_react::React;

use crate::models::{DatabaseNotification, DiscussionMessage, User};
use crate::policies::AdminPolicy;

pub fn panel() -> Panel<User> {
    Panel::new(AdminPolicy::view_panel)
        .renderer::<React>()
        .database_notifications::<DatabaseNotification>()
        .discussions::<DiscussionMessage>()
        .discussion_mail([DiscussionReason::Mention])
}
# fn main() {}
```

`DiscussionReason::Mention` mails mentions; `DiscussionReason::Reply` mails thread participants. This configuration mails mentions and keeps replies in the bell. Calling `discussion_mail` without discussions fails the boot check. The user type supplies addresses through `From<&User> for Address`.

After storing a notification, the panel queues `halogen::discussions::SendDiscussionEmail` with the recipient key and delivery details. The job reloads the user and repeats access checks before rendering and sending. Failed sends retry up to three attempts, with delays of ten seconds and then one minute.

The mailer sends `halogen::mail::DiscussionEmail` through `halogen::mail.discussion-notification`. Its subject is the notification title and its button uses the **Open** link.

## Run discussions in several panels and under tenants

[Panels](../panels/multiple-panels.md) identify their discussions by panel path. Configuring the same record in panels with distinct paths gives each its own thread and access rules. Notifications return to the panel that posted the message.

Under [tenancy](../panels/tenancy.md), delivery remembers the message's tenant and checks membership again for both the database notification and email. Its **Open** link includes the tenant, such as `/admin/acme/orders/10263/edit`.

## See messages as they're posted

A [broadcasting panel](set-up.md) sends `DiscussionChanged` for each post, edit and deletion on the context's private channel. The payload identifies the message. Open sheets reload as their own users, including every older message already loaded, so edits and deletions appear throughout the visible thread. Messages from other users are announced to screen readers.

Without a configured Reverb connection, an open sheet polls every ten seconds, including when the panel's default connection is `log` or `discard`. A configured socket disconnecting doesn't enable polling.

`halogen:prune` removes messages whose records have been deleted. Other record discussions last as long as their records.

## Test it

Post through `app.halogen().post_message::<R>` and assert delivery with the notification fake:

```rust,no_run,test_harness {title="tests/orders.rs"}
use app::admin::resources::OrderResource;
use app::models::{Order, User};
use halogen::testing::prelude::*;
use laravel::notification;
use laravel::testing::prelude::*;

#[laravel::test]
async fn a_mention_notifies_the_admin(app: Application) -> laravel::Result<()> {
    let admin = User::factory().create().await?;
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let notifications = notification::fake();

    app.halogen()
        .post_message::<OrderResource>(
            &order.number,
            MessageInput::new("@Olivia, refund or reship?").mention(&admin),
        )
        .acting_as(&staff)
        .await
        .assert_created();
    notifications.assert_discussion_notified(&admin);
    Ok(())
}
```

`MessageInput::mention` supplies recipient keys. `assert_discussion_notified` checks delivery, and `assert_not_notified` checks exclusion. [Test events, notifications and realtime](../testing/events-and-notifications.md) covers tenants, mail and broadcasts.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- Guide: [Broadcast notifications](../notifications/broadcast.md)
- Concept: [Authorization](../core-concepts/authorization.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
