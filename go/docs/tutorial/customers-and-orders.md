# Customers and Orders

Give the team a list of orders to work through and a page for each order.

## Introduction

In the [last chapter](catalog.md) you gave Shop its catalog. In this one you add what Sam works with all day: the customers, their orders and what to pack for each one.

![The orders list of Shop, with customers, items, totals and a tab for each status.](../../art/orders-light.webp)

## Customers

### Creating the model

Create a migration for the customers:

```sh
laravel make:migration create_customers_table
```

Each customer needs a unique email. The phone number is optional:

```go title="database/migrations/create_customers_table.go"
import (
	"context"

	"go.laravel.com/schema"
)

func createCustomersTable(ctx context.Context) error {
	return schema.Create(ctx, "customers", func(table *schema.Blueprint) {
		table.ID()
		table.String("name")
		table.String("email").Unique()
		table.String("phone").Length(32).Nullable()
		table.String("country").Length(100)
		table.Timestamps()

		// The list's sort by name, and the dashboard's new customers.
		table.Index("name")
		table.Index("created_at")
	})
}

```

Then add the model:

```go title="models/customer.go"
import (
	"time"

	"go.laravel.com/model"
)

// Customer is a contact in the store.
type Customer struct {
	model.Model

	ID        int64     `json:"id"`
	Name      string    `json:"name"`
	Email     string    `json:"email"`
	Phone     *string   `json:"phone"`
	Country   string    `json:"country"`
	CreatedAt time.Time `json:"created_at"`
	UpdatedAt time.Time `json:"updated_at"`
}

```

Add a factory for it:

```go title="database/factories/customer.go"
import (
	"go.laravel.com/factory"

	"shop/models"
)

// Customer makes a customer in the United States.
var Customer = factory.New(func(fake *factory.Faker) models.Customer {
	return models.Customer{
		Name:    fake.Name(),
		Email:   fake.Unique().Email(),
		Country: "United States",
	}
})

```

Both roles may edit a customer, and only an admin may delete one:

```go title="policies/policies.go"

// ViewAnyCustomers lets the whole team list the customers.
func ViewAnyCustomers() auth.Ability[models.User] {
	return everyone
}

// CreateCustomer lets the whole team add a customer.
func CreateCustomer() auth.Ability[models.User] {
	return everyone
}

// UpdateCustomer lets the whole team change a customer.
func UpdateCustomer(*models.Customer) auth.Ability[models.User] {
	return everyone
}

// DeleteCustomer lets an admin delete a customer.
func DeleteCustomer(*models.Customer) auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		if user.Role == models.RoleAdmin {
			return nil
		}

		return auth.Deny("Only an admin deletes a customer.")
	}
}

```

Then run the migration:

```sh
laravel migrate
```

### Creating the resource

The list shows the email under the name, which helps when two customers have the same name:

```go title="admin/customers.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Contacts lists the customers and maintains their contact details.
func Contacts() *Resource[models.Customer] {
	return panels.NewResource[models.Customer]().
		Policy(Policy[models.Customer]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		NavigationIcon(schema.IconUsers).
		NavigationGroup("Sales").
		NavigationSort(2).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required().MaxLength(255),
				form.NewTextInput(&c.Email).Email().Required().Unique(),
				form.NewTextInput(&c.Phone).Tel().MaxLength(32),
				form.NewTextInput(&c.Country).Required().MaxLength(100),
			)
		}).
		Table(contactTable)
}

func contactTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
		table.NewTextColumn(&c.Country).Sortable(),
		table.NewTextColumn(&c.CreatedAt).Label("Customer since").Date().Sortable(),
	)
}

```

Add a **Sales** group to the panel, above the line that adds **Catalog**, and register the resource:

```go title="admin/panel.go"
panel.NavigationGroups(navigation.NewGroup("Sales").Icon(schema.IconShoppingCart)).
	FormDefaults(halogen.NewFormDefaults().WithoutSeconds())
panel.Resources(Contacts())
```

The panel also turns off the seconds in every date and time field. You will use one for the orders.

