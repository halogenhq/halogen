---
title: Notification options
description: Look up notification content, appearance, lifetime, follow-up actions and delivery requirements.
type: reference
related:
  - notifications/toasts
  - notifications/database
  - notifications/broadcast
  - testing/events-and-notifications
prerequisites:
  - notifications
filament: Notification
---

`Notification` defines the [message content](index.md) that toasts, stored messages and broadcasts share.

## Usage

Return a notification from a helper to choose delivery at the call site. `saved_notification` supplies only a title, so the message uses `Status::Info`.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/1]{meta='title="src/notifications/saved.rs" preview="An info toast titled Saved."'}

**Binds to** no model column. A message can stand alone.

**Compiles only on** recipients that implement `Receives<Database> + Sync` for storage or `Authenticatable` for broadcasts. A record action requires `R: ModelResource` and `A: Action<R, Input = ()>`.

## Options

| Option | Method | Takes | Effect |
|---|---|---|---|
| [Title](#title) | `new` | `impl Into<Label>` | Creates an informational message |
| [Status](#status) | `status` | `Status` | Selects default icon, color and announcement priority |
| [Body](#body) | `body`, `markdown_body` | `impl Into<Label>`, Markdown `&str` | Adds detail below the title |
| [Background](#background) | `color` | `Color` | Tints the message |
| [Icon](#icon) | `icon`, `icon_color` | `Icon`, `Color` | Overrides the status defaults |
| [Actions](#actions) | `actions` | Iterable of `NotificationAction` | Replaces the actions |
| [Lifetime](#lifetime) | `duration`, `persistent` | `impl Into<ZonedDateTimeArithmetic>`, no argument | Sets dismissal behavior |

Choose [toast placement](toasts.md#place-the-messages) on the panel.

## Content

### Title

Give `Notification::new` an outcome the user can recognize, such as **Order #10263 shipped.** It takes words, or a catalog's label, which reads in the locale that the notification is sent in. A result that accepts a notification can also take a `String`, a `&str` or a `Label` for the title.

### Status

Use `Status::Success` to confirm that an order shipped.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/2]{meta='preview="A success toast titled Order #10263 shipped."'}

Choose `Status::Warning` when the user can act on a condition such as depleted stock.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/3]{meta='preview="A warning toast titled Pulse Sport Earbuds is out of stock."'}

Use `Status::Danger` for a failed shipment. Screen readers announce it immediately.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/4]{meta='preview="A danger toast titled Order #10263 could not be shipped."'}

All other statuses use polite announcements. Each status supplies a default icon and icon color.

### Body

Use `body` for plain text. The stock receipt puts the quantity and product name below the title.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/5]{meta='preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."'}

`body` also takes a [catalog key](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the locale of the request that builds the message. A stored message keeps those words.

For emphasis, tables or strikethrough, pass Markdown to `markdown_body`. The server renders it and applies the rich editor's HTML sanitization rules. The last body method replaces the earlier content.

### Background

`gift_notification` uses Markdown to emphasize the order number and `color` to tint the background.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/6]{meta='preview="An info-tinted Gift order toast with order number #10263 in bold in its body."'}

Changing the background leaves status and announcement priority intact.

### Icon

Choose a truck with `icon` to distinguish shipping messages.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/7]{meta='preview="An Order #10263 shipped toast with a truck icon."'}

Set `icon_color` to draw the truck in the panel's primary color.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/8]{meta='preview="An Order #10263 shipped toast with a primary-colored truck icon."'}

See [icons](../panels/icons.md) and [colors](../panels/colors.md) for available values.

## Follow-up work

### Actions

Pass the complete action list to `actions`. **View order** uses the default link presentation. **Dismiss** uses a button that closes the message.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/9]{meta='preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."'}

The [naming rule](../../resources/labels-and-urls.md#routes) turns each label into a kebab-case action name. Use [trigger options](../actions/placing-actions.md) for links, buttons, icon buttons, size, badges, tooltips and label placement.

| Method | Behavior |
|---|---|
| `url(url)` | Navigate to the destination |
| `open_url_in_new_tab()` | Keep the panel open in the original tab |
| `run::<R, A>(&key)?` | Submit a record action without a modal |
| `close()` | Dismiss after selection |
| `mark_as_read()`, `mark_as_unread()` | Change a stored message's read state |

Register `MarkAsShipped` in `OrderResource::record_actions` before offering it on a toast. `run` takes the record's route key, the order's number.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/10]{meta='title="src/admin/resources/orders.rs"'}

The action must collect no input. The server checks scope, authorization, visibility, disabled state, password confirmation and rate limits. An unregistered action or inaccessible key returns `404`. URL construction requires the resource's panel.

A link or a destination-free action dismisses the toast. A run keeps it open unless you call `close()`. Read-state changes precede same-tab navigation and runs. A separate tab opens immediately while the change proceeds.

All three delivery paths check URLs. Use relative URLs or the `http`, `https`, `mailto` or `tel` scheme.

```text
the `open` action of the notification `Ready` opens `javascript:alert(1)`: a notification's action opens a relative URL, or one whose scheme is `http`, `https`, `mailto` or `tel`
```

### Lifetime

Keep a download link visible until the user dismisses it with `persistent()`.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/12]{meta='preview="A success toast titled Price list ready with a Download link and a close button."'}

For a timed confirmation, pass `duration` a length of time: a `std::time::Duration`, or a span such as `10.seconds()` with `laravel::time::ToSpan` imported. This one lasts ten seconds.

::include[../../../rust/examples/shop/docs/notifications/src/reference.rs#notifications/reference/13]

Halogen sends milliseconds. The last lifetime option wins. If you omit both, the renderer chooses the timeout. Toast dismissal leaves stored messages intact.

## Testing

Check the flashed title and status after an action. Use notification and broadcast fakes to verify recipients and content for each channel. A preview shows the message without delivering it.

## See also

- How-to: [Show a toast](toasts.md)
- How-to: [Keep database notifications](database.md)
- Testing: [Test events, notifications and realtime](../testing/events-and-notifications.md)
