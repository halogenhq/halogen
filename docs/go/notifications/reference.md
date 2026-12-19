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

`halogen.Notification` builds the [message content](index.md) that toasts, stored messages and broadcasts share.

## Usage

Build the content in a function and choose its delivery where you call it. `halogen.NewNotification` takes the title and defaults to `schema.StatusInfo`:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/saved.go#notifications/reference/1]{meta='title="notifications/saved.go"'}

**Binds to:** no model column. A message stands alone.

**Compiles only on:** `SendToDatabase` and `Broadcast` take an `auth.Authenticatable` recipient. A run of a record action takes the URL that the resource's `RunURL[A]` returns, where `A` authorizes a record of the resource's model for its user.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Title](#title) | `NewNotification` | `string` or an `i18n.Label` | Builds the message with an info status |
| [Status](#status) | `Status` | `schema.Status` | Sets the default icon, its color and the announcement's priority |
| [Body](#body) | `Body`, `MarkdownBody` | `string` or an `i18n.Label`; Markdown `string` | Places text below the title |
| [Background](#background) | `Color` | `schema.Color` | Tints the message |
| [Icon](#icon) | `Icon`, `IconColor` | `schema.Icon`; `schema.Color` | Overrides the status's icon and its color |
| [Actions](#actions) | `Actions` | `...*halogen.NotificationAction` | Adds the follow-up actions |
| [Lifetime](#lifetime) | `Duration`, `Persistent` | `time.Duration`; nothing | Chooses timed or manual dismissal |

[Show a toast](toasts.md) covers delivery in a request and the [toasts' place](toasts.md#place-the-messages) on the panel. Stored messages and broadcasts take the same options.

## Content

### Title

Pass `NewNotification` an outcome that the user recognizes, such as **Order #10263 shipped.** A title is the application's text, never an action's ID. It takes words, or a catalog's label, which reads in the locale that the notification is sent in. An action's `Handle` passes a title to `action.Success` or `action.Danger`, or a whole notification to `action.Notify`.

[NewNotification](https://pkg.go.dev/halogenhq.dev/halogen#NewNotification).

### Status

The statuses are constants of package `schema`. `schema.StatusSuccess` confirms that an order shipped:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipped.go#notifications/reference/2]{meta='title="notifications/shipped.go"'}

`schema.StatusWarning` calls attention to a condition that the user can act on, such as depleted stock:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/out_of_stock.go#notifications/reference/3]{meta='title="notifications/out_of_stock.go"'}

`schema.StatusDanger` reports a failed shipment, and screen readers announce it at once:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipping_failed.go#notifications/reference/4]{meta='title="notifications/shipping_failed.go"'}

Every other status, `schema.StatusInfo` by default, is announced politely. Each status gives a default icon and icon color.

[Status option](https://pkg.go.dev/halogenhq.dev/halogen#Notification.Status).

### Body

`Body` shows plain text below the title, as it is written. The stock receipt puts the quantity and the product's name there:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/stock.go#notifications/reference/5]{meta='title="notifications/stock.go"'}

It also takes a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the locale of the context that `Send`, `SendToDatabase` or `Broadcast` takes. A stored message keeps those words.

For emphasis, tables or strikethrough, pass Markdown to `MarkdownBody`. The server renders it to HTML and keeps only the elements and link schemes that the rich editor's content keeps, so a body built from what users wrote can't run script in the panel. The last body method replaces the other's content.

[Body options](https://pkg.go.dev/halogenhq.dev/halogen#Notification.MarkdownBody).

### Background

`Color` tints the background. This sample also sets the order number in bold with Markdown:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/gift.go#notifications/reference/6]{meta='title="notifications/gift.go"'}

The background leaves the status and its announcement's priority as they are.

[Background option](https://pkg.go.dev/halogenhq.dev/halogen#Notification.Color).

### Icon

`Icon` replaces the status's icon without changing the status. A truck sets shipping messages apart:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipping.go#notifications/reference/7]{meta='title="notifications/shipping.go"'}

`IconColor` draws the truck in the panel's primary color:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipping_colored.go#notifications/reference/8]{meta='title="notifications/shipping_colored.go"'}

An icon is a [Lucide name](../../shared/icons.md), such as `truck`, or a custom icon from `schema.CustomIcon`. A color is one of the six [`schema.Color`](https://pkg.go.dev/halogenhq.dev/halogen/schema#Color) values, `ColorPrimary`, `ColorGray`, `ColorInfo`, `ColorSuccess`, `ColorWarning` and `ColorDanger`, or `custom:<name>` for one that the panel's `Colors` registers. [Icons](../panels/icons.md) and [Colors](../panels/colors.md) list both.

[Icon options](https://pkg.go.dev/halogenhq.dev/halogen#Notification.IconColor).

## Follow-up work

### Actions

Pass `Actions` the whole list of `halogen.NewNotificationAction` builders. **View order** shows as a link, the default, and **Dismiss** as a button that closes the message:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/order.go#notifications/reference/9]{meta='title="notifications/order.go"'}

The label gives the action its kebab-case name by the [contract's naming rule](../../shared/schema.md#identifiers), and `Label` replaces the label shown while keeping that name. `Link`, `Button` and `IconButton` choose the trigger, and `Icon`, `Color` and `Tooltip` its look, as [an action's trigger](../actions/placing-actions.md) does on a page. `Label` and `Tooltip` take a `string` or an `i18n.Label`, as `Body` does.

| Method | Behavior |
|---|---|
| `URL(url)` | Opens the URL |
| `OpenURLInNewTab()` | Keeps the panel open in its own tab |
| `RunURL(url)` | Posts to the record action without a modal |
| `Close()` | Closes the message once the user picks the action |
| `MarkAsRead()`, `MarkAsUnread()` | Changes a stored message's read state |

List `MarkAsShipped` in the orders resource's `RecordActions` before a toast offers it. The run collects no input:

::include[../../../go/examples/shop/docs/notifications/reference/admin/orders.go#notifications/reference/10]{meta='title="admin/orders.go"'}

`RunURL` gives the endpoint of the record action in the panel and the tenant of the request on `ctx`. It returns an error when the resource lists no such record action, when the action collects input, which a notification has no modal for, or when `ctx` carries no panel's request or its panel doesn't list the resource. The endpoint runs the action as its row's trigger does: the server checks the resource's scope, the action's visibility and disabled state, `Authorize`, password confirmation and the rate limit. An action that isn't registered, or a record out of scope, answers `404`.

A link, or an action with neither a URL nor a run, closes a toast. A run keeps it open unless `Close()` is set. A change of read state happens before navigation in the same tab or a run. Another tab opens at once while the change proceeds.

A URL is relative or uses `http`, `https`, `mailto` or `tel`, and a run's URL is relative or uses `http` or `https`. All three delivery methods return an error for an unsafe URL before they deliver anything:

```text
halogen: the open action of the notification "Ready" opens javascript:alert(1): a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel
```

[Notification actions](https://pkg.go.dev/halogenhq.dev/halogen#NotificationAction).

### Lifetime

`Persistent` keeps a download link on screen until the user closes it:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/price_list.go#notifications/reference/12]{meta='title="notifications/price_list.go"'}

`Duration` takes a `time.Duration` for a timed confirmation. This one lasts ten seconds:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/saved_for_ten_seconds.go#notifications/reference/13]{meta='title="notifications/saved.go"'}

The builder writes the duration in milliseconds. The last lifetime setting wins, and without either the renderer chooses the timeout. Closing a toast leaves its stored message in the database.

[Lifetime options](https://pkg.go.dev/halogenhq.dev/halogen#Notification.Duration).

## Testing

`halogentest.AssertNotified` checks a flashed toast's status and title after a request, and `Toast(ctx)` returns the message as it reads in the locale of `ctx`, for a test of its content. Stored delivery goes through Laravel for Go's notification fake, which `halogentest.AssertDatabaseNotificationSent` reads, as [Keep database notifications](database.md#test-recipients-and-content) shows. A preview shows the message without delivering it.

## See also

- How-to: [Show a toast](toasts.md)
- How-to: [Keep database notifications](database.md)
- How-to: [Broadcast a notification](broadcast.md)
- Testing: [Test events, notifications and collaboration](../testing/events-and-notifications.md)
