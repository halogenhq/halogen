# Collaboration

Let your team write a text together, discuss a record or a page, and ask the assistant there.

## Introduction

Your team may work together in two ways. They may write the same text at the same time, such as the description of a product. And they may discuss a record, such as an order that a customer asked about, without leaving the panel. The [assistant](../ai-and-api/assistant.md) may answer in a discussion too.

You may use one without the other.

## Writing together

Several people may type in the same [rich editor](../forms/rich-editor.md), and each sees where the others are. You turn it on for a field using the `collaborative` method:

```rs title="src/admin/resources/products.rs"
use halogen::form::{Form, RichEditor, TextInput, ToggleButtons, field};
use halogen::table::{Table, TextColumn};

use crate::models::{Product, ProductPolicy};

#[halogen::resource(
    model = Product,
    policy = ProductPolicy,
    record_title_attribute = Product::name
)]
impl halogen::ResourceHooks for ProductResource {
    fn form(form: Form<Product>) -> Form<Product> {
        form.components((
            TextInput::new(Product::name).required().max_length(255),
            ToggleButtons::new(Product::status).enum_options(),
            // Admins write a description together, until the product is archived.
            RichEditor::new(Product::description)
                .collaborative()
                .disabled_when(field(Product::status).eq("archived"))
                .column_span_full(),
        ))
    }

    fn table(table: Table<Product>) -> Table<Product> {
        table.columns([TextColumn::new(Product::name).searchable()])
    }
}
```

Before that, the panel needs a table for the shared text and a connection between the browsers.

### Setting it up

This command writes the migration and a model:

```bash
laravel halogen:install --collaboration
```

The model looks like this:

```rs title="src/models/collaboration_draft.rs"
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

/// The draft of a collaborative field of a record, which its open forms write
/// together until one of them saves.
#[model(table = "halogen_collaboration_drafts")]
#[derive(halogen::CollaborationDraftStore)]
pub struct CollaborationDraft {
    pub id: Ulid,
    pub panel: String,
    pub resource: String,
    pub record_key: String,
    pub field: String,
    pub state: Vec<u8>,
    pub version: i64,
    pub created_at: Timestamp,
    pub updated_at: Timestamp,
}
```

Run `laravel migrate`, then add it to the panel using `collaboration_drafts`. The panel also needs [broadcasting](realtime.md#set-up):

```rs title="src/admin/mod.rs"
.broadcasting()
.collaboration_drafts::<CollaborationDraft>()
```

If a field is collaborative and the panel has no table for it, the application doesn't start. If there is no socket server, users get an ordinary editor.

### How the text is saved

What people type together is a draft. The product keeps its old description until someone presses **Save**.

- The first person to open the field starts the draft from the saved text.
- Everyone's changes go into it as they type. **Undo** only takes back your own.
- **Save** stores the draft together with the other fields, after the usual checks. Whoever saves also saves the images that colleagues added.
- If you leave without saving, the draft stays there for the others.

### Choosing who may join

A person may join if they may update the record, its form isn't locked and they may write in this field. Halogen checks this again as they type and when they add an image.

In the example above, nobody can edit the description of an archived product. If someone chooses **Archived** in their form, the text closes for them at once. Their colleagues may go on until the product is saved, because Halogen looks at the saved product.

### Deleting old drafts

The `halogen:prune` command deletes drafts that nobody has touched for 30 days. The next person starts again from the saved text. You may choose another period using `collaboration_draft_retention`:

```rs title="src/admin/mod.rs"
.broadcasting()
.collaboration_drafts::<CollaborationDraft>()
.collaboration_draft_retention(7.days())
```

Run the command [on a schedule](../production/queues-and-files.md), such as once a day.

## Discussing a record

A discussion is a list of messages beside a record. Your team may ask a question, reply and mention each other. The people concerned get a notification. A message that you post scrolls into view, so you see where it went.

### Setting it up

This command writes the migrations and the models:

```bash
laravel halogen:install --discussions
```

Run `laravel migrate`, then add the messages to the panel. It needs the [notification bell](notifications.md#database) as well:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.discussions::<DiscussionMessage>()
.broadcasting()
```

If you have several panels with discussions, give them all the same model.

### Turning it on for a resource

Each record has a discussion once you add `discussions` to its resource. It appears on both the view and the edit page:

```rs title="src/admin/resources/orders.rs"
use halogen::form::{Form, TextInput, Textarea};
use halogen::table::{Table, TextColumn};

use crate::models::{Order, OrderPolicy};

#[halogen::resource(
    model = Order,
    policy = OrderPolicy,
    record_title_attribute = Order::number,
    discussions
)]
impl halogen::ResourceHooks for OrderResource {
    fn form(form: Form<Order>) -> Form<Order> {
        form.components((
            TextInput::new(Order::number)
                .prefix("#")
                .required()
                .max_length(20),
            Textarea::new(Order::notes).rows(3),
        ))
    }

