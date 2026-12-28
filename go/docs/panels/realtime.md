# Realtime

Keep lists, forms and dashboards up to date while several people work in the panel.

## Introduction

If several people work in the panel, one of them may be looking at an order that another has just shipped. Turn on broadcasting, and open pages hear about the change and update themselves:

```go title="admin/panel.go"
Broadcasting()
```

This changes several things at once:

- A list shows a button that says how many records changed, and reloads when the user presses it.
- When a colleague saves, an open form updates the fields the user hasn't touched, and keeps what they typed.
- Counts in the sidebar stay up to date, and so do the widgets that you [connect to a model](#widgets).
- [Notifications](notifications.md#broadcast) may reach every tab that a user has open.
- Users see [who else has a record open](#presence).

Halogen never broadcasts the values of a record. It only says which records changed, who changed them and whether they were deleted. Each page then loads them again for its own user, so nobody receives a record they may not see.

## Setting up the server

Pages stay connected over a WebSocket to a server called Reverb, which comes with Laravel.

It is part of Laravel Go, so there is nothing to install. Add the connection to your `.env` file:

```ini
BROADCAST_CONNECTION=reverb
REVERB_APP_ID=shop
REVERB_APP_KEY=shop-key
REVERB_APP_SECRET=shop-secret
REVERB_HOST=localhost
REVERB_PORT=8080
REVERB_SCHEME=http
```

Your application and Reverb must have the same ID, key and secret. Start Reverb and a [queue worker](../production/queues-and-files.md) beside your application:

```bash
laravel reverb:start
laravel queue:work
```

To see it work, open the panel in two tabs and ship an order in one of them. You may also send yourself a notification, which should appear in both:

```go title="admin/mark_as_shipped.go"
import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// TellShipped tells the admin who took the order that it left the
// warehouse.
func TellShipped(ctx context.Context, order *models.Order, admin *models.User) error {
	return halogen.NewNotification("Order #"+order.Number+" shipped").
		Status(schema.StatusSuccess).
		Broadcast(ctx, admin)
}

```

If nothing arrives, check that the worker is running, then read about the connection in [Laravel's documentation](https://laravel.com/go/docs/0.x/broadcasting).

## Going to production

On your server, use the public address of Reverb. It should be encrypted, like the rest of your site:

```ini
REVERB_HOST=ws.example.com
REVERB_PORT=443
REVERB_SCHEME=https
```

Halogen adds this address to the panel's security policy. If a proxy in front of your application has a policy of its own, allow the address there under `connect-src`. In Reverb, allow the address of every panel, including the ones of your tenants.

Before a page may listen, it asks your application at `POST /admin/broadcasting/auth`. Make sure your proxy passes that request on with its cookies. In a panel with tenants, the tenant is part of the address, as in `/admin/acme/broadcasting/auth`.

The queue worker must run in production as well. To give broadcasts a queue of their own, set `BROADCAST_QUEUE_CONNECTION` and `BROADCAST_QUEUE`. If a broadcast fails, the record is saved all the same.

:::warning
The secret is for your server only. Never send it to the browser.
:::

## Updating lists

### Refreshing without asking

By default, the user decides when a list reloads, so rows don't move while they read. If your team works through a list together, you may reload it at once using the `AutoRefresh` method:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the list that the team ships the orders from.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).Prefix("#").Searchable(),
				table.NewTextColumn(&o.Status).Badge(),
			).
				// The team ships from this list together, and each sees the others' work go.
				AutoRefresh()
		})
}

```

The list keeps its search, filters, order and page.

### Following changes outside the panel

Halogen knows about everything that is saved in the panel. It can't know about an order that a customer places in your store. To tell it, send an event of your own on a private channel:

```go title="events/order_placed.go"
import "go.laravel.com/broadcast"

// OrderPlaced is an order that a customer placed at the storefront's
// checkout.
type OrderPlaced struct {
	OrderID int64 `json:"order_id"`
}

// BroadcastOn puts the event on the storefront's private channel of orders.
func (OrderPlaced) BroadcastOn() []broadcast.Channel {
	return []broadcast.Channel{broadcast.Private("storefront.orders")}
}

```

Then let the table listen for it using `LiveOnChannel`:

```go title="admin/orders.go"

// OrdersTable is the orders list, which takes the storefront's orders as
// they arrive.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Status).Badge()).
		// Orders arrive from the storefront while the team works the list.
		LiveOnChannel[events.OrderPlaced]("storefront.orders")
}

