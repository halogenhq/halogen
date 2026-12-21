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
  - users-and-access/authorization
---

Give each order a discussion of its own, or let the team share a thread on the shipping desk. Readers receive mentions and replies through the [database notifications](../notifications/database.md).

## Turn discussions on

Run `laravel halogen:install --discussions`, which writes the model, its module export and its migration, and apply the migration. In `panel`, register `DatabaseNotification` before `DiscussionMessage`.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/1]{meta='title="src/admin/mod.rs"'}

With `broadcasting`, open pages follow the changes, and without it they still store and read messages. A panel without the notification store fails its boot check.

```text
discussions notify through the panel's database notifications: call `database_notifications::<S>()` first
```

## Keep the messages

The generated `DiscussionMessage` derives `halogen::DiscussionStore` after its `#[model(..)]`. The derive implements `halogen::store::DiscussionStore`, which keeps the messages and finds their recipients among the `crate::models::User` records.

`#[discussion(..)]` takes two optional arguments. `user = Member` names another user model. `search = [User::name, User::email]` names the user's columns that the mention picker searches, which are `[User::name]` by default.

A message holds a ULID, its author's key, which may be null, the panel, and the context's type and key, and a reply its root message's key. The row keeps the Markdown, the mentions and the times of the message's creation, last edit and deletion.

The derive refuses a missing column or an author key that can't be null. Once an author's account is deleted, readers see **Former user**.

## Give a resource's records a discussion

Add `discussions` to the resource's arguments beside `OrderPolicy` and the record's title. This `OrderResource` edits an order's number and notes, and staff search it by number.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/3]{meta='title="src/admin/resources/orders.rs"'}

**Discussion** shows in the headers of the View and Edit pages, and `discussion` is a reserved slug of the record's pages. The sheet counts the messages of other people that this browser hasn't marked as read.

## Give a page a discussion

On `ShippingDeskPage`, add `discussions` to the page's arguments. `mount` counts the user's processing orders through `OrderResource::scoped_query`, and `components` shows the count as **Orders to ship**.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/4]{meta='title="src/admin/pages/shipping_desk.rs"'}

`AdminPolicy::view_panel` opens the page, and the page's `moderate_discussion` lets admins moderate. Each tenant has a thread of its own, keyed by the tenant, and a panel without tenants keys the page's thread by nothing.

## Decide who reads and who writes

A reader of a record's discussion has View or Edit access to it within the resource's scope, and a record outside that scope answers `404`. Posting and replying follow reading unless the policy has a `discuss`.

Add these two methods to `OrderPolicy`: `discuss` returns an `Access` with a reason when the order is closed, and `moderate_discussion` a `bool` of the acting user's role.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/5]{meta='title="src/models/order.rs"'}

Authors edit and delete their own messages, and only the policy's moderators change another's. A reader who may not post sees **You can read this discussion but not post in it.**, and a request that posts anyway answers `403`.

## Write messages

The sheet loads the latest 50 messages first and pages back to older ones. A message holds up to 10,000 characters of Markdown, whose raw HTML Halogen escapes and whose rendering it sanitizes.

Replies go one level deep. Deleting a message leaves a placeholder and closes its thread to replies. Posting and editing share a limit of 30 a minute per user, and the browser keeps the read markers per user and context.

## Mention someone

The picker offers eight readers at a time who may read the context, the author aside. A message mentions up to 20 users. A reply also notifies the thread's participants, and an edit the users it adds.

Each recipient's panel, tenant and context are checked before delivery, and a key that fails sends nothing. The queued job loads the recipient again and checks again, so a recipient who loses access while the job waits receives nothing.

## Mail the notifications too

`Panel::discussion_mail` with `DiscussionReason::Mention` emails the mentioned readers beside notifying them in the panel.

::include[../../../rust/examples/shop/docs/realtime/src/discussions.rs#realtime/discussions/6]{meta='title="src/admin/mod.rs"'}

`DiscussionReason::Reply` adds the replies. Mail needs discussions and a user type that converts into a mail address. The job checks access again before it sends, and tries up to three times.

## Run discussions in several panels and under tenants

The panels' paths keep their discussions apart, even about one order. A delivery keeps the panel and the tenant that it started in, and its link returns there after checking the membership again.

## See messages as they're posted

`DiscussionChanged` carries the message's ID, and an open sheet loads again as its reader, older pages included. Without a Reverb connection, the sheet polls every ten seconds. A dropped socket doesn't turn polling on.

`halogen:prune` deletes the threads of deleted records.

## Test it

Run this test on the panel that registers the discussion store, with the `OrderResource` that declares `discussions`. `a_mention_notifies_the_admin` creates both users and an order, and posts as staff with the order's number as its route key.

::include[../../../rust/examples/shop/docs/realtime/tests/samples/discussions.rs#realtime/discussions/7]{meta='title="tests/orders.rs"'}

`MessageInput::mention` names the recipient. The test checks the `201` and, through the notification fake, the delivery to the admin. Test a recipient who loses access before the delivery too, as [Event and notification tests](../testing/events-and-notifications.md) shows.

## See also

- Reference: [Policy methods](../../users-and-access/policies.md)
- How-to: [Broadcast notifications](../notifications/broadcast.md)
- Explanation: [Policies and record scopes](../../users-and-access/authorization.md#policies-and-scopes)