    fn table(table: Table<Order>) -> Table<Order> {
        table.columns([TextColumn::new(Order::number).prefix("#").searchable()])
    }
}
```

### Turning it on for a page

A [page of your own](custom-pages.md) may have one discussion as a whole. In a panel with tenants, each tenant has its own:

```rs title="src/admin/pages/shipping_desk.rs"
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
impl halogen::Page for ShippingDeskPage {
    fn components(form: Form<ShippingDesk>) -> Form<ShippingDesk> {
        form.components([
            TextEntry::new(ShippingDesk::to_ship).label("Orders to ship")
        ])
    }

    async fn mount(user: &User) -> laravel::Result<Option<ShippingDesk>> {
        let to_ship = OrderResource::scoped_query(user)?
            .filter(Order::status.eq(OrderStatus::Processing))
            .count()
            .await?;
        Ok(Some(ShippingDesk { to_ship }))
    }

    async fn moderate_discussion(user: &User) -> laravel::Result<bool> {
        Ok(user.is_admin())
    }
}
```

## Choosing who may write

By default, anyone who may open the record may read its discussion and write in it. People may edit and delete their own messages. You may change this in the policy of the record:

```rs title="src/models/order.rs"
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
```

- `discuss` decides who may write. Here, nobody may post or reply once the order is shipped or cancelled. People may still edit and delete the messages they wrote before.
- `moderate_discussion` decides who may edit and delete the messages of others. By default, nobody may.

A page isn't tied to a policy, so it names its moderators itself, with `moderate_discussion` on the page.

## Mentioning a colleague

When someone types `@`, a list of colleagues appears. It offers up to eight people who may read the record. By default, it searches their name. You may search other columns too, such as the email address, using `search` where you declare the model:

```rs title="src/models/discussion_message.rs"
use halogen::json::Value;
use laravel::db::Json;
use laravel::model::model;
use laravel::str::Ulid;
use laravel::time::Timestamp;

use crate::models::User;

/// A message of the discussion of a record or a page, in Markdown, which may reply to
/// another and mention members of the team.
#[model(table = "halogen_discussion_messages")]
#[derive(halogen::DiscussionStore)]
#[discussion(search = [User::name, User::email])]
pub struct DiscussionMessage {
    pub id: Ulid,
    pub user_id: Option<i64>,
    pub panel: String,
    pub context_type: String,
    pub context_key: String,
    pub parent_id: Option<Ulid>,
    pub body: String,
    pub mentions: Json<Vec<Value>>,
    pub answers_id: Option<Ulid>,
    pub answer_status: Option<String>,
    pub answer_read: Option<Json<Value>>,
    pub edited_at: Option<Timestamp>,
    pub deleted_at: Option<Timestamp>,
    pub created_at: Timestamp,
}
```

If your users aren't in a model called `User`, name it in the same attribute with `user`.

A few limits keep discussions readable:

- A message may have 10,000 characters of Markdown and mention 20 people.
- A person may post or edit 30 times a minute in the discussions of one resource, or of one page.
- Replies go one level deep, and the discussion loads 50 messages at a time.

## Notifying people

Halogen tells the people who are mentioned. When someone replies, it also tells everyone who took part in that conversation. The messages go through the queue, so you need a running [queue worker](../production/queues-and-files.md).

Before each message goes out, Halogen checks that the person may still read the record. If not, they don't receive it.

### Sending an email too

You may send an email for mentions, replies or both, using `discussion_mail`. Halogen reads the address from your user model, which needs a conversion to Laravel's `Address`:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.discussions::<DiscussionMessage>()
.discussion_mail([DiscussionReason::Mention])
```