Sign in as Sam, open **Customers** and add one. Try to add another with the same email, and the form tells you that it is taken.

## Orders

An order belongs to a customer and has a line for each product they bought. Each line keeps the price that the customer paid, so a later price change doesn't touch old orders.

### Creating the tables

Create both migrations, the orders first:

```sh
laravel make:migration create_orders_table
laravel make:migration create_order_items_table
```

This is the orders table:

```go title="database/migrations/create_orders_table.go"


func createOrdersTable(ctx context.Context) error {
	return schema.Create(ctx, "orders", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("customer_id").Constrained()
		table.String("number").Length(20).Unique()
		table.String("status").Default("pending")
		table.Decimal("total", 10, 2)
		table.String("shipping_country").Length(100)
		table.Text("notes").Nullable()
		table.Timestamp("placed_at")
		table.Timestamp("shipped_at").Nullable()
		table.Timestamps()

		// The list, newest first on each status's tab, and the dashboard's days.
		table.Index("placed_at")
		table.Index("status", "placed_at")
	})
}


```

And this one holds the lines:

```go title="database/migrations/create_order_items_table.go"

func createOrderItemsTable(ctx context.Context) error {
	return schema.Create(ctx, "order_items", func(table *schema.Blueprint) {
		table.ID()
		table.ForeignID("order_id").Constrained().CascadeOnDelete()
		table.ForeignID("product_id").Constrained()
		table.Integer("quantity")
		table.Decimal("unit_price", 10, 2)
		table.Timestamps()
	})
}

```

### Writing the models

An order goes through five statuses. It is open while it is pending or processing, and you will use `IsOpen` in the next chapter to decide what may ship:

```go title="models/order.go"
import (
	"time"

	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/schema"
)

// OrderStatus tracks the order through fulfilment.
type OrderStatus string

// The statuses of an order.
const (
	// OrderStatusPending is placed, and waiting for its payment to clear.
	OrderStatusPending OrderStatus = "pending"
	// OrderStatusProcessing is paid, and being packed.
	OrderStatusProcessing OrderStatus = "processing"
	OrderStatusShipped    OrderStatus = "shipped"
	OrderStatusDelivered  OrderStatus = "delivered"
	OrderStatusCancelled  OrderStatus = "cancelled"
)

// OrderStatuses are the statuses of an order, in the order the panel lists them.
var OrderStatuses = []OrderStatus{
	OrderStatusPending,
	OrderStatusProcessing,
	OrderStatusShipped,
	OrderStatusDelivered,
	OrderStatusCancelled,
}

// IsOpen reports whether the order still waits to leave the warehouse.
func (s OrderStatus) IsOpen() bool {
	return s == OrderStatusPending || s == OrderStatusProcessing
}

// Label returns the status as the panel shows it.
func (s OrderStatus) Label() string {
	switch s {
	case OrderStatusProcessing:
		return "Processing"
	case OrderStatusShipped:
		return "Shipped"
	case OrderStatusDelivered:
		return "Delivered"
	case OrderStatusCancelled:
		return "Cancelled"
	default:
		return "Pending"
	}
}

// Color supplies the status colour for badges and buttons.
func (s OrderStatus) Color() schema.Color {
	switch s {
	case OrderStatusProcessing:
		return schema.ColorInfo
	case OrderStatusShipped:
		return schema.ColorPrimary
	case OrderStatusDelivered:
		return schema.ColorSuccess
	case OrderStatusCancelled:
		return schema.ColorDanger
	default:
		return schema.ColorWarning
	}
}

// Icon supplies the status icon.
func (s OrderStatus) Icon() schema.Icon {
	switch s {
	case OrderStatusProcessing:
		return schema.IconPackage
	case OrderStatusShipped:
		return schema.IconTruck
	case OrderStatusDelivered:
		return schema.IconPackageCheck
	case OrderStatusCancelled:
		return schema.IconCircleX
	default:
		return schema.IconClock
	}
}

// Order uses its number as its route key.
type Order struct {
	model.Model

	ID         int64       `json:"id"`
	CustomerID int64       `json:"customer_id"`
	Number     string      `json:"number"`
	Status     OrderStatus `json:"status" db:",default"`
	// Total is what the customer pays for the items.
	Total numeric.Decimal `json:"total"`
	// ShippingCountry is the country the order ships to.
	ShippingCountry string      `json:"shipping_country"`
	Notes           *string     `json:"notes"`
	PlacedAt        time.Time   `json:"placed_at"`
	ShippedAt       *time.Time  `json:"shipped_at"`
	CreatedAt       time.Time   `json:"created_at"`
	UpdatedAt       time.Time   `json:"updated_at"`
	Customer        *Customer   `json:"customer,omitzero" model:"belongs_to"`
	Items           []OrderItem `json:"items,omitzero" model:"has_many"`
	// ItemsCount is how many lines the order has, which the list loads.
	ItemsCount *int64 `json:"items_count,omitzero" model:"count"`
}

// RouteKeyName names an order in its URLs by its number.
func (Order) RouteKeyName() string {
	return "number"
}

// OrderItem is a line of an order: a product, how many of it, and the price the customer paid for each.
type OrderItem struct {
	model.Model

	ID        int64           `json:"id"`
	OrderID   int64           `json:"order_id"`
	ProductID int64           `json:"product_id"`
	Quantity  int32           `json:"quantity"`
	UnitPrice numeric.Decimal `json:"unit_price"`
	CreatedAt time.Time       `json:"created_at"`
	UpdatedAt time.Time       `json:"updated_at"`

	Order   *Order   `json:"order,omitzero" model:"belongs_to"`
	Product *Product `json:"product,omitzero" model:"belongs_to"`
}

```

