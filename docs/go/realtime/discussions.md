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

Put a discussion beside an order or shipping page, with replies and mentions checked against each reader's access. Configure [database notifications](../notifications/database.md) before adding the message store.

## Turn discussions on

`laravel halogen:install --discussions` writes the store, `discussions.New[models.User]("halogen_discussion_messages")` in `admin/discussions.go`, and the migration of its table. List the store in `laravel.Options.Packages` in `bootstrap/app.go`, before the panel, and register it after the notification store:

::include[../../../go/examples/shop/docs/realtime/discussions/admin/panel.go#realtime/discussions/1]{meta='title="admin/panel.go"'}

Storage and reading work without broadcasting. Missing database notifications fail boot:

```text
halogen: the admin panel's discussions notify through its database notifications: add DatabaseNotifications to the panel
```

## Keep the messages

The store keeps each message in its table: a ULID, the author's nullable key, the panel, the context's type and key, the root message's key for a reply, the Markdown body, the mentions and the times of its creation, its last edit and its deletion. The panel refuses a store that the application doesn't list among its packages, whose channel would deliver nothing.

A deleted author becomes **Former user**. Page contexts use the tenant's key, or an empty key outside tenancy.

## Give a resource's records a discussion

Turn the resource's discussions on with `Discussions`, and give its policy the discussion's abilities:

::include[../../../go/examples/shop/docs/realtime/discussions/admin/orders.go#realtime/discussions/3]{meta='title="admin/orders.go"'}

View and Edit headers gain **Discussion**. Its record route reserves the `discussion` segment under a record. The sheet counts messages from others not yet seen in this browser. A nested resource's records take no discussion of their own: the boot asks for its parent's instead.

## Give a page a discussion

Turn the page's discussion on, and optionally allow moderation:

::include[../../../go/examples/shop/docs/realtime/discussions/admin/shipping_desk.go#realtime/discussions/4]{meta='title="admin/shipping_desk.go"'}

Tenant pages hold a separate thread per tenant. Page admission controls who can read the context, and `ModerateDiscussionFor` who edits and deletes the others' messages, nobody unless set.

## Decide who reads and who writes

Record readers need scoped View or Edit access. A record outside scope returns `404`. Posting uses the policy's `Discuss`, read access unless set. Authors can edit and delete their messages; moderating another author's message requires `ModerateDiscussion`, denied unless set:

::include[../../../go/examples/shop/docs/realtime/discussions/policies/orders.go#realtime/discussions/5]{meta='title="policies/orders.go"'}

A read-only participant sees **You can read this discussion but not post in it.** A forged write still returns `403`.

## Write messages

Messages accept at most 10,000 characters of Markdown. Raw HTML is escaped and rendered content sanitized. The sheet loads the latest 50 messages and pages backward. Replies remain one level deep; a deleted parent accepts no replies.

Deletion preserves the thread with a placeholder. Posting and editing are limited to 30 a minute per user in one context type. Read markers live in the browser for each user and context.

## Mention someone

The picker offers eight eligible readers at a time and excludes the author. Messages can mention 20 users. Each recipient must retain panel, context and tenant access. Forged or ineligible keys don't trigger delivery.

Replies notify thread participants; edits notify added mentions. Queued delivery reloads the recipient and repeats access checks, so lost access while waiting prevents notification.

## Mail the notifications too

Choose which reasons also send mail:

::include[../../../go/examples/shop/docs/realtime/discussions/mail/panel.go#realtime/discussions/6]{meta='title="admin/panel.go"'}

`halogen.DiscussionReasonMention` and `DiscussionReasonReply` are independent choices. Mail needs discussions and a user type that is a `mail.Recipient`. Its queued job, `SendDiscussionEmail`, checks access again before sending and tries three times, ten seconds and then a minute apart.

## Run discussions in several panels and under tenants

Panel paths separate contexts even for the same record. Delivery remembers the originating panel and tenant; links return to that context and membership is checked again.

## See messages as they're posted

`halogen.DiscussionChanged` identifies a changed message. Open sheets reload as their readers, including loaded older pages. Without a configured Reverb connection they poll every ten seconds. Losing an already configured socket doesn't enable polling.

`halogen:prune` removes discussions whose records were deleted.

## Test it

Exercise discussion routes and delivery with `halogentest`'s helpers and Laravel for Go's notification fake:

::include[../../../go/examples/shop/docs/realtime/discussions/tests/orders_test.go#realtime/discussions/7]{meta='title="tests/orders_test.go"'}

`halogentest.PostMessage` posts as the sheet's composer does, and `NewMessageInput(..).Mention(user)` mentions by the user's key. `AssertDiscussionNotified` reads the fake's notifications of the user, and `DeliverDiscussionNotification` runs the queued delivery's checks. `Discussion`, `PageDiscussion` and `ReadDiscussionThread` read a thread as its sheet does.

## See also

- How-to: [Keep database notifications](../notifications/database.md)
- Reference: [Policy methods](../users-and-access/policies.md)
- How-to: [Set up broadcasting](set-up.md)
- Explanation: [Policies and record scopes](../concepts/authorization.md)