```

:::warning
Everyone who may list these records receives the event, so only put the ID in it.
:::

In a panel with tenants, the channel's name must contain `{tenant}`, so that each tenant only hears its own events. You can't start a name with `halogen.` or `halogen-`.

### Asking at intervals

If your panel has no socket server, you may reload the list at intervals using `Poll`:

```go title="admin/products.go" preview="A Products list with a pause button above it."
import (
	"time"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// ProductsTable is the products list, whose stock the warehouse's own system
// changes.
func ProductsTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name), table.NewTextColumn(&p.Stock)).
		Poll(30 * time.Second).
		PollingToggle()
}

```

The shortest interval is one second.

The `PollingToggle` method adds a button, so that a user may pause it while they read. The browser remembers it. It only works together with `Poll`.

If the panel uses broadcasting but no socket server is set up, a list without an interval asks every 15 seconds. It doesn't do so when a connection that worked is lost.

Once the panel is connected to a socket server, its lists follow events instead, and the interval and the button have no effect. For changes that Halogen can't see, such as stock that another system updates, [send an event](#following-changes-outside-the-panel).

## Updating widgets

A widget reloads when records of a model change, if you name the model using `Live`. In this example, the overview and the chart of orders by status follow the orders:

```go title="admin/dashboard.go"
import (
	"halogenhq.dev/halogen"
	halogenwidgets "halogenhq.dev/halogen/widgets"

	"shop/admin/widgets"
	"shop/models"
)

// ShopDashboard is the panel's home page, whose overview and orders chart
// follow the orders.
func ShopDashboard() *halogen.Dashboard[models.User, struct{}] {
	return panels.NewDashboard[struct{}]("").
		Widgets(
			halogenwidgets.New(widgets.ShopOverview{}).Eager().Live[models.Order](),
			halogenwidgets.New(widgets.OrdersByStatus{}).Live[models.Order](),
			halogenwidgets.New(widgets.RevenuePerWeek{}),
		)
}

```

A table widget follows its own records without it. For numbers that don't come from a resource, use `Poll` on the widget.

## Updating counts in the sidebar

A [count in the sidebar](navigation.md#showing-a-count) follows the records of its resource, so there is nothing to add:

```go title="admin/orders.go"
import (
	"context"
	"strconv"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders counts the pending orders that the user reaches beside the list's
// item.
func Orders() *halogen.Resource[models.Order, models.User] {
	orders := panels.NewResource[models.Order]()

	return orders.
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		NavigationBadgeFunc(func(ctx context.Context, _ *models.User) (*schema.NavigationBadge, error) {
			scoped, err := orders.ScopedQuery(ctx)
			if err != nil {
				return nil, err
			}
			pending, err := scoped.WhereEq("status", models.OrderStatusPending).Count(ctx)
			if err != nil || pending == 0 {
				return nil, err
			}
			return &schema.NavigationBadge{Label: strconv.Itoa(pending), Color: schema.ColorWarning}, nil
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number))
		})
}

```

## Seeing who else is here

If two people have the same record open, each of them sees the picture and name of the other. You may choose what appears using `UserNameFunc` and `UserAvatarFunc`:

```go title="admin/panel.go"
Broadcasting().
UserNameFunc(func(_ context.Context, user *models.User) string {
	return fmt.Sprintf("%s (%s)", user.Name, user.Role)
}).
UserAvatarFunc(func(user *models.User) *string {
	return new(fmt.Sprintf("/avatars/%d.png", user.ID))
})
```

You may also show which field a colleague is in. Turn it on in Reverb:

```ini
REVERB_APP_ACCEPT_CLIENT_EVENTS_FROM=members
```

Only the name of the field is sent, never what someone types. A field that a policy or a condition may hide is never shown this way. Without this setting, users still see who has the record open.

### When a colleague saves

If a colleague saves the record that you are editing, the fields you haven't touched take their values. Your own typing stays. If you both changed the same field, **Review changes** lets you choose. The page about [editing records](../resources/editing-records.md#stale-saves) explains this further.

If someone deletes the record, the page says so.

To write in the same text at the same time, use [collaborative editing](collaboration.md).

## Available methods

These methods keep open pages up to date.

| Option | Method | Does |
|---|---|---|
| Broadcasting | `Broadcasting` | Tell open pages about changes. |
| List | `AutoRefresh` | Reload the list without asking the user. |
| Your own event | `LiveOnChannel` | Follow changes outside the panel. |
| Interval | `Poll`, `PollingToggle` | Reload at intervals, and let users pause it. |
| Widget | `Live`, `Poll` | Reload a widget when a model changes, or at intervals. |
| Identity | `UserNameFunc`, `UserAvatarFunc` | Choose how colleagues appear. |
