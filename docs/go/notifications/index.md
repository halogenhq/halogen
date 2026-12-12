---
title: Notifications and delivery
description: Choose toast, database or broadcast delivery for messages that panel users can read and act on.
type: explanation
related:
  - notifications/toasts
  - notifications/database
  - notifications/broadcast
  - notifications/reference
prerequisites:
  - concepts/writes
filament: Notifications
---

Notifications carry a title, status and optional body and actions. Choose delivery by when the user needs the message and whether it must survive a closed page.

[How a panel handles a request](../concepts/request-lifecycle.md) explains where actions and resource hooks can produce messages. [Notification options](reference.md) defines the content shared by all three deliveries.

## Delivery choices

| Delivery | What the user receives | Use in Shop |
|---|---|---|
| Toast | A message on the page reached by the request | Confirm an order was shipped. |
| Database | A message retained behind the notification bell | Keep a low-stock warning until someone reads it. |
| Broadcast | A toast on connected pages for one user | Tell an admin about stock changes while the panel is open. |

A toast uses the current request: `Send(ctx)` adds it to the toasts of the panel's request on `ctx`. A queued job has no following page, so it needs database or broadcast delivery. Broadcasting alone doesn't retain a message. Store it with `SendToDatabase` first, then `Broadcast` the same value when it needs both deliveries: neither send changes the notification.

Database messages belong to a user across panels and tenants. A resource URL in the message still requires that resource's policy and scope when opened. Receiving a notification grants no record access.

## Why it works this way

The same notification content serves each delivery, as in Filament's notification builder. Delivery stays explicit: a success toast confirms the request the user made, while the bell keeps work they may return to later. This prevents a transient confirmation from filling the stored list and prevents a live event from being mistaken for durable storage.

Each send checks action URLs and returns an error for an unsafe one before delivering anything. Storage and broadcast errors return to your code. Storing and broadcasting are separate operations; failure of the second leaves the first intact.

## Guides

- [Show a toast](toasts.md): send feedback after a request and choose its placement.
- [Keep database notifications](database.md): register storage, deliver messages and prune read messages.
- [Broadcast a notification](broadcast.md): reach connected users through their private channels.

## Reference

- [Notification options](reference.md): content, appearance, lifetime and actions.

Laravel for Go's notification fake intercepts stored delivery, and `halogentest.AssertDatabaseNotificationSent` checks it, as [Keep database notifications](database.md#test-recipients-and-content) shows. Test the intended recipient as well as the title; a correct message sent to the wrong user is still a failure.

## See also

- How-to: [Show a toast](toasts.md)
- How-to: [Write an action](../actions/write-an-action.md)
- Explanation: [How a panel handles a request](../concepts/request-lifecycle.md)