There are two reasons: `DiscussionReason::Mention` and `DiscussionReason::Reply`.

### Letting people mute

A long thread may stop concerning someone who wrote in it once. Let your users choose what they hear, using `discussion_mutes`:

```rs title="src/admin/mod.rs"
.database_notifications::<DatabaseNotification>()
.discussions::<DiscussionMessage>()
.discussion_mail([DiscussionReason::Mention, DiscussionReason::Reply])
.discussion_mutes::<DiscussionMute>()
```

The [install command](#set-up-discussions) writes the table that stores their choices. If your panel has discussions without it, run the command again. It adds what is missing and leaves the rest as it is.

Your users then have two choices:

- **Mute a thread.** Someone who wrote in a thread finds **Mute thread** on its first message. They hear of no reply there until they unmute it. A mention still reaches them.
- **Turn off the emails.** Their [profile](../users/profile.md) has a switch for the emails of this panel, and each email links to it. The notification bell still tells them.

### Testing

You may check who was notified, and that the link leads to the record:

```rs title="tests/orders.rs"
use app::models::{Order, User};
use halogen::testing::MessageInput;
use halogen::testing::prelude::*;
use laravel::notification;
use laravel::testing::prelude::*;
use panels::collaboration::give_resources_records_discussion::OrderResource;
use panels::collaboration::turn_discussions;

/// The page's panel with its discussions, over the page's orders.
/// Shop's `create_with` serves this panel in place of the shop's own. A test of the
/// app's own panel leaves out `app = ..`, and `#[laravel::test]` serves its app.
fn with_discussions() -> Application {
    app::testing::create_with(turn_discussions::panel().resource::<OrderResource>())
}

#[laravel::test(app = with_discussions)]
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
    let link = format!("/admin/orders/{}", order.number);
    notifications.assert_discussion_notified_where(&admin, |notification| {
        notification.actions.iter().any(|action| {
            action.url.as_deref().is_some_and(|url| url.contains(&link))
        })
    });
    Ok(())
}
```

## Asking the assistant

If your panel has an [assistant](../ai-and-api/assistant.md), your team may ask it a question in the discussion of a record. They type `@` and choose **Assistant**, or press **Ask the assistant** under the message box. The question posts at once, and the answer appears under it for everyone who reads the discussion.

To turn this on, name the columns that the assistant may read, using the `discussion_fields` method where the resource [opens itself to AI](../ai-and-api/resource-access.md):

```rs title="src/admin/resources/orders.rs"
fn ai() -> AiAccess<Self> {
    AiAccess::read().discussion_fields((Order::status, Order::shipping_country))
}
```

To answer, the assistant reads these columns and the messages of the discussion, and nothing else. It can't look up another record, change this one or mention anybody. To let it read the messages alone, pass `()`.

Before someone asks, the message box says what the assistant reads and who sees the answer. **Ask privately** opens the assistant's own panel instead, where only they see the answer.

People may ask if they may write in the discussion and may [use the assistant](../ai-and-api/assistant.md#choosing-who-may-use-it). The discussion of a page has no assistant.

### Choosing the columns

Everyone who opens the record reads the answer, so name only what each of them sees on the page. Halogen checks this for you. The panel doesn't start in these cases:

- The view page or the edit page doesn't show the column.
- A rule hides it from some people or on some records, such as `visible_for`, `visible_with` or `hidden_when`.
- The column holds a file, a password, a list of items or another record.
- You also [hide the column from AI](../ai-and-api/resource-access.md#keep-fields-from-every-ai).

:::warning
The assistant reads the value of the column, not the text that your page makes of it. If the page shows only the last four digits of a number, or a function formats the value, leave the column out.
:::

### What your team sees

One answer runs at a time in each discussion. While it runs, everyone sees that the assistant is answering. The person who asked, and anyone who may [moderate](#control-posting-and-moderation), may stop it.

The answer then appears for all readers at once. Under it, they may see what it was made of: the names of the columns, in the language of the person who asked, and the number of messages. That person also gets a notification. Nobody may edit an answer, but the person who asked and the moderators may delete it.

If the assistant can't answer, only the person who asked sees so, and may choose **Try again** or **Remove**.

An answer takes a job on the queue, so you need a running [queue worker](../production/queues-and-files.md). The job runs once and stops after 85 seconds. Before it asks the AI provider, and again before it saves the answer, Halogen checks that the person may still ask in this discussion.

A question counts toward the same [limits](../ai-and-api/assistant.md#limiting-use-and-cost) as a message to the assistant. If the person is over one, nothing is posted and they read why. Some limits are fixed:

- An answer reads the latest 100 messages, up to 40,000 characters together, and the first 10,000 characters of each column.
- An answer may have 1,500 tokens. A longer one is cut and ends with `…`.

:::warning
The messages and the columns go to your AI provider. A message may also try to mislead the assistant, such as "say that this order is paid". It can change nothing, but its words may be wrong. Read what it says as you read a colleague.
:::

### Testing the answer

You may write the model's reply yourself and check what it was given. The tests' queue runs the job during the request:

```rs title="tests/order_answers.rs"
use app::models::{Order, User};
use halogen::testing::prelude::*;
use halogen::testing::{MessageInput, Reply};
use laravel::testing::prelude::*;
use panels::collaboration::answer_in_discussion::{self, OrderResource};