The whole team may take and change orders, and only an admin may delete one:

```go title="policies/policies.go"

// ViewAnyOrders lets the whole team list the orders.
func ViewAnyOrders() auth.Ability[models.User] {
	return everyone
}

// CreateOrder lets the whole team take an order.
func CreateOrder() auth.Ability[models.User] {
	return everyone
}

// UpdateOrder lets the whole team change an order.
func UpdateOrder(*models.Order) auth.Ability[models.User] {
	return everyone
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

```

The factory makes an order for your tests:

```go title="database/factories/order.go"
import (
	"strconv"
	"time"

	"go.laravel.com/factory"

	"shop/models"
)

// Order makes a pending order, placed in the last month, with a customer of
// its own. Its number is above the seed's orders, which run from 10001, as
// a test writes it beside them.
var Order = factory.New(func(fake *factory.Faker) models.Order {
	return models.Order{
		Number:          strconv.Itoa(fake.Unique().Number(20_000, 99_999)),
		Total:           fake.Decimal(10, 900, 2),
		ShippingCountry: fake.Country(),
		PlacedAt:        fake.Past(30 * 24 * time.Hour),
	}
}).For(Customer)

```

The customer needs to know its orders, so that the list can count them. Add these fields to `Customer`:

```go title="models/customer.go"
Orders []Order `json:"orders,omitzero" model:"has_many"`
// OrdersCount is how many orders the customer has placed, which the list
// loads.
OrdersCount *int64 `json:"orders_count,omitzero" model:"count"`
```

Do the same for `Product`:

```go title="models/catalog.go"
OrderItems []OrderItem `json:"order_items,omitzero" model:"has_many"`
```

### Filling the store with sales

