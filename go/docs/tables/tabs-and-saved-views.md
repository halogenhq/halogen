# Tabs & Saved Views

Give a queue its own tab and let people save the way they like to see a list.

## Introduction

Your team may open the orders list several times a day to find what needs packing. You may give such a queue a tab above the table. Pass a list of tabs to `Tabs` and make each one with `table.NewTab`:

```go title="admin/orders.go" preview="The Pending tab open between All and Shipped, with one pending order."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists the orders under a tab for each queue.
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
			return form.New(form.NewTextInput(&o.Number).Required())
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable()).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").Filter(&o.Status, models.OrderStatusPending),
				table.NewTab("shipped").Filter(&o.Status, models.OrderStatusShipped),
			)
		})
}

```

These tabs are the same for everyone. If people want to keep a search or a sort of their own, let them [save a view](#saved-views).

## Choosing a tab's records

A tab without a condition shows every record. To show the records with one value, pass the column and the value to `Filter`. For the records without a value, pass `nil`.

If you need more than one value, use `Constraint`. You may combine conditions, and a record must meet all of them. This tab holds the orders that still have to leave the warehouse:

```go title="admin/orders.go" preview="A Waiting to ship tab over two orders."

// ToShipTab keeps the orders that still wait to leave the warehouse.
func ToShipTab(o *models.Order) *table.Tab {
	return table.NewTab("to_ship").
		Label("Waiting to ship").
		Constraint(&o.Status, table.IsOneOf(models.OrderStatusPending, models.OrderStatusProcessing)).
		Constraint(&o.ShippedAt, table.IsNull())
}

```

A constraint may also compare a number or a date. To keep the values between two bounds, add a constraint for each:

```go title="admin/orders.go"

// MediumTab keeps the orders from $100 to below $500.
func MediumTab(o *models.Order) *table.Tab {
	return table.NewTab("medium").
		Label("$100 to $500").
		Constraint(&o.Total, table.IsAtLeast(numeric.MustParse("100"))).
		Constraint(&o.Total, table.IsBelow(numeric.MustParse("500")))
}

// LargeTab keeps the orders of $500 and more.
func LargeTab(o *models.Order) *table.Tab {
	return table.NewTab("large").
		Label("$500 and more").
		Constraint(&o.Total, table.IsAtLeast(numeric.MustParse("500")))
}

```

Here is what you may check with a constraint:

| Condition | Keeps |
|---|---|
| `IsNull`, `IsNotNull` | Records without a value, or with one. |
| `IsAbove`, `IsAtLeast` | Greater values. The second includes the bound. |
| `IsBelow`, `IsAtMost` | Smaller values. The second includes the bound. |
| `IsOneOf` | Any of the values you list. |

### Changing the query yourself

Some conditions depend on the time or on the user. In that case, change the query for each request using `Scope`. This tab shows the orders that have waited for more than three days:

```go title="admin/orders.go"
import (
	"time"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// LateTab keeps the orders that wait for more than three days.
func LateTab(o *models.Order) *table.Tab {
	return table.NewTab("late").
		Constraint(&o.ShippedAt, table.IsNull()).
		Scope(late)
}

func late(query *model.Builder[models.Order]) *model.Builder[models.Order] {
	return query.WhereLt("placed_at", time.Now().Add(-72*time.Hour))
}

```

If the condition depends on the user, use `QueryFunc`. Its function receives the request's context, the query and the user, so you may use it to show the orders assigned to them, for example. If you use both, both apply.

## Naming and counting

By default, a tab's text comes from its name. For example, `needs_review` becomes "Needs review". You may write your own using `Label` and add an `Icon`.

To show how many records are waiting, use `BadgeCount`. The badge is gray unless you choose a `BadgeColor`, and it stays gray while the tab is empty:

```go title="admin/orders.go" preview="A Pending tab with a clock and an amber count of 1."

// PendingTab counts the orders that wait for payment.
func PendingTab(o *models.Order) *table.Tab {
	return table.NewTab("pending").
		Filter(&o.Status, models.OrderStatusPending).
		Icon(schema.IconClock).
		BadgeCount().
		BadgeColor(schema.ColorWarning)
}

```

Halogen counts all the tabs in one query after the page opens, so a slow count doesn't hold up the list. If the table has a [count limit](sorting-and-pagination.md#limiting-the-count), a badge stops there too. If the query fails, the tabs show no badges and Laravel reports the error.

## Opening another tab first

By default, the list opens on the first tab. To open another one, pass its name to `DefaultTab`:

```go title="admin/orders.go" preview="The All tab open after the Pending tab, over three orders and their statuses."

// AllFirstTable opens on all the orders, with the pending ones a tab away.
func AllFirstTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Status),
	).
		Tabs(
			table.NewTab("pending").Filter(&o.Status, models.OrderStatusPending),
			table.NewTab("all"),
		).
		DefaultTab("all")
}

```

Use the tab's name here, not its label. If no tab has that name, the panel doesn't start.

The address of the page holds the open tab, so you may link to it from anywhere in your app, as in `/admin/orders?tab=pending`.

## Testing a tab

You may test that a tab holds the right records by opening it in a test:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/models"
	"shop/tests"
)

