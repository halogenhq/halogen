# Relationship Columns

Show values from related records, count or total them, and add values you compute yourself.

## Introduction

An order stores the ID of its customer, but your team wants to see a name. A relationship column reads it from the related record. It may also count the order's lines or add up their quantities:

```go title="admin/orders.go" preview="A list of orders: each number beside its customer’s name, its count of lines and its sum of units."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lists each order beside its customer, its count of lines and the
// units they hold.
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
			return table.New(
				table.NewTextColumn(&o.Number).Searchable(),
				table.NewTextColumn(&o.Customer.Name).
					Label("Customer").
					Sortable().
					Searchable(),
				table.NewCountTextColumn(&o.Items).Label("Lines").Sortable(),
				table.NewSumTextColumn(&o.Items, func(o *models.OrderItem) *int32 { return &o.Quantity }).Label("Units"),
			)
		})
}

```

Halogen reads the related records of a page together, so a long page doesn't mean a query for each row.

These are [text columns](text-column.md), so you may also format their values, color them or show them as badges.

## Showing a related value

Point `table.NewTextColumn` at a field of the related record, through the relationship:

```go title="admin/orders.go" preview="A Customer column with each order’s customer: Ethan Carter, Poppy Turner and Hugo Fontaine."

// CustomerTable lists the orders by their customer's name.
func CustomerTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Customer.Name).Label("Customer"),
	)
}

```

