# Viewing Records

Show a record read-only, give readers their own permission and move through a filtered list.

## Introduction

The View page lets your team read a record without opening it for editing. By default, it shows the fields of your `Form` method, read-only:

```go title="admin/orders.go" preview="The View page for order 10263 with a read-only Number field and an Edit button."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders shows an order as its form does, read-only.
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
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

## Letting someone read a record they can't edit

By default, only users who may `Update` a record can view it. To let others read it, add a `View` ability to the policy.

For example, everyone on the team may read a shipped order, but only an admin may change it:

```go title="policies/orders.go"
import (
	"context"

	"go.laravel.com/auth"

	"shop/models"
)

// ViewAnyOrders lets the whole team list the orders.
func ViewAnyOrders() auth.Ability[models.User] {
	return everyone
}

// ViewOrder lets the whole team read any order.
func ViewOrder(*models.Order) auth.Ability[models.User] {
	return everyone
}

// CreateOrder lets the whole team take an order.
func CreateOrder() auth.Ability[models.User] {
	return everyone
}

// UpdateOrder lets an admin change any order, and the rest of the team an
// open one.
func UpdateOrder(order *models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin || order.Status.IsOpen())
	}
}

// DeleteOrder lets an admin delete an order.
func DeleteOrder(*models.Order) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes an order.")
	}
}

func everyone(context.Context, *models.User) error {
	return nil
}

```

Then set `View` to `policies.ViewOrder` in the resource's `Policy`.

The **Edit** button only appears for someone who may edit that order.

## Choosing what to show

A form often isn't the best way to read a record. You may give View its own layout, called an [infolist](../infolists/index.md), using the `Infolist` method. Here the packing team sees the customer, the dates and each item:

```go title="admin/orders.go" preview="Order 10263 with a Shipped badge, the customer, total, dates, destination, two items and delivery notes."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders reads each order on its View page: who placed it, where it stands,
// what it holds and where it goes.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Infolist(func(o *models.Order) *entries.Infolist {
			return entries.New(
				entries.NewTextEntry(&o.Customer.Name).Label("Customer"),
				entries.NewTextEntry(&o.Status).
					Badge().
					EnumLabels(models.OrderStatuses...).
					EnumColors(models.OrderStatuses...),
				entries.NewTextEntry(&o.Total).Money("USD"),
				entries.NewTextEntry(&o.PlacedAt).Label("Placed").DateTime(),
				entries.NewTextEntry(&o.ShippingCountry).Label("Ships to"),
				entries.NewTextEntry(&o.ShippedAt).
					DateTime().
					Placeholder("Not shipped yet"),
				entries.NewRelationshipRepeatableEntry(&o.Items).
					Label("Items").
					Grid(2).
					Schema(func(item *models.OrderItem) []form.Component {
						return []form.Component{
							entries.NewTextEntry(&item.Quantity),
							entries.NewTextEntry(&item.UnitPrice).Label("Each").Money("USD"),
						}
					}).
					ColumnSpanFull(),
				entries.NewTextEntry(&o.Notes).
					Placeholder("No notes").
					ColumnSpanFull(),
			).Columns(2)
		}).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

