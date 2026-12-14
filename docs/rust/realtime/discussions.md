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

Give each order its own discussion or let the team share a thread on the shipping desk. Configure [database notifications](../notifications/database.md) so readers can receive mentions and replies.

## Turn discussions on

Run `laravel halogen:install --discussions` to generate the model, module export and migration. Apply the migration. In `panel`, register `DatabaseNotification` before `DiscussionMessage`.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/1]{meta='title="src/admin/mod.rs"'}

`broadcasting` lets open pages follow changes. You can store and read messages without it. Omitting the notification store fails the boot check.

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

## Keep the messages

`#[halogen::discussion(user = User)]` supplies storage and recipient lookup. Each message has a ULID, nullable author key, panel, context type and key. A reply also holds its root message's key. The row stores Markdown, mentions and timestamps for creation, edits and deletion.

The macro rejects missing columns or a required author key. If the author leaves and their account is deleted, readers see **Former user**.

## Give a resource's records a discussion

Add `discussions` to the resource attribute alongside `OrderPolicy` and the record title. This `OrderResource` edits the number and notes and lets staff search by order number.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/3]{meta='title="src/admin/resources/orders.rs"'}

**Discussion** appears in the View and Edit headers. Reserve `discussion` as a record-page slug. The sheet counts messages from other people that this browser hasn't marked as read.

## Give a page a discussion

On `ShippingDeskPage`, add `discussions` to the page attribute. `mount` uses `OrderResource::scoped_query` to count processing orders for the user. `components` displays the count as **Orders to ship**.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/4]{meta='title="src/admin/pages/shipping_desk.rs"'}

`AdminPolicy::view_panel` controls page access. The page's `moderate_discussion` allows admins to moderate. Each tenant gets a separate page thread keyed by tenant. Without tenancy the context key is empty.

## Decide who reads and who writes

A record reader needs View or Edit access within the resource scope. A record outside that scope returns 404. Posting and replying follow read access unless you define `discuss`.

Add these two methods to `OrderPolicy`. `discuss` returns `Access` with a reason when the order is closed. `moderate_discussion` returns a Boolean based on the acting user's role.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/5]{meta='title="src/models/order.rs"'}

Authors can edit and delete their messages. Nobody can moderate someone else's message unless the policy allows it. A reader denied posting sees **You can read this discussion but not post in it.** A direct attempt returns 403.

## Write messages

The sheet loads the latest 50 messages first. Page backward for older messages. Each message accepts up to 10,000 Markdown characters. Halogen escapes raw HTML and sanitizes the rendered content.

Replies go one level deep. Deletion leaves a placeholder and closes the deleted parent to replies. Posting and editing share a limit of 30 per user per minute. The browser keeps read markers per user and context.

## Mention someone

The picker offers eight eligible readers at a time and leaves out the author. Mention up to 20 users per message. A reply also notifies thread participants. An edit notifies added mentions.

Delivery checks the panel, tenant and context for each recipient. An ineligible key sends nothing. The queued job reloads the recipient and checks again, so losing access while the job waits stops delivery.

## Mail the notifications too

Pass `DiscussionReason::Mention` to `Panel::discussion_mail` to email mentioned readers as well as notifying them in the panel.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/6]{meta='title="src/admin/mod.rs"'}

Add `DiscussionReason::Reply` independently for replies. Mail requires discussions and a user type that converts to a mail address. The job checks access again before sending and makes up to three attempts.

## Run discussions in several panels and under tenants

Panel paths separate discussions even for the same order. Delivery retains the originating panel and tenant. Links return to that context and membership is checked again.

## See messages as they're posted

`DiscussionChanged` sends the message ID. An open sheet reloads as its reader, including older pages already loaded. Without a configured Reverb connection the sheet polls every ten seconds. A dropped socket doesn't switch on polling.

Run `halogen:prune` to clear threads for deleted records.

## Test it

Run this test on the panel that registers the discussion store, with the `OrderResource` that declares `discussions`. `a_mention_notifies_the_admin` creates both users and an order. It posts as staff using the order number as the route key.

::include[../../../rust/examples/shop/docs/realtime/tests/samples/discussions.rs#realtime/discussions/7]{meta='title="tests/orders.rs"'}

`MessageInput::mention` identifies the recipient. The test checks the 201 response and uses the notification fake to check delivery to the admin. Also test a recipient who loses access before delivery. See [Event and notification tests](../testing/events-and-notifications.md).

## See also

- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Broadcast notifications](../notifications/broadcast.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