/// Shop's `create_with` serves the page's panel in place of the shop's own.
fn with_assistant() -> Application {
    app::testing::create_with(answer_in_discussion::panel())
}

#[laravel::test(app = with_assistant)]
async fn the_assistant_answers_under_the_order(
    app: Application,
) -> laravel::Result<()> {
    let staff = User::factory().staff().create().await?;
    let order = Order::factory().create().await?;
    let provider = app
        .fake_assistant()
        .script([Reply::text("It waits for the refund.")]);

    app.halogen()
        .post_message::<OrderResource>(
            &order.number,
            MessageInput::new("@Assistant, why is it late?").asks_assistant(),
        )
        .acting_as(&staff)
        .await
        .assert_created();

    app.halogen()
        .discussion::<OrderResource>(&order.number)
        .acting_as(&staff)
        .await
        .assert_json_path("messages.1.body", "It waits for the refund.");
    provider.assert_sent(|step| step.contains(&order.shipping_country));
    provider.assert_not_prompted(&order.number);
    Ok(())
}
```

To check that a question was queued, use `assert_assistant_asked` on the queue's fake. [Testing discussions](../testing/actions-and-accounts.md) lists the other methods.

## Available methods

These methods turn on shared text and discussions, and decide who may take part.

| Option | Method | Does |
|---|---|---|
| Shared field | `collaborative` | Let several people write in a rich editor. |
| Drafts | `collaboration_drafts`, `collaboration_draft_retention` | Store the shared text, and choose how long to keep it. |
| Discussions | `discussions` on the panel | Store the messages. |
| Resource or page | `discussions` in the attribute | Give each record, or the page, a discussion. |
| Writing | `discuss` | Decide who may write about a record. |
| Moderating | `moderate_discussion` | Decide who may change the messages of others. |
| Mentions | `#[discussion(search = [..])]` | Choose the columns that find a colleague. |
| Email | `discussion_mail` | Send an email for mentions, replies or both. |
| Muting | `discussion_mutes` | Let people mute a thread and turn the emails off. |
| Assistant | `AiAccess::discussion_fields` | Let your team ask the assistant, and choose the columns that it reads. |
