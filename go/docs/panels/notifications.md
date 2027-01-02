# Notifications

Show a message after an action, keep messages for a user and reach the tabs they have open.

## Introduction

A notification is a short message for the user. You create one with a title:

```go title="notifications/saved.go" preview="An info toast titled Saved."
import "halogenhq.dev/halogen"

// SavedNotification tells the user that their change is saved.
func SavedNotification() *halogen.Notification {
	return halogen.NewNotification("Saved")
}

```

There are three ways to deliver it:

- **As a toast**, for the person whose click caused it. It appears in a corner and goes away by itself.
- **To the bell**, for a message the user should find later. It stays in your database until they remove it.
- **To open tabs**, for something that just happened. The user sees a toast in every tab they have open.

You may change [how the message looks](#options) in the same way for all three.

## Showing a toast

### After an action

Most toasts come from an [action](../actions/index.md). Return one with `action.Success`, or with `action.Danger` if something went wrong:

```go title="admin/mark_as_shipped.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// MarkAsShipped hands an open order to the carrier.
type MarkAsShipped struct{}

// Definition shows the action with a truck.
func (MarkAsShipped) Definition(d *action.Definition[models.Order, struct{}]) *action.Definition[models.Order, struct{}] {
	return d.Icon(schema.IconTruck)
}

// Authorize lets the team ship an open order.
func (MarkAsShipped) Authorize(ctx context.Context, user *models.User, order *models.Order) error {
	return policies.ShipOrder(order)(ctx, user)
}

// Handle ships order, with a toast that names it.
func (MarkAsShipped) Handle(ctx context.Context, order *models.Order, _ *models.User, _ struct{}) (*action.Result, error) {
	shipped := db.Values{"status": models.OrderStatusShipped, "shipped_at": date.Now(ctx).UTC()}
	if err := model.Update(ctx, order, shipped); err != nil {
		return nil, err
	}

	return action.Success("Order #" + order.Number + " shipped."), nil
}

```

If you need more than a title, pass a whole notification to `action.Notify`.

### From other code

In a hook or a handler, use the `Send` method. In this example, someone saves a product that has no stock left:

```go title="admin/products.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// WarnOutOfStock is the products' AfterSave hook: it warns the user who
// saves an active product that has no stock left.
func WarnOutOfStock(ctx context.Context, product *models.Product) error {
	if product.Status != models.ProductStatusActive || product.Stock > 0 {
		return nil
	}

	return halogen.NewNotification(product.Name + " is out of stock").
		Body("The store shows it as sold out until you restock it.").
		Status(schema.StatusWarning).
		Send(ctx)
}

```

You may send several during one request. They appear on the next page, in the order you sent them.

Outside a request of the panel, such as in a queued job, there is no page to show it on, so `Send` does nothing. Use the bell or a broadcast there.

If a save fails, the user sees a toast without any work of yours. You may [change its text](index.md#errors). Validation errors appear on the fields instead.

### Moving the toasts

By default, toasts appear at the bottom of the page, at the end of the line: on the right in English, and on the left in Arabic. You may move them using `NotificationsPosition`:

```go title="admin/panel.go"
NotificationsPosition(schema.NotificationsPositionTopCenter)
```

Choose the top or the bottom, and the start, the center or the end.

## Designing a notification

### Status

The status gives a notification its icon and color. By default it is an info message, and you may change that using `Status`. Use success for something that worked:

```go title="notifications/shipped.go" preview="A success toast titled Order #10263 shipped."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ShippedNotification confirms that an order left the warehouse.
func ShippedNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped.").Status(schema.StatusSuccess)
}

```

Use warning for something that needs attention soon:

```go title="notifications/out_of_stock.go" preview="A warning toast titled Pulse Sport Earbuds is out of stock."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// OutOfStockNotification warns that a product on sale has no stock left.
func OutOfStockNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds is out of stock").Status(schema.StatusWarning)
}

```

And danger for something that failed:

```go title="notifications/shipping_failed.go" preview="A danger toast titled Order #10263 could not be shipped."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ShippingFailedNotification reports an order that didn't ship.
func ShippingFailedNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 could not be shipped").Status(schema.StatusDanger)
}

```

### Body

You may add more text below the title using `Body`:

```go title="notifications/stock.go" preview="An info toast titled Stock received with the body Added 20 units of Pulse Sport Earbuds."
import "halogenhq.dev/halogen"

// StockNotification tells what a delivery added to the stock.
func StockNotification() *halogen.Notification {
	return halogen.NewNotification("Stock received").
		Body("Added 20 units of Pulse Sport Earbuds.")
}

```

If part of the text should stand out, use `MarkdownBody` instead. Halogen turns the Markdown into HTML on the server and removes anything unsafe, so you may include text that users wrote. In this example, the `Color` method also gives the toast a colored background:

```go title="notifications/gift.go" preview="An info-tinted Gift order toast with order number #10263 in bold in its body."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// GiftNotification points out an order that asks for gift wrap.
func GiftNotification() *halogen.Notification {
	return halogen.NewNotification("Gift order").
		MarkdownBody("Order **#10263** asks for gift wrap.").
		Status(schema.StatusInfo).
		Color(schema.ColorInfo)
}

```

### Icon

You may replace the icon of the status using `Icon`, and its color using `IconColor`:

```go title="notifications/shipping_colored.go" preview="An Order #10263 shipped toast with a truck icon in the primary color."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ColoredShippingNotification shows the truck in the panel's primary color.
func ColoredShippingNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 shipped").
		Icon(schema.IconTruck).
		IconColor(schema.ColorPrimary)
}

```

### Duration

By default, a toast closes by itself after five seconds. A danger one stays until the user closes it, since it often says that something wasn't saved. To choose the time yourself, use the `Duration` method:

```go title="notifications/saved_for_ten_seconds.go"
import (
	"time"

	"halogenhq.dev/halogen"
)

// SavedForTenSecondsNotification tells the user that their change is saved,
// for ten seconds.
func SavedForTenSecondsNotification() *halogen.Notification {
	return halogen.NewNotification("Saved").Duration(10 * time.Second)
}

```

If the user must not miss a toast of another status, you may keep it open until they close it using `Persistent`:

```go title="notifications/price_list.go" preview="A success toast titled Price list ready with a Download link and a close button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// PriceListNotification offers the price list until the user closes it.
func PriceListNotification() *halogen.Notification {
	return halogen.NewNotification("Price list ready").
		Status(schema.StatusSuccess).
		Persistent().
		Actions(halogen.NewNotificationAction("Download").URL("/admin/price-list.csv"))
}

```

### Links and buttons

You may add actions below the message using `Actions`. Each one has a label. It may open an address with `URL`, close the toast with `Close` or [run an action](#running-an-action-from-a-notification):

```go title="notifications/order.go" preview="A success toast titled Order #10263 created with a View order link and a Dismiss button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// OrderNotification announces an order, with a link to it and a button that
// closes the toast.
func OrderNotification() *halogen.Notification {
	return halogen.NewNotification("Order #10263 created").
		Status(schema.StatusSuccess).
		Actions(
			halogen.NewNotificationAction("View order").URL("/admin/orders/10263"),
			halogen.NewNotificationAction("Dismiss").Button().Close(),
		)
}

```

An address may be a path of your application, or start with `https`, `http`, `mailto` or `tel`. Halogen refuses anything else.

By default, an action is a link. You may make it a `Button` or an `IconButton`, and turn it back using `Link`. To change its text later, use `Label`. You may also set its `Icon` and `Tooltip`, and open the address in another tab with `OpenURLInNewTab`:

```go title="notifications/cancelled.go" preview="A toast titled Order #10263 was cancelled with a Refund button and a printer icon in the primary color."
return halogen.NewNotification("Order #10263 was cancelled").Actions(
	halogen.NewNotificationAction("Refund").
		URL("/admin/orders/10263/edit").
		Button(),
	halogen.NewNotificationAction("Print").
		URL("/admin/orders/10263/print").
		OpenURLInNewTab().
		Icon(schema.IconPrinter).
		IconButton().
		Color(schema.ColorPrimary).
		Tooltip("Print the order"),
)
```

The `Color` method changes a link or an icon button. A button keeps its neutral color. An icon button still needs a label, because people who use a screen reader hear it.

### Running an action from a notification

A button may also run an [action](../actions/index.md) of a resource on a record, using `RunURL`. The action must be one of the resource's record actions. In this example, the user ships the order without opening it:

```go title="admin/orders.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OfferShipping tells the user that order arrived, with a button that ships
// it through the orders' MarkAsShipped.
func OfferShipping(ctx context.Context, order *models.Order) error {
	ship, err := Orders().RunURL[MarkAsShipped](ctx, order)
	if err != nil {
		return err
	}

	return halogen.NewNotification("Order #" + order.Number + " created").
		Status(schema.StatusSuccess).
		Actions(halogen.NewNotificationAction("Ship now").Button().RunURL(ship).Close()).
		Send(ctx)
}

```

Halogen checks that the user may run the action when they press the button, and shows its result. The action's rate limit applies too. The first message stays open unless you add `Close`.

It runs at once, without a confirmation or a form, so only use it for actions that need neither. An action that [requires a version](../actions/results-and-undo.md#requiring-the-version-the-user-saw) doesn't work here either, because a message doesn't say which version the user saw. `RunURL` returns an error for it, and for an action with a form.

## Keeping notifications in the bell

A bell in the top bar shows how many messages the user hasn't read. It opens a list where they can read, mark and remove them. The list loads 20 messages at a time, the latest first.

The messages are in your database. To create the table, run this command:

```bash
laravel make:migration create_notifications_table
```

Fill in the migration as follows. The `read_at` column stays empty until the user has read the message:

```go title="database/migrations/2026_12_10_012000_create_notifications_table.go"

func createNotificationsTable(ctx context.Context) error {
	return schema.Create(ctx, "notifications", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.JSON("data")
		table.Timestamp("read_at").Nullable()
		table.Timestamp("created_at")

		// The bell's pages, newest first, and its unread count.
		table.Index("user_id", "created_at", "id")
		table.Index("user_id", "read_at")
	})
}

```

Run `laravel migrate`, then add the bell to the panel using `DatabaseNotifications`:

```go title="admin/panel.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/databasenotifications"
	"halogenhq.dev/halogen/react"

	"shop/models"
	"shop/policies"
)

// Notifications is the team's notifications, kept in the notifications
// table, which every panel of the application takes the same.
var Notifications = databasenotifications.New("notifications")

// Panel returns the shop's panel, whose bell holds each member's
// notifications.
func Panel() *halogen.Panel[models.User] {
	return halogen.NewPanel("admin", policies.ViewPanel).
		Renderer(react.New()).
		DatabaseNotifications(Notifications)
}

```

Halogen uses the bell too. It tells users when an import, a [queued export](../resources/exporting.md), an Excel export or a queued action is done, and when a colleague [mentions them](collaboration.md#discussions). A panel with one of these features needs the bell, and doesn't start without it.

A store holds the messages of one type of user. If a panel with another type shares the store, that panel has no bell and stores no messages.

### Sending to a user

You may store the notification for one user at once using the `SendToDatabase` method:

```go title="admin/stock.go"
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellLowStock tells admin that product has five units or fewer left. The
// product's edit URL is the panel's, so ctx carries a request of the panel,
// such as an action's run.
func TellLowStock(ctx context.Context, admin *models.User, product *models.Product) error {
	url, err := Products().EditURL(ctx, product)
	if err != nil {
		return err
	}

	return halogen.NewNotification(product.Name+" is running low").
		Body(fmt.Sprintf("%d left in stock.", product.Stock)).
		Status(schema.StatusWarning).
		Icon(schema.IconPackage).
		Actions(halogen.NewNotificationAction("Restock").URL(url).MarkAsRead()).
		SendToDatabase(ctx, admin)
}

```

This is how it looks:

```go title="admin/stock.go" preview="A warning toast titled Pulse Sport Earbuds is running low, with a package icon, 5 left in stock and a Restock link."

// LowStockNotification is the alert for the earbuds, as the bell stores it.
func LowStockNotification() *halogen.Notification {
	return halogen.NewNotification("Pulse Sport Earbuds is running low").
		Body("5 left in stock.").
		Status(schema.StatusWarning).
		Icon(schema.IconPackage).
		Actions(
			halogen.NewNotificationAction("Restock").
				URL("/admin/products/pulse-sport-earbuds/edit").
				MarkAsRead(),
		)
}

```

The link here also calls `MarkAsRead`, so the message counts as read once the user follows it. For the opposite, use `MarkAsUnread`. In this example, **Later** closes the toast, and the message still counts as unread in the bell:

```go title="notifications/review.go"
return halogen.NewNotification("Order #10263 needs a second look").Actions(
	halogen.NewNotificationAction("Open order").URL("/admin/orders/10263").MarkAsRead(),
	halogen.NewNotificationAction("Later").MarkAsUnread().Close(),
)
```

### Sending to many users

If you write to a whole team, you may let the queue do the work using `QueueToDatabase`:

```go title="admin/stock.go"
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellAdmins tells every admin that product sold out, each in their own
// language.
func TellAdmins(ctx context.Context, product *models.Product) error {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return err
	}
	recipients := make([]auth.Authenticatable, len(admins))
	for i := range admins {
		recipients[i] = &admins[i]
	}

	return halogen.NewNotification(product.Name+" sold out").
		Status(schema.StatusDanger).
		QueueToDatabase(ctx, recipients...)
}

```

You need a running [queue worker](../production/queues-and-files.md). If you call it inside a database transaction, the messages go out once the transaction is saved.

Each user may read the message in their own language. [Translate its text](languages.md#translating-your-own-texts) as you do any other, and tell the panel [which language each user prefers](languages.md#notifications).

### Using a Laravel notification

You may already have a Laravel notification that sends an email. To show it in the bell as well, add Halogen's database channel to it:

```go title="notifications/order_cancelled.go"
import (
	"context"

	"go.laravel.com/notification"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrderCancelled tells a member of the team that Order was cancelled.
type OrderCancelled struct {
	Order models.Order
}

// Messages returns the message that user's notifications keep.
func (n OrderCancelled) Messages(ctx context.Context, user *models.User) (notification.Messages, error) {
	return halogen.NewNotification("Order #"+n.Order.Number+" was cancelled").
		Status(schema.StatusDanger).
		Messages(ctx, user)
}

```

### Refreshing the count

By default, the bell asks the server for the number of unread messages every 30 seconds. You may change this using `DatabaseNotificationsPollingInterval`:

```go title="admin/panel.go"
DatabaseNotifications(Notifications).
DatabaseNotificationsPollingInterval(time.Minute)
```

To ask only when the user opens another page, use `WithoutDatabaseNotificationsPolling`:

```go title="admin/panel.go"
DatabaseNotifications(Notifications).
WithoutDatabaseNotificationsPolling()
```

### Moving the bell

You may move the bell from the top bar to the sidebar, above the user menu, using `DatabaseNotificationsPosition`:

```go title="admin/panel.go"
DatabaseNotifications(Notifications).
DatabaseNotificationsPosition(schema.DatabaseNotificationsPositionSidebar)
```

### Removing old messages

The table grows over time. You may delete the messages that users have read with a scheduled task:

```go title="commands/schedule.go"
import (
	"context"

	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/schedule"
)

// Schedule runs the shop's tasks, which bootstrap/app.go passes as the
// application's Options.Schedule.
func Schedule(ctx context.Context, s *schedule.Schedule) {
	s.Call("prune-notifications", PruneNotifications).Daily()
}

// PruneNotifications deletes the notifications read more than 90 days ago.
func PruneNotifications(ctx context.Context) error {
	cutoff := date.Now(ctx).AddDate(0, 0, -90)
	_, err := db.Table("notifications").WhereLt("read_at", cutoff).Delete(ctx)

	return err
}

```

Messages that nobody has read stay, because the task looks at the date they were read.

### Testing

You may check who received a message without storing it:

```go title="tests/stock_test.go"

func TestTheAdminsHearOfASoldOutProduct(t *testing.T) {
	client := tests.New(t)
	notifications := notificationtest.New(client)
	owner := client.Create(factories.User)
	staff := client.Create(factories.User.State(factories.Staff))
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := admin.TellAdmins(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertDatabaseNotificationSent[*halogen.Notification](t, notifications, owner, func(sent schema.Notification) bool {
		return strings.HasSuffix(sent.Title, "sold out")
	})
	halogentest.AssertDatabaseNotificationNotSent[*halogen.Notification](t, notifications, staff)
}

```

## Reaching open tabs

A broadcast shows a toast in every tab where the user has the panel open, whichever page they are on. The panel must be [connected to a socket server](realtime.md#set-up):

```go title="admin/panel.go"
DatabaseNotifications(Notifications).
Broadcasting()
```

A user who has closed the panel never sees a broadcast. If the message matters, store it first, then send it with `Broadcast`. The bell's count is updated at the same moment:

```go title="admin/stock.go"
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellLowStock tells admin that product has five units or fewer left, at
// once and in their bell. The product's edit URL is the panel's, so ctx
// carries a request of the panel, such as an action's run.
func TellLowStock(ctx context.Context, admin *models.User, product *models.Product) error {
	url, err := Products().EditURL(ctx, product)
	if err != nil {
		return err
	}
	low := halogen.NewNotification(product.Name + " is running low").
		Body(fmt.Sprintf("%d left in stock.", product.Stock)).
		Status(schema.StatusWarning).
		Icon(schema.IconPackage).
		Actions(halogen.NewNotificationAction("Restock").URL(url).MarkAsRead())
	if err := low.SendToDatabase(ctx, admin); err != nil {
		return err
	}

	return low.Broadcast(ctx, admin)
}

```

If the broadcast fails, the stored message is still there.

Each broadcast goes to one user, on a channel that nobody else can read. To reach several, send it to each of them:

```go title="admin/sold_out.go"
import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// AnnounceSoldOut tells every admin who has the panel open that product sold
// out.
func AnnounceSoldOut(ctx context.Context, product *models.Product) error {
	admins, err := model.Query[models.User]().WhereEq("role", models.RoleAdmin).Get(ctx)
	if err != nil {
		return err
	}
	soldOut := halogen.NewNotification(product.Name + " sold out").Status(schema.StatusDanger)
	for _, admin := range admins {
		if err := soldOut.Broadcast(ctx, admin); err != nil {
			return err
		}
	}

	return nil
}

```

You may test a broadcast like this:

```go title="tests/stock_test.go"

func TestTheAdminsSeeAProductSellOut(t *testing.T) {
	client := tests.New(t)
	broadcasts := broadcasttest.New(client)
	owner := client.Create(factories.User)
	product, err := model.Query[models.Product]().OrderBy("id").First(client.Context())
	if err != nil {
		t.Fatal(err)
	}

	if err := admin.AnnounceSoldOut(client.Context(), &product); err != nil {
		t.Fatal(err)
	}

	halogentest.AssertNotificationBroadcast(t, broadcasts, owner, product.Name+" sold out")
}

```

## Available methods

These belong to a notification:

| Option | Method | Does |
|---|---|---|
| Title | `NewNotification` | Create a notification. |
| Status | `Status` | Set its meaning, which gives the icon and color. |
| Body | `Body`, `MarkdownBody` | Add plain text or Markdown. |
| Background | `Color` | Give it a colored background. |
| Icon | `Icon`, `IconColor` | Replace the icon or its color. |
| Time | `Duration`, `Persistent` | Close it after a time, or only when the user does. |
| Actions | `Actions` | Add links and buttons. |
| Toast | `Send` | Show it on the next page. |
| Bell | `SendToDatabase`, `QueueToDatabase` | Store it at once or from the queue. |
| Open tabs | `Broadcast` | Show it in every open tab of a user. |

These belong to an action of a notification:

| Option | Method | Does |
|---|---|---|
| Label | `NewNotificationAction`, `Label` | Set the text. |
| Address | `URL`, `OpenURLInNewTab` | Open a page. |
| Record action | `RunURL` | Run an action of a resource. |
| Bell | `MarkAsRead`, `MarkAsUnread` | Change whether the message counts as read. |
| Closing | `Close` | Close the toast. |
| Look | `Button`, `Link`, `IconButton`, `Icon`, `Color`, `Tooltip` | Choose how it appears. |

These belong to the panel:

| Option | Method | Does |
|---|---|---|
| Toasts | `NotificationsPosition` | Move the toasts. |
| Bell | `DatabaseNotifications`, `DatabaseNotificationsPosition` | Add the bell and place it. |
| Count | `DatabaseNotificationsPollingInterval`, `WithoutDatabaseNotificationsPolling` | Choose how often the bell asks, or stop it. |