```

Create and Edit keep using the form.

View is as wide as the [form](../forms/layout.md#limiting-the-width-of-the-form), so the page doesn't move when someone opens Edit. It takes the whole page when its sections sit side by side, or when it also shows [related records](managing-relationships.md), widgets or [tabs](record-pages.md).

## Adding actions above the record

By default, the header offers **Edit**, unless the record's [tabs](record-pages.md) already lead to the Edit page. You may replace the header's actions using the `ViewHeaderActions` method. This example adds a link to the packing slip and keeps the Edit action beside it:

```go title="admin/orders.go" preview="Order 10263 with Packing slip and Edit buttons above the order number."
import (
	"context"
	"fmt"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders offers an order's packing slip beside Edit on its View page.
func Orders() *halogen.Resource[models.Order, models.User] {
	return panels.NewResource[models.Order]().
		Policy(halogen.Policy[models.Order, models.User]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		ViewHeaderActions(packingSlip(), action.NewEditAction()).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// packingSlip is the order's packing slip, which the store's site renders
// for printing.
func packingSlip() *action.URLAction[models.Order] {
	return action.NewURLAction[models.Order]("Packing slip").
		Icon(schema.IconPrinter).
		URLFunc(func(_ context.Context, o *models.Order) (string, error) {
			return fmt.Sprintf("/orders/%s/packing-slip", o.Number), nil
		}).
		OpenURLInNewTab()
}

```

`NewURLAction` makes a button that opens a link, and `URLFunc` builds its address from the record. The `OpenURLInNewTab` method keeps the order open.

You may also put an [action](../actions/index.md) that changes the order here.

## Opening a record in a modal

If someone only needs a quick look at a record, you may let them stay on the list. Add a View action to the row's menu using `RecordActions`, and call its `InModal` method:

```go title="admin/categories.go" preview="The open row menu for Headphones offering View, Edit and Delete."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Categories reads a category in a modal over the list.
func Categories() *Resource[models.Category] {
	return panels.NewResource[models.Category]().
		Simple().
		Policy(Policy[models.Category]{
			ViewAny: policies.ViewAnyCategories,
			Create:  policies.CreateCategory,
			Update:  policies.UpdateCategory,
			Delete:  policies.DeleteCategory,
		}).
		RecordTitleAttribute(func(c *models.Category) *string { return &c.Name }).
		Form(func(c *models.Category) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required().MaxLength(255))
		}).
		Table(func(c *models.Category) *table.Table {
			return table.New(table.NewTextColumn(&c.Name).Searchable())
		}).
		RecordActions(action.NewActionGroup(
			action.NewViewAction().InModal(),
			action.NewEditAction(),
			action.NewDeleteAction(),
		))
}

```

In a [simple resource](listing-records.md#simple-resources), Create and Edit already open in modals. View still has its own page, even when this action opens a modal.

## Moving through the list

When someone opens an order from the list, they can go to the **Next record** (`J`) or the **Previous record** (`K`) without returning to it. This works on View and Edit, and continues onto the next page of the list.

The address of the page remembers the tab, search, filters, grouping, sort and [lens](lenses.md) in its [`list` parameter](../shared/records-and-queries.md), so the user may reload the page or share the link. Without this parameter, the buttons don't appear. They also don't appear on a [record store](custom-data-sources.md).

A user only moves between records they can reach in their tenant and [scope](../users/authorization.md). View skips orders they can't view, and Edit skips orders they can't update. If about 100 records in a row are skipped, Halogen stops looking in that direction.

### Reading your position

The header shows a position such as **2 of 40**. If there are more than 10,000 records, it leaves out the total. If the record is past the first 10,000, it leaves out the position too.

You may set a lower limit using the `CountLimit` method on the [table](../tables/index.md). It applies to both numbers:

```go title="admin/customers.go"

// CustomersTable counts small results exactly.
func CustomersTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name)).CountLimit(10_000)
}

```

If an order leaves the **Pending** tab while it's open, it has no position, but the user can still move to the records around it. For named sorts and searches ordered by relevance, they can only move through the first 1,000 records.

### Hiding the navigation buttons

If your team handles one record at a time, you may hide both buttons using `WithoutRecordNavigation`. You can then use `J` and `K` as shortcuts for your own actions:

```go title="admin/customers.go"
return panels.NewResource[models.Customer]().
	Policy(Policy[models.Customer]{
		ViewAny: policies.ViewAnyCustomers,
		Create:  policies.CreateCustomer,
		Update:  policies.UpdateCustomer,
		Delete:  policies.DeleteCustomer,
	}).
	WithoutRecordNavigation().
	RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
```

## Available methods

These methods control how your team reads a record.

| Option | Method | Does |
|---|---|---|
| Permission | `View`, `Update` | Allow reading separately or use the edit permission. |
| Default layout | `Form` | Show the form read-only. |
| Summary | `Infolist` | Give View its own layout. |
| Header | `ViewHeaderActions` | Choose the buttons above the record. |
| Link | `NewURLAction`, `URLFunc`, `OpenURLInNewTab` | Open a link built from the record. |
| Row | `RecordActions`, `NewViewAction`, `InModal` | Open View over the list. |
| Position | `CountLimit` | Limit how far the table counts. |
| Navigation | `WithoutRecordNavigation` | Remove both buttons and their shortcuts. |