If a record has no related record, the cell shows a dash. A list that tenants share shows the related records of the current tenant, and a dash for any other. It searches, sorts and groups by what it shows. You may also [link the name to the customer's page](columns.md#url_to_related).

You may make the column `Searchable`, as in the first example. If each record belongs to one related record, as an order belongs to a customer, it may be `Sortable` too. With [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable), neither the foreign key nor the related column may be empty.

### Showing several related values

If a record has many related records, the column shows the value of each that has one. Pass a pointer to the relationship to `table.NewRelationshipTextColumn`, and a function that returns the field to show. You may shorten the list using `LimitList`:

```go title="admin/customers.go" preview="Two order numbers and the words and 2 more beside Ethan Carter, and one order number beside Poppy Turner."

// OrderNumbersTable lists the customers with the numbers of their orders,
// the first two of them and a count of the rest.
func OrderNumbersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewRelationshipTextColumn(&c.Orders, func(o *models.Order) *string { return &o.Number }).Label("Orders").LimitList(2),
	)
}

```

For the other ways to show a list, see the [text column](text-column.md#showing-a-list).

### Peeking at the related record

While your team packs an order, they may need the customer's phone number. You may show more of the related record in a small card using `Peek`, so nobody has to leave the list:

```go title="admin/orders.go" preview="The Orders list with a card open below Ethan Carter that shows the name, email, phone and country of the customer, and the date they joined."

// PeekedCustomerTable opens a card of each order's customer beside their name.
func PeekedCustomerTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Customer.Name).
			Label("Customer").
			Peek(),
	)
}

```

The name has a dotted line below it. The card opens when the user rests the pointer on the name, focuses it or presses it. If the name is also a link, a button beside it opens the card.

The card shows the [infolist](../infolists/index.md) of the customer's resource, so that resource needs one. It leaves out the sections that [load later](../infolists/entries.md#loading-a-section-later). The user only gets a card if they may view the customer.

To show only a few values, choose them with the `PeekFunc` method. They appear in the order you name them:

```go title="admin/orders.go" preview="The same card with the email, phone and country of the customer alone."

// ContactCardTable shows on the card how to reach the customer.
func ContactCardTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Customer.Name).
			Label("Customer").
			PeekFunc(func(c *models.Customer) *entries.Peek {
				return entries.NewPeek(&c.Email, &c.Phone, &c.Country)
			}),
	)
}

```

Each value must be an entry of the infolist, and the card uses the label and the format it has there. You may also show an entry that isn't a field of the customer.

- For a field of a related record, pass its pointer, as in `&p.Category.Name`.
- `Relationship` takes a relationship to several records and a function that returns the field.
- `Named` takes the name of a computed entry or a count, such as `orders_count`.

A peek needs a relationship that leads to one record. You may also use it on an [entry](../infolists/text-entry.md#peeking-at-the-related-record).

## Counting related records

To count related records, use `table.NewCountTextColumn`. A record without any shows 0:

```go title="admin/customers.go" preview="A sortable Orders column with the two customers’ order counts, 7 and 1."

// OrdersTable lists the customers with how many orders each has placed.
func OrdersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewCountTextColumn(&c.Orders).Label("Orders").Sortable(),
	)
}

```

Your team may [sort by the count](#sorting-by-a-total), as in this example.

:::warning
In a list, the columns of this section and the next include every related record that isn't in the trash, even those the user may not view. In a list of records that several tenants share, they include the related records of the current tenant alone. If the value is private, [restrict the column](columns.md#restricting-access-to-a-column).
:::

Your model needs a field for the count. The other columns in this section and the next also need one. Each has a type, a JSON name and a `model` tag:

| Column | Field | JSON name | Tag |
|---|---|---|---|
| Count | `OrdersCount *int64` | `orders_count,omitzero` | `model:"count"` |
| Exists | `OrderItemsExists *bool` | `order_items_exists,omitzero` | `model:"exists=order_items"` |
| Sum | `OrdersSumTotal *float64` | `orders_sum_total,omitzero` | `model:"sum=orders.total"` |
| Average | `OrdersAvgTotal *float64` | `orders_avg_total,omitzero` | `model:"avg=orders.total"` |
| Largest | `OrdersMaxPlacedAt *time.Time` | `orders_max_placed_at,omitzero` | `model:"max=orders.placed_at"` |
| Smallest | `OrdersMinPlacedAt *time.Time` | `orders_min_placed_at,omitzero` | `model:"min=orders.placed_at"` |

A largest or smallest value has the type of its column. Use a pointer, so that a customer without orders has none.

### Checking for related records

If the number doesn't matter, you may show whether there are any related records at all. Use `table.NewExistsTextColumn` to show "Yes" or "No":

```go title="admin/products.go" preview="An Ever sold column reading Yes for one product and No for the other."

// EverSoldTable lists the products with whether any order holds them.
func EverSoldTable(p *models.Product) *table.Table {
	return table.New(
		table.NewExistsTextColumn(&p.OrderItems).Label("Ever sold"),
	)
}

```

For a check or a cross instead, use `table.NewExistsIconColumn` from the [icon column](icon-column.md#checking-for-related-records).

## Adding up related values

To see how much each customer has spent, add up their orders using `table.NewSumTextColumn`. A function returns the field to add up. A customer without orders shows 0:

```go title="admin/customers.go" preview="A Spent column with the two customers’ order totals in dollars, $1,149.00 and $129.00."

// SpentTable lists the customers with what their orders came to.
func SpentTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").Money("USD"),
	)
}

```

For an average, use `table.NewAvgTextColumn`. If there is nothing to average, the cell shows a dash:

```go title="admin/customers.go" preview="An Average order column with $164.14 for the first customer and $129.00 for the second."

// AverageOrderTable lists the customers with what their average order came
// to.
func AverageOrderTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewAvgTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Average order").Money("USD"),
	)
}

```

### Showing the first or last value

To see when each customer last ordered, show the largest value of a related column using `table.NewMaxTextColumn`. For the smallest, use `table.NewMinTextColumn`:

```go title="admin/customers.go" preview="A First order and a Last order column: January 18 and November 14, 2026 for the first customer, and November 20, 2026 in both for the second."

// OrderDatesTable lists the customers with the dates of their first and
// their last order.
func OrderDatesTable(c *models.Customer) *table.Table {
	placedAt := func(o *models.Order) *time.Time { return &o.PlacedAt }

	return table.New(
		table.NewMinTextColumn(&c.Orders, placedAt).Label("First order").Date(),
		table.NewMaxTextColumn(&c.Orders, placedAt).Label("Last order").Date(),
	)
}

```

You may use them with dates, numbers and text, and format the result as you would the column itself. A customer without orders shows a dash.

### Sorting by a total

A total is often what your team wants to order the list by, such as the customers who spent the most. To let them sort by a count, a sum, an average, or a largest or smallest value, use `Sortable`:

```go title="admin/customers.go"

// BestCustomersTable lets the team sort the customers by what their orders
// came to.
func BestCustomersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent").Money("USD").Sortable(),
	)
}

```

A customer without orders has a sum of 0, and sorts as 0. They have no average and no largest or smallest value, so they come last in both directions. To put them first, use `SortNulls`, as for any [empty value](sorting-and-pagination.md#placing-empty-values).

To sort, the database works out the total of every record that matches, not only of those on the page. On a large table, add an index to the column that links the records, such as `customer_id` on the orders.

A table with [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable) can't sort by a total. No table can sort by an existence check, or search by a total.

To compare a total with a goal, you may show it as a [bar](progress-column.md).

### Adding a condition to a total

Sometimes only some of the related records count, such as the orders that still wait to leave the warehouse. Give your model a relationship that finds only those:

```go title="models/order.go"

// Open keeps the orders of query that still wait to leave the warehouse.
func (Order) Open(query *model.Builder[Order]) *model.Builder[Order] {
	return query.WhereIn("status", []OrderStatus{OrderStatusPending, OrderStatusProcessing})
}

```

```go title="models/customer.go"
// OpenOrders are the orders that still wait to leave the warehouse, and
// OpenOrdersCount is how many there are.
OpenOrders      []Order `json:"open_orders,omitzero" model:"has_many,scope=Open"`
OpenOrdersCount *int64  `json:"open_orders_count,omitzero" model:"count"`
```

Then use it in the column like any other relationship. Your team may sort by it too:

```go title="admin/customers.go"

// OpenOrdersTable lists the customers with how many of their orders still
// wait to leave the warehouse.
func OpenOrdersTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewCountTextColumn(&c.OpenOrders).Label("Open orders").Sortable(),
	)
}

```

## Showing a value from the link

A product may have many tags, and a tag may belong to many products. The row that links the two can hold details of its own, such as whether your team chose the tag. You may show them in a [relation manager](../resources/managing-relationships.md) using `table.NewJoinRowTextColumn`:

```go title="admin/product_tags.go"

// TagsTable lists a product's tags in its relation manager, with whether the
// team chose each.
func TagsTable(t *models.Tag) *table.Table {
	return table.New(
		table.NewTextColumn(&t.Name),
		table.NewJoinRowTextColumn(func(l *models.ProductTag) *bool { return &l.Curated }).Label("Chosen by the team"),
	)
}

```

This only works in the relation manager of such a relationship. Your team can't sort or search by the value. For an icon, use `table.NewJoinRowIconColumn`.

## Computing a value

You may work out a value from the rest of the record. Pass a name and a function to `table.NewComputedTextColumn`. This column shows a customer's phone number, or their email address if they left no number:

```go title="admin/customers.go" preview="A Contact column with a phone number for one customer and an email address for the other."

// ContactTable lists the customers by the number the team calls, or else
// the address it writes to.
func ContactTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewComputedTextColumn("contact", func(_ context.Context, customer *models.Customer) string {
			if customer.Phone != nil {
				return *customer.Phone
			}
			return customer.Email
		}).
			SortableBy(&c.Email).
			SearchableBy(&c.Phone, &c.Email),
	)
}

```

Halogen makes the column's label from this name. It must differ from the names of your other columns and of the model's fields.

The database can't run your function, so say which columns stand in for it. Pass the ones to sort by to `SortableBy`, and the ones to search to `SearchableBy`.

### Loading a slow value later

If the value takes long to work out, the whole list waits for it. You may show the rows first and fill in the value afterwards using `Lazy`:

```go title="admin/orders.go" preview="A Fraud risk column reading Low, Medium and Review."
import (
	"context"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// FraudRiskTable lists the orders with the risk that the store's fraud rules
// give each, computed once the rows show.
func FraudRiskTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewComputedTextColumn("fraud_risk", fraudRisk).
			Label("Fraud risk").
			Lazy(),
	)
}

// fraudRisk runs the store's fraud rules, which take a while over an order.
func fraudRisk(_ context.Context, order *models.Order) string {
	switch {
	case order.ShippingCountry == "US" || order.ShippingCountry == "CA":
		return "Low"
	case order.GiftWrap:
		return "Review"
	default:
		return "Medium"
	}
}

```

The cell shows a placeholder while it waits. In a relation manager or a [table widget](../widgets/index.md), the value still arrives with the rows.

### Loading a page of values together

A value may live in another service. For example, a carrier may provide the delivery status of each order. Asking once for each row would be slow, so `table.NewLoadedTextColumn` asks once for the whole page:

```go title="admin/orders.go" preview="A Delivery column reading Out for delivery for one order and Not with the carrier for two others."
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/table"

	"shop/models"
)

// DeliveryTable lists the orders with where the carrier has each.
func DeliveryTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewLoadedTextColumn("delivery", func(o *models.Order) string { return o.Number }, deliveries).
			Placeholder("Not with the carrier"),
	)
}

// deliveries asks the carrier where the orders numbered numbers are, in one
// request, and returns its answers by number.
func deliveries(ctx context.Context, numbers []string) (map[string]string, error) {
	return httpclient.JSON(numbers).PostJSON[map[string]string](ctx, "https://api.carrier.example/tracking")
}

```

The first function returns the key of a record, which is the order's number here. The second function receives every key on the page. It returns a map from each key to its value. A record missing from the map shows the placeholder.

The column loads after the rows, so you don't need `Lazy`. It can't be sorted or searched, and it stays empty in relation managers and table widgets.

### Reusing a loader

A form field or a plugin may already [load a value](../customization/custom-components.md) from a table of its own. Its `Load` method receives the records of a page and returns one value for each, in the same order. Pass it to `table.NewRelatedTextColumn` to show the value in a column:

```go title="admin/products.go"
import (
	"halogenhq.dev/halogen/table"

	"shop/admin/plugins"
	"shop/models"
)

// ReorderPointsTable lists the products with the stock at which the shop
// orders more.
func ReorderPointsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedTextColumn[models.Product, *int]("reorder_below", plugins.ReorderPoints{}).
			Label("Reorder below").
			Placeholder("Default"),
	)
}

```

This column also loads after the rows.

## Available methods

The methods you may use on a [text column](text-column.md) and on [every column](columns.md) work here too.

| Option | Method | Does |
|---|---|---|
| Related value | `NewTextColumn`, `NewRelationshipTextColumn` | Show a column of the related records. |
| Card | `Peek`, `PeekFunc` | Show more of the related record in a card. |
| Count | `NewCountTextColumn` | Count the related records. |
| Existence | `NewExistsTextColumn`, `NewExistsIconColumn` | Show whether there are any related records. |
| Sum | `NewSumTextColumn` | Add up a related column. |
| Average | `NewAvgTextColumn` | Average a related column. |
| Largest | `NewMaxTextColumn` | Show the largest value of a related column, such as the last date. |
| Smallest | `NewMinTextColumn` | Show the smallest value of a related column, such as the first date. |
| Link | `NewJoinRowTextColumn`, `NewJoinRowIconColumn` | Show a column of the row that links two records. |
| Computed | `NewComputedTextColumn` | Show the result of your function. |
| Sorting | `Sortable`, `SortableBy` | Sort by a total, or choose the columns behind a sort. |
| Search | `SearchableBy` | Choose the columns behind a search. |
| Later | `Lazy` | Show the rows before the value. |
| Together | `NewLoadedTextColumn` | Load the values of a page in one call. |
| Your own value | `NewRelatedTextColumn` | Load a related value you wrote. |
