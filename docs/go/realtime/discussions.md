---
title: Discuss records and pages
description: Add record and page discussions with replies, mentions and queued notifications that check each recipient's access before delivery.
type: how-to
related:
  - notifications/database
  - users-and-access/policies
  - realtime/set-up
  - testing/events-and-notifications
prerequisites:
  - concepts/authorization
---

Give each order a discussion of its own, or let the team share a thread on the shipping desk. Readers receive mentions and replies through the [database notifications](../notifications/database.md), so set those up first.

## Turn discussions on

Run the installer with the `--discussions` flag, beside the renderer that every run names:

```shell
laravel halogen:install --renderer halogenhq.dev/halogen/react --discussions
```

It writes the store in `admin/discussions.go`, `discussions.New[models.User]("halogen_discussion_messages")`, and the migration of its table. Add the `{Name, Run}` line that it prints to `All` in `database/migrations/migrations.go`, then run `migrate`. When the panel's package exists, the installer prints the setter instead of adding it.

Give the store to the panel, beside its notification store. The panel registers both:

::include[../../../go/examples/shop/docs/realtime/discussions/admin/panel.go#realtime/discussions/1]{meta='title="admin/panel.go"'}

With `Broadcasting`, open pages follow the changes, and without it they still store and read messages. A panel with discussions and no notification store fails the boot:

```text
halogen: the admin panel's discussions notify through its database notifications: add DatabaseNotifications to the panel
```

## Keep the messages

The store keeps each message in its table: a ULID, the author's key, which may be null, the panel, and the context's type and key, and a reply its root message's key. The row keeps the Markdown, the mentions and the times of the message's creation, last edit and deletion.

The mention picker searches the users' `name` column. `Search("name", "email")` on the store names other columns.

Every panel with discussions takes the same store, and the application refuses to start when two panels bring different ones. Once an author's account is deleted, readers see **Former user**.

## Give a resource's records a discussion

Turn the resource's discussions on with `Discussions`, and give its policy the discussion's abilities:

::include[../../../go/examples/shop/docs/realtime/discussions/admin/orders.go#realtime/discussions/3]{meta='title="admin/orders.go"'}

**Discussion** shows in the headers of the View and Edit pages, and `discussion` is a reserved segment under a record. The sheet counts the messages of other people that this browser hasn't marked as read. A nested resource's records take no discussion of their own, and the boot asks you to move `Discussions` to its parent.

## Give a page a discussion

On the shipping desk, `Discussions` turns the page's discussion on. `MountFunc` counts the user's processing orders through the resource's `ScopedQuery`, and the form shows the count as **Orders to ship**.

::include[../../../go/examples/shop/docs/realtime/discussions/admin/shipping_desk.go#realtime/discussions/4]{meta='title="admin/shipping_desk.go"'}

The page's access ability decides who reads its discussion, and `ModerateDiscussionFor` who edits and deletes the others' messages, nobody unless set. Each tenant has a thread of its own, keyed by the tenant, and a panel without tenants keys the page's thread by nothing.

## Decide who reads and who writes

A reader of a record's discussion has View or Edit access to it within the resource's scope, and a record outside that scope answers `404`. Posting and replying take the policy's `Discuss`, which follows reading unless set. Authors edit and delete their own messages, and changing another's takes `ModerateDiscussion`, denied unless set:

::include[../../../go/examples/shop/docs/realtime/discussions/policies/orders.go#realtime/discussions/5]{meta='title="policies/orders.go"'}

A reader who may not post sees **You can read this discussion but not post in it.**, and a request that posts anyway answers `403`.

## Write messages

The sheet loads the latest 50 messages first and pages back to older ones. A message holds up to 10,000 characters of Markdown, whose raw HTML Halogen escapes and whose rendering it sanitizes.

Replies go one level deep. Deleting a message leaves a placeholder and closes its thread to replies. Posting and editing share a limit of 30 a minute per user in one context type, and the browser keeps the read markers per user and context.

## Mention someone

The picker offers eight readers at a time who may read the context, the author aside. A message mentions up to 20 users. A reply also notifies the thread's participants, and an edit the users it adds.

Each recipient's panel, tenant and context are checked before delivery, and a key that fails sends nothing. The queued delivery loads the recipient again and checks again, so a recipient who loses access while it waits receives nothing.

## Mail the notifications too

`DiscussionMail` with `halogen.DiscussionReasonMention` emails the mentioned readers beside notifying them in the panel:

::include[../../../go/examples/shop/docs/realtime/discussions/mail/panel.go#realtime/discussions/6]{meta='title="admin/panel.go"'}

`halogen.DiscussionReasonReply` adds the replies. Mail needs `Discussions` and a user type that is a `mail.Recipient`, or the boot fails. Its queued job, `SendDiscussionEmail`, checks access again before it sends, and tries three times, ten seconds and then a minute apart.

## Run discussions in several panels and under tenants

The panels' paths keep their discussions apart, even about one order. A delivery keeps the panel and the tenant that it started in, and its link returns there after checking the membership again.

## See messages as they're posted

`halogen.DiscussionChanged` carries the message's ID, and an open sheet loads again as its reader, older pages included. Without a Reverb connection, the sheet polls every ten seconds. A dropped socket doesn't turn polling on.

`halogen:prune` deletes the threads of deleted records.

## Test it

Post as staff and check the admin's notification, through `halogentest`'s helpers and Laravel for Go's notification fake:

::include[../../../go/examples/shop/docs/realtime/discussions/tests/orders_test.go#realtime/discussions/7]{meta='title="tests/orders_test.go"'}

`halogentest.PostMessage` posts as the sheet's composer does, and `NewMessageInput(..).Mention(user)` mentions a user by their key. `AssertDiscussionNotified` reads the fake's notifications of the user, and `DeliverDiscussionNotification` runs the queued delivery's checks. `Discussion`, `PageDiscussion` and `ReadDiscussionThread` read a thread as its sheet does. Test a recipient who loses access before the delivery too, as [Event and notification tests](../testing/events-and-notifications.md) shows.

## See also

- How-to: [Keep database notifications](../notifications/database.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Set up broadcasting](set-up.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