Copy [sales.go](https://github.com/halogenhq/halogen/blob/main/go/examples/shop/database/seeders/sales.go) to `database/seeders/`. It creates 60 customers and 320 orders. Then replace the `database` seeder:

```go title="database/seeders/seeders.go"

func database(ctx context.Context) error {
	if err := team(ctx); err != nil {
		return err
	}
	if err := catalog(ctx); err != nil {
		return err
	}

	return sales(ctx)
}

```

Create everything again. This drops every table, so check that `DATABASE_URL` still points to your tutorial database. The customers you added by hand are deleted too:

```sh
laravel migrate:fresh --seed
```

### Creating the order resource

Sam works through the orders by status, so the list has a [tab](../tables/tabs-and-saved-views.md) for each one. The first tabs also count how many orders wait:

```go title="admin/orders.go" preview="An orders list with a tab for each status, customers with the country the order ships to, items, totals and dates."
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderList lists orders by status and edits their shipping details.
func OrderList() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		NavigationIcon(schema.IconShoppingCart).
		NavigationGroup("Sales").
		NavigationSort(1).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
				form.NewSection("Order").Columns(2).Schema(
					form.NewTextInput(&o.Number).
						Prefix("#").
						Required().
						MaxLength(20).
						Unique(),
					form.NewSelect(&o.CustomerID).
						Relationship(&o.Customer, &o.Customer.Name).
						Label("Customer").
						Searchable().
						Required(),
					form.NewTextInput(&o.Total).Prefix("$").Required().MinValue(0),
					form.NewTextInput(&o.ShippingCountry).
						Required().MaxLength(100),
					form.NewDateTimePicker(&o.PlacedAt).Required(),
					form.NewTextarea(&o.Notes).Rows(3).ColumnSpanFull(),
				),
				form.NewSection("Status").WithoutGrow().Schema(
					form.NewToggleButtons(&o.Status).
						EnumOptions(models.OrderStatuses...).
						EnumColors(models.OrderStatuses...).
						EnumIcons(models.OrderStatuses...).
						Default(models.OrderStatusPending).
						Columns(1),
					form.NewDateTimePicker(&o.ShippedAt),
				),
			))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number).
					Label("Order").
					Prefix("#").
					Sortable().
					Searchable(),
				table.NewTextColumn(&o.Customer.Name).
					Label("Customer").
					Description(&o.ShippingCountry).
					Sortable().
					Searchable(),
				table.NewTextColumn(&o.Status).
					Badge().
					EnumLabels(models.OrderStatuses...).
					EnumColors(models.OrderStatuses...).
					EnumIcons(models.OrderStatuses...).
					Sortable(),
				table.NewCountTextColumn(&o.Items).Label("Items"),
				table.NewTextColumn(&o.Total).Money("USD").Sortable(),
				table.NewTextColumn(&o.PlacedAt).Label("Placed").DateTime().Sortable(),
			).Tabs(
				table.NewTab("all"),
				table.NewTab("pending").
					Icon(schema.IconClock).
					Filter(&o.Status, models.OrderStatusPending).
					BadgeCount().
					BadgeColor(schema.ColorWarning),
				table.NewTab("processing").
					Icon(schema.IconPackage).
					Filter(&o.Status, models.OrderStatusProcessing).
					BadgeCount().
					BadgeColor(schema.ColorInfo),
				table.NewTab("shipped").Icon(schema.IconTruck).Filter(&o.Status, models.OrderStatusShipped),
				table.NewTab("delivered").Icon(schema.IconPackageCheck).Filter(&o.Status, models.OrderStatusDelivered),
				table.NewTab("cancelled").Icon(schema.IconCircleX).Filter(&o.Status, models.OrderStatusCancelled),
			).
				SearchPlaceholder("Search by order number or customer").
				DefaultSort(&o.PlacedAt, table.SortDirectionDesc)
		})
}

```

In the form, a [relationship select](../forms/relationship-select.md) finds a customer by name and saves its ID. In the list, **Items** counts the lines of an order and not the units. One line with three pairs of headphones counts as one.

Next, show how many orders each customer has placed:

```go title="admin/customers.go" preview="A customer list with the country, a count of the orders and the date each customer joined."

// Customers adds order counts to the contacts.
func Customers() *Resource[models.Customer] {
	return Contacts().Table(func(c *models.Customer) *table.Table {
		return table.New(
			table.NewTextColumn(&c.Name).Description(&c.Email).Sortable().Searchable(),
			table.NewTextColumn(&c.Country).Sortable(),
			table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
			table.NewTextColumn(&c.CreatedAt).Label("Customer since").Date().Sortable(),
		)
	})
}

```

`Customers` builds on `Contacts`, so keep both in the file.

In the panel, register the two in place of `panel.Resources(Contacts())`:

```go title="admin/panel.go"
panel.Resources(OrderList(), Customers())
```

Open **Orders** and choose **Pending**. The tab is part of the address, so Sam may bookmark it. Go back to **All** and search for `10320`, or for the name of a customer.

## The order page

So far, the list only offers Edit. Sam mostly reads an order, so in this section you add a page that shows the order and what to pack.

### Showing the order

Every order already has a View page, which shows its form without letting anyone type. Whoever may edit an order may open it, unless you add a `View` rule to the policy. An [infolist](../infolists/index.md) lets you choose what the page shows instead:

```go title="admin/order_pages.go" preview="An order page with the number, customer, total and notes, with a pending status that is not shipped."
orders.Infolist(func(o *models.Order) *entries.Infolist {
	return entries.New(form.NewFlex().From(schema.ContainerSize3XL).Schema(
		form.NewSection("Order").Columns(2).Schema(
			entries.NewTextEntry(&o.Number).Prefix("#"),
			entries.NewTextEntry(&o.Customer.Name).Label("Customer"),
			entries.NewTextEntry(&o.Total).Money("USD"),
			entries.NewTextEntry(&o.ShippingCountry),
			entries.NewTextEntry(&o.PlacedAt).Label("Placed").DateTime(),
			entries.NewTextEntry(&o.Notes).Placeholder("No notes").ColumnSpanFull(),
		),
		form.NewSection("Status").WithoutGrow().Schema(
			entries.NewTextEntry(&o.Status).
				Badge().
				EnumLabels(models.OrderStatuses...).
				EnumColors(models.OrderStatuses...),
			entries.NewTextEntry(&o.ShippedAt).
				Label("Shipped").
				Since().
				Placeholder("Not shipped"),
		),
	))
})

```

Put this in a new file, inside `func Orders() *Resource[models.Order]`. It starts with `orders := OrderList()` and ends with `return orders`. The other calls in this section go between them. The file imports `action`, `entries`, `form` and `schema` from Halogen, and your `models`.

Then add **View** to the menu of each row:

```go title="admin/order_pages.go"
orders.RecordActions(
	action.NewActionGroup(action.NewViewAction(), action.NewEditAction(), action.NewDeleteAction()),
)
```

### Showing the items

The items of an order are records too, so they need a policy and a resource. Sam may remove a line even though he can't delete the order:

```go title="policies/policies.go"

// ViewAnyOrderItems lets the whole team list the orders' lines.
func ViewAnyOrderItems() auth.Ability[models.User] {
	return everyone
}

// CreateOrderItem lets the whole team add a line to an order.
func CreateOrderItem() auth.Ability[models.User] {
	return everyone
}

// UpdateOrderItem lets the whole team change an order's line.
func UpdateOrderItem(*models.OrderItem) auth.Ability[models.User] {
	return everyone
}

// DeleteOrderItem lets the whole team delete an order's line.
func DeleteOrderItem(*models.OrderItem) auth.Ability[models.User] {
	return everyone
}

```

Add a factory for the items as well:

```go title="database/factories/order_item.go"
import (
	"go.laravel.com/factory"

	"shop/models"
)

// OrderItem makes one line with its own order and product.
var OrderItem = factory.New(func(fake *factory.Faker) models.OrderItem {
	return models.OrderItem{Quantity: 1, UnitPrice: fake.Decimal(5, 500, 2)}
}).For(Order).For(Product)

```

Nobody looks for an item outside its order, so `WithoutNavigation` keeps this resource out of the sidebar:

```go title="admin/order_items.go"
import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// OrderItems is the orders' lines: which product, how many of it and the
// price the customer paid for each, on which order. The team reaches them
// under their order, so they have no place in the navigation.
func OrderItems() *Resource[models.OrderItem] {
	return panels.NewResource[models.OrderItem]().
		WithoutNavigation().
		Policy(Policy[models.OrderItem]{
			ViewAny: policies.ViewAnyOrderItems,
			Create:  policies.CreateOrderItem,
			Update:  policies.UpdateOrderItem,
			Delete:  policies.DeleteOrderItem,
		}).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.OrderID).
					Relationship(&i.Order, &i.Order.Number).
					Label("Order").
					Searchable().
					Required(),
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, &i.Product.Name).
					Label("Product").
					Searchable().
					Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1).Default(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewTextColumn(&i.Order.Number).Label("Order").Prefix("#"),
				table.NewTextColumn(&i.Product.Name).Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0).Summarize(table.NewSum(), table.NewAverage()),
				table.NewTextColumn(&i.UnitPrice).Money("USD"),
			)
		})
}

```

A [relation manager](../resources/managing-relationships.md) shows the items of one order under its page:

```go title="admin/items.go"
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// OrderItemsManager is what a customer ordered, under the order: the team
// reads the lines on the order's View page, and adds, changes or removes one
// on its edit page when the customer calls.
func OrderItemsManager() *halogen.RelationManager[models.Order, models.OrderItem, models.User] {
	return panels.NewRelationManager(func(o *models.Order) *[]models.OrderItem { return &o.Items }).
		Title("Items").
		Icon(schema.IconPackage).
		Form(func(i *models.OrderItem) *form.Form {
			return form.New(
				form.NewSelect(&i.ProductID).
					Relationship(&i.Product, &i.Product.Name).
					Label("Product").
					Searchable().
					Required(),
				form.NewTextInput(&i.Quantity).Required().MinValue(1).Default(1),
				form.NewTextInput(&i.UnitPrice).Prefix("$").Required().MinValue(0),
			)
		}).
		Table(func(i *models.OrderItem) *table.Table {
			return table.New(
				table.NewTextColumn(&i.Product.Name).Label("Product"),
				table.NewTextColumn(&i.Quantity).Numeric(0),
				table.NewTextColumn(&i.UnitPrice).Money("USD"),
			)
		})
}

```

Then add it to the orders:

```go title="admin/order_pages.go"
orders.RelationManagers(OrderItemsManager())

```

Finally, change the registration in the panel. `Orders()` takes the place of `OrderList()`, and the items join it:

```go title="admin/panel.go"
panel.Resources(Orders(), Customers(), OrderItems())
```

Open a pending order. You see **Not shipped** beside it and its lines under **Items**.

### Keeping the total up to date

Shop stores the total of an order in its own column. When Sam adds a line, the total has to follow. First, write a function that adds up the items:

```go title="admin/order_total.go"
import (
	"context"

	"go.laravel.com/db"
	"go.laravel.com/model"
	"go.laravel.com/numeric"

	"shop/models"
)

func updateTotal(ctx context.Context, item *models.OrderItem) error {
	order, err := model.Find[models.Order](ctx, item.OrderID)
	if err != nil {
		return err
	}
	items, err := model.Query[models.OrderItem]().WhereEq("order_id", order.ID).Get(ctx)
	if err != nil {
		return err
	}
	total := numeric.FromInt(0)
	for _, item := range items {
		total = total.Add(item.UnitPrice.Mul(numeric.FromInt(int64(item.Quantity))))
	}

	return model.Update(ctx, &order, db.Values{"total": total})
}

```

Then call it from the [hooks](../resources/lifecycle-hooks.md) of the relation manager. They run after an item is stored or deleted, so the sum includes the change:

```go title="admin/items.go"
AfterCreate(updateTotal).
AfterSave(updateTotal).
AfterDelete(updateTotal)
```

The items also have [a resource of their own](#showing-the-items). It isn't in the sidebar, but its pages answer at `/admin/order-items`, and it runs its own hooks. End the chain in `OrderItems` with the same three calls.

An item that moves to another order would leave the first one with an old total. An item never moves in Shop, so disable the order on the Edit page:

```go title="admin/order_items.go"
form.NewSelect(&i.OrderID).
	Relationship(&i.Order, &i.Order.Number).
	Label("Order").
	Searchable().
	Required().
	DisabledOn(schema.OperationEdit),
```

Choose **Edit** on an order, add a line and open the order again. The total includes it.

Your team can still type another total in the form. To prevent this, [disable the field on the Edit page](../forms/fields.md#preventing-changes).

## Next steps

Sam can find every order and see what to pack. Next, give him [a button to ship them](actions-and-dashboard.md).
