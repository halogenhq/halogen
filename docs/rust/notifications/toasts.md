---
title: Show a toast
description: Send request feedback to the next panel page, choose toast placement and configure failed-request messages.
type: how-to
related:
  - notifications/reference
  - actions/results
  - notifications/database
  - notifications/broadcast
prerequisites:
  - concepts/writes
filament: Notification
---

Tell users what their request did on the next panel page. Return feedback from an action or send a [notification](reference.md) during the request.

## Return feedback from an action

Implement `Action<OrderResource>` for `MarkAsShipped`. The action checks `OrderPolicy::ship`, updates the status and shipment time, then returns the order number in a success toast.

::include[../../../rust/examples/shop/src/docs/notifications/toasts.rs#notifications/toasts/1]{meta='title="src/admin/actions/mark_as_shipped.rs"'}

Use `ActionResult::danger` for a failure or `ActionResult::notify` for a complete notification. Standard resource writes already confirm **Created.** and **Saved.**

## Send feedback from a hook or handler

In `ProductResource::after_save`, call `Notification::send` when an active product has zero stock. Keep the required name rule on your product form.

::include[../../../rust/examples/shop/src/docs/notifications/toasts.rs#notifications/toasts/2]{meta='title="src/admin/resources/products.rs"'}

The warning appears alongside the save confirmation. Each successful send appends to the request's `toasts` array in order. An unsafe action URL returns an error before the message joins the array.

A visible toast needs an Inertia request leading to a page. For work in a job, choose [database](database.md) or [broadcast](broadcast.md) delivery.

## Place the messages

Move the toast region to the top center with `Panel::notifications_position`.

::include[../../../rust/examples/shop/src/docs/notifications/toasts.rs#notifications/toasts/3]{meta='title="src/admin/mod.rs"'}

Choose `TopStart`, `TopCenter`, `TopEnd`, `BottomStart`, `BottomCenter` or the default `BottomEnd`. Start and end follow writing direction. Alignment applies from the `sm` breakpoint. Bottom positions leave space for sticky form actions.

The localized **Notifications** region announces danger messages immediately. Other statuses use polite announcements.

## Word failed-request messages

Give a `413` response an upload-specific message with `Panel::error_notification`. Match the wording to your actual file limit.

::include[../../../rust/examples/shop/src/docs/notifications/toasts.rs#notifications/toasts/4]{meta='title="src/admin/mod.rs"'}

The setting changes the message only. Failed saves keep input. Validation errors appear beside fields. Policy denials keep their reasons. Server failures use configured or generic text. Debug mode can add a source location.

Boot rejects non-error statuses and `422`. With `without_error_notifications()`, a failed save can open an error page. Inertia handles refusals that precede panel handling. See [failed-request feedback](../panels/errors.md).

## Check delivery and follow-up actions

Use [action assertions](../testing/actions.md) to check title and status after [a write](../concepts/writes.md). Test denied actions and invalid input too.

If a toast is missing, check the response destination. If a follow-up action returns `404`, check its registration in `record_actions`, its route key and the record's scope.

## See also

- Reference: [Notification options](reference.md)
- How-to: [Show the result](../actions/results.md)
- Testing: [Test actions](../testing/actions.md)
