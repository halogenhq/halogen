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

`halogen.Notification` builds the message shared by toast, database and broadcast delivery.

## Usage

Create the content before choosing its delivery. `halogen.NewNotification` takes the title and defaults to `schema.StatusInfo`:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/saved.go#notifications/reference/1]{meta='title="notifications/saved.go"'}

**Binds to:** no model column. A notification is message content, independent of a resource.

**Compiles only on:** `SendToDatabase` and `Broadcast` take an `auth.Authenticatable` recipient. A run of a record action takes the URL that the resource's `RunURL[A]` returns, where `A` authorizes a record of the resource's model for its user.

## Options

| Option | Method | Takes | Does |
|---|---|---|---|
| [Title](#title) | `NewNotification` | `string` | Constructs the message with an info status. |
| [Body](#body) | `Body`, `MarkdownBody` | `string` or an `i18n.Label`; Markdown `string` | Places text below the title. |
| [Status](#status) | `Status` | `schema.Status` | Sets the default icon and icon color. |
| [Background](#background) | `Color` | `schema.Color` | Tints the background. |
| [Icon](#icon) | `Icon`, `IconColor` | `schema.Icon`; `schema.Color` | Overrides the status appearance. |
| [Actions](#actions) | `Actions` | `...*halogen.NotificationAction` | Adds the follow-up actions. |
| [Lifetime](#lifetime) | `Duration`, `Persistent` | `time.Duration`; no argument | Chooses timed or manual dismissal. |

[Show a toast](toasts.md) covers request delivery and panel placement. Database and broadcast delivery use the same content options.

## Content

### Title

Pass a readable outcome to `NewNotification`, such as **Order #10263 shipped.** Titles are application text, not action IDs. An action's `Handle` passes a title to `action.Success` or `action.Danger`, or a whole notification to `action.Notify`.

[NewNotification](https://pkg.go.dev/halogenhq.dev/halogen#NewNotification).

### Status

The statuses are constants of package `schema`. `schema.StatusSuccess` confirms a completed operation:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipped.go#notifications/reference/2]{meta='title="notifications/shipped.go"'}

`schema.StatusWarning` calls attention to a condition the user can address:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/out_of_stock.go#notifications/reference/3]{meta='title="notifications/out_of_stock.go"'}

`schema.StatusDanger` reports a failure and uses immediate screen-reader announcements:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipping_failed.go#notifications/reference/4]{meta='title="notifications/shipping_failed.go"'}

`schema.StatusInfo` is the default. Status determines the fallback icon and icon color; a separate background color is optional.

[Status option](https://pkg.go.dev/halogenhq.dev/halogen#Notification.Status).

### Body

`Body` shows plain text beneath the title, as it is written:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/stock.go#notifications/reference/5]{meta='title="notifications/stock.go"'}

It also takes a label of one of your [catalogs](../panels/languages.md#label-your-own-fields-from-a-catalog), which reads in the locale of the context that `Send`, `SendToDatabase` or `Broadcast` takes. A stored message keeps those words.

`MarkdownBody` supports tables and strikethrough as well as emphasis. The server renders it to HTML and keeps only the elements and link schemes that the rich editor's content keeps, so a body built from what users wrote can't run script in the panel. Calling either body method clears the other body representation.

[Body options](https://pkg.go.dev/halogenhq.dev/halogen#Notification.MarkdownBody).

### Background

Set `Color` to tint the background. This sample also formats the order number with Markdown:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/gift.go#notifications/reference/6]{meta='title="notifications/gift.go"'}

The background color doesn't change the status or its announcement priority.

[Background option](https://pkg.go.dev/halogenhq.dev/halogen#Notification.Color).

### Icon

`Icon` replaces the status icon without changing the status:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipping.go#notifications/reference/7]{meta='title="notifications/shipping.go"'}

`IconColor` replaces the icon's color:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/shipping_colored.go#notifications/reference/8]{meta='title="notifications/shipping_colored.go"'}

An icon is a [Lucide name](../../shared/icons.md), such as `truck`. A color is one of the six [`schema.Color`](https://pkg.go.dev/halogenhq.dev/halogen/schema#Color) values, `ColorPrimary`, `ColorGray`, `ColorInfo`, `ColorSuccess`, `ColorWarning` and `ColorDanger`, or `custom:<name>` for one that the panel's `Colors` registers.

[Icon options](https://pkg.go.dev/halogenhq.dev/halogen#Notification.IconColor).

## Follow-up work

### Actions

Pass labelled `halogen.NewNotificationAction` builders to `Actions`. They appear as links by default:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/order.go#notifications/reference/9]{meta='title="notifications/order.go"'}

The label derives the action's kebab-case name by the [contract's naming rule](../../shared/schema.md#identifiers), and `Label` replaces the label shown while keeping that name. `Link`, `Button` and `IconButton` choose the trigger, and `Icon`, `Color` and `Tooltip` its look. `Label` and `Tooltip` take a `string` or an `i18n.Label`, as `Body` does.

| Behaviour | Method | Result |
|---|---|---|
| Link | `URL(url)` | Opens the URL. |
| Another tab | `OpenURLInNewTab()` | Keeps the panel page open. |
| Record action | `RunURL(url)` | Posts to the record action without a modal. |
| Dismissal | `Close()` | Closes after selection. |
| Read state | `MarkAsRead()`, `MarkAsUnread()` | Changes stored-message state. |

The run below collects no input. List `MarkAsShipped` in the orders resource's `RecordActions`:

::include[../../../go/examples/shop/docs/notifications/reference/admin/orders.go#notifications/reference/10]{meta='title="admin/orders.go"'}

`RunURL` gives the endpoint of the record action in the panel and tenant of the request on `ctx`. It returns an error when the resource lists no such record action, when the action collects input, which a notification has no modal for, or when `ctx` carries no panel's request or its panel doesn't list the resource. The endpoint runs the action as its row's trigger does: the server checks the resource's scope, the action's visibility, disabled state, `Authorize` and rate limit. An absent registration or out-of-scope record returns `404`.

A link, or an action with neither URL nor run, dismisses a toast automatically. A run retains it unless `Close()` is set. Stored-message read-state changes happen before same-tab navigation or a run; another-tab navigation opens immediately while the request proceeds.

URLs must be relative or use `http`, `https`, `mailto` or `tel`, and a run's URL relative or `http` or `https`. All three delivery methods return an error for an unsafe URL before delivering anything:

```text
halogen: the open action of the notification "Ready" opens javascript:alert(1): a notification's action opens a relative URL, or one whose scheme is http, https, mailto or tel
```

[Notification actions](https://pkg.go.dev/halogenhq.dev/halogen#NotificationAction).

### Lifetime

Use `Persistent` for a message that should wait for a decision:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/price_list.go#notifications/reference/12]{meta='title="notifications/price_list.go"'}

Use `Duration` for timed dismissal:

::include[../../../go/examples/shop/docs/notifications/reference/notifications/saved_for_ten_seconds.go#notifications/reference/13]{meta='title="notifications/saved.go"'}

The builder writes the duration in milliseconds. Without either setting, the renderer chooses the timeout. The last lifetime setting wins. Stored messages remain in the database until removed, regardless of toast duration.

[Lifetime options](https://pkg.go.dev/halogenhq.dev/halogen#Notification.Duration).

## Testing

`halogentest.AssertNotified` checks a flashed toast's status and title after a request, and `Toast()` returns the message as it reads in English, for a test of its content. Stored delivery goes through Laravel for Go's notification fake, as [Keep database notifications](database.md#test-recipients-and-content) shows with `halogentest.AssertDatabaseNotificationSent`. A preview illustrates content; it neither sends nor stores the message.

## See also

- How-to: [Show a toast](toasts.md)
- How-to: [Keep database notifications](database.md)
- How-to: [Broadcast a notification](broadcast.md)
