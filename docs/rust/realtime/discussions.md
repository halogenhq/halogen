---
title: Discuss records and pages
description: Add record and page discussions with replies, mentions and queued notifications that check each recipient’s access before delivery.
type: how-to
related:
  - notifications/database
  - users-and-access/policies
  - realtime/set-up
  - testing/events-and-notifications
prerequisites:
  - concepts/authorization
---

Put a discussion beside an order or shipping page, with replies and mentions checked against each reader's access. Configure [database notifications](../notifications/database.md) before adding the message store.

## Turn discussions on

`laravel halogen:install --discussions` generates the model, export and migration. Register it after the notification store:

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

Storage and reading work without broadcasting. Missing database notifications fail boot:

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

## Keep the messages

The generated model's `#[halogen::discussion(user = User)]` implements storage and recipient lookup. It stores a ULID, nullable author key, panel, context type and key, optional root-message key, Markdown body, mentions and timestamps for creation, editing and deletion.

A deleted author becomes **Former user**. Page contexts use the tenant key, or an empty key outside tenancy. The macro rejects missing columns and non-nullable author keys.

## Give a resource's records a discussion

Enable the resource capability:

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

View and Edit headers gain **Discussion**. Its record route reserves the `discussion` record-page slug. The sheet counts messages from others not yet seen in this browser.

## Give a page a discussion

Enable the page capability and optionally allow moderation:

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

Tenant pages hold a separate thread per tenant. Page admission controls who can read the context.

## Decide who reads and who writes

Record readers need scoped View or Edit access. A record outside scope returns `404`. Posting uses `discuss`, defaulting to read access. Authors can edit and delete their messages; moderating another author's message requires `moderate_discussion`, denied by default:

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

A read-only participant sees **You can read this discussion but not post in it.** A forged write still returns `403`.

## Write messages

Messages accept at most 10,000 characters of Markdown. Raw HTML is escaped and rendered content sanitized. The sheet loads the latest 50 messages and pages backward. Replies remain one level deep; a deleted parent accepts no replies.

Deletion preserves the thread with a placeholder. Posting and editing are limited to 30 per minute per user. Read markers live in the browser for each user and context.

## Mention someone

The picker offers eight eligible readers at a time and excludes the author. Messages can mention 20 users. Each recipient must retain panel, context and tenant access. Forged or ineligible keys don't trigger delivery.

Replies notify thread participants; edits notify added mentions. Queued delivery reloads the recipient and repeats access checks, so lost access while waiting prevents notification.

## Mail the notifications too

Choose which reasons also send mail:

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

`Mention` and `Reply` are independent choices. Mail needs discussions and an address conversion for the user type. Its queued job rechecks access before sending and retries failures up to three attempts.

## Run discussions in several panels and under tenants

Panel paths separate contexts even for the same record. Delivery remembers the originating panel and tenant; links return to that context and membership is checked again.

## See messages as they're posted

`DiscussionChanged` identifies a changed message. Open sheets reload as their readers, including loaded older pages. Without a configured Reverb connection they poll every ten seconds. Losing an already configured socket doesn't enable polling.

`halogen:prune` removes discussions whose records were deleted.

## Test it

Exercise discussion routes and delivery with the testing helpers:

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

Use the notification and broadcast fakes for queued effects and check access-loss cases. [Event and notification tests](../testing/events-and-notifications.md) describes the helpers.

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Broadcast notifications](../notifications/broadcast.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