func TestThePendingTabHoldsPendingOrders(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	pending := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusPending })
	shipped := client.Create(factories.Order, func(o *models.Order) { o.Status = models.OrderStatusShipped })

	response := client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=" + pending.Number)

	halogentest.ReadList(t, response).AssertCanSeeTableRecords(pending.Number)

	response = client.ActingAs(&staff).Get("/admin/orders?tab=pending&search=" + shipped.Number)

	halogentest.ReadList(t, response).AssertCanNotSeeTableRecords(shipped.Number)
}

```

## Saving views

A saved view lets someone return to a list the way they left it. It keeps the search, filters, sort, grouping, tab, page size and column layout under a name. Your team finds their views in the **Views** menu:

```go title="admin/orders.go" preview="The open Views menu with Highest totals as the user’s default view and By country shared with the team."

// OrdersTable lets the team search and sort the orders, then keep the
// result as a view.
func OrdersTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).Searchable(),
		table.NewTextColumn(&o.ShippingCountry).Label("Ships to").Sortable(),
		table.NewTextColumn(&o.Total).Money("USD").Sortable(),
	)
}

```

The menu sits at the end of the tabs, or beside **Display** if the list has none. On a phone, it's under **Display**.

While a view is open, the menu shows its name. If the user changes the list, **Edited** shows beside the name. They may save the change into the view, or choose the view again to undo it.

The person who saved a view may rename, update or delete it. They may also make it the view that the list opens with. A link with a query string still opens what the link says.

If you remove a column or a filter from the table, a view that used it still works. Halogen leaves that part out.

### Setting up the store

Halogen keeps views in your database. The installer writes the migration when you pass `--saved-views`:

```sh
laravel halogen:install --saved-views
```

The table holds a name, an owner and the state of the list:

```go title="database/migrations/migrations.go"

func createSavedViewsTable(ctx context.Context) error {
	return schema.Create(ctx, "saved_views", func(table *schema.Blueprint) {
		table.ULID("id").Primary()
		table.ForeignID("user_id").Constrained().CascadeOnDelete()
		table.String("panel")
		table.String("resource")
		table.String("name")
		table.JSON("state")
		table.Boolean("shared").Default(false)
		table.Boolean("is_default").Default(false)
		table.Timestamps()
		table.Index("user_id")
		table.Index("panel", "resource", "user_id")
	})
}

```

Then create the table:

```sh
laravel migrate
```

Finally, register the store on your panel using `SavedViews`. Pass the name of the table to `savedviews.New`:

```go title="admin/panel.go"
SavedViews(savedviews.New("saved_views"))
```

Every list in the panel then has a **Views** menu, and the [command palette](../panels/command-palette.md) finds the views from any page. The palette leaves out the views of a relation manager and of a [nested resource](../resources/nested-resources.md), whose list shows the records of one parent.

### Testing a view

You may save a view in a test. This one makes a view the default and checks that the list opens with it:

```go title="tests/orders_test.go"
import (
	"testing"

	"halogenhq.dev/halogen/halogentest"

	"shop/database/factories"
	"shop/tests"
)

func TestTheListOpensWithTheDefaultView(t *testing.T) {
	client := tests.New(t)
	staff := client.Create(factories.User.State(factories.Staff))
	browser := client.ActingAs(&staff).Client.WithoutRedirects()
	orders := halogentest.ResourceAt("/admin/orders")
	view := halogentest.View{Name: "To pack", Query: "tab=pending", IsDefault: true}

	orders.SaveView(t, browser.From("/admin/orders"), view).AssertFound()

	browser.Get("/admin/orders").AssertRedirect("/admin/orders?tab=pending")
}

```

To change or delete a view, use `UpdateView` and `DeleteView`.

### Sharing views with the team

By default, only the person who saved a view sees it. To let people share theirs, add `ShareViews` to the resource's policy. Here, only admins may do so:

```go title="policies/policies.go"

// ShareOrderViews lets admins share their order queues with the team.
func ShareOrderViews() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

```

Pass the ability to the resource as `ShareViews: policies.ShareOrderViews` in its `halogen.Policy`.

Everyone who can open the list sees a shared view and may save a copy. Only the person who made the view can change it. If your panel has [tenants](../users/tenancy.md), a view stays within its own tenant.

## Leaving a list without views

If a list needs no views, you may remove the menu using `WithoutSavedViews`.

With or without saved views, the browser remembers each user's last search, filters, sort and page. If a user has a default view, the list opens with that instead. To open the list fresh each time, use `WithoutQueryPersistence`:

```go title="admin/customers.go"
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomersTable opens without a remembered query or a Views menu.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name).Searchable()).
		WithoutSavedViews().
		WithoutQueryPersistence()
}

```

## Available methods

| Option | Method | Does |
|---|---|---|
| Tabs | `Tabs`, `NewTab` | Show tabs above the table in the order you list them. |
| First tab | `DefaultTab` | Open a tab other than the first. |
| Text | `Label`, `Icon` | Change a tab's text and add an icon. |
| One value | `Filter` | Keep the records with this value. |
| Condition | `Constraint` | Keep the records that pass a comparison. |
| Query | `Scope`, `QueryFunc` | Change the query for the user or the time. |
| Count | `BadgeCount`, `BadgeColor` | Show the number of records and color its badge. |
| Views | `SavedViews`, `savedviews.New` | Let people save views on the panel's lists. |
| Sharing | `ShareViews` | Decide who may share a view. |
| No views | `WithoutSavedViews` | Remove the menu from one table. |
| No memory | `WithoutQueryPersistence` | Forget the last search, filters, sort and page. |
