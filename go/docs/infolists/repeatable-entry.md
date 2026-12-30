# Repeatable Entry

Show each related record or stored item with entries of its own, one below another, side by side or in a table.

## Introduction

A repeatable entry shows the same entries for each item of a list. For example, a customer has several addresses, and each one has a label and a street. Pass the list to `entries.NewRepeatableEntry` and the entries of an item to `Schema`:

```go title="admin/customers.go" preview="A View page with the Home address at 1480 Valencia Street, a line, and the Office address at 600 Montgomery Street."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// AddressCardsInfolist shows each of a customer's addresses in a card.
func AddressCardsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label),
					entries.NewTextEntry(&a.Street),
				}
			}),
	)
}

```

By default, the items stack with a line between them. In a modal or an expanded table row, each item gets a card instead. A customer without addresses shows the entry's [placeholder](entries.md#explaining-a-value).

A repeatable entry only works in an infolist. In a form, use a [repeater](../forms/repeater.md).

## Reading items from a field

The field holds the addresses as JSON, in a `db.JSON[[]Address]` or a pointer to one. `Schema` receives an empty address, and each entry takes a pointer to one of its fields:

```go title="models/customer.go"

// Address is an address that a customer ships to, one of the list on their
// record.
type Address struct {
	// Label is what the customer calls it, such as "Home" or "Office".
	Label      string  `json:"label"`
	Street     string  `json:"street"`
	City       string  `json:"city"`
	PostalCode *string `json:"postal_code"`
	Country    string  `json:"country"`
	// Primary is where an order ships unless the customer picks another.
	Primary bool `json:"primary"`
}

```

## Showing related records

You may show the records of a relationship using `entries.NewRelationshipRepeatableEntry`. It works with a `has_many` or a `belongs_to_many` relationship. Here, the customer's orders appear in a [table](#showing-the-items-in-a-table):

```go title="admin/customers.go" preview="A table of three orders with their number, status badge, total and date."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// OrdersInfolist shows a customer's orders as the rows of a table.
func OrdersInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRelationshipRepeatableEntry(&c.Orders).
			Label("Orders").
			Schema(func(o *models.Order) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&o.Number).Prefix("#"),
					entries.NewTextEntry(&o.Status).
						Badge().
						EnumLabels(models.OrderStatuses...).
						EnumColors(models.OrderStatuses...),
					entries.NewTextEntry(&o.Total).Money("USD"),
					entries.NewTextEntry(&o.PlacedAt).Date(),
				}
			}).
			Table(
				entries.NewTableColumn("Order"),
				entries.NewTableColumn("Status"),
				entries.NewTableColumn("Total").Alignment(schema.AlignmentEnd).Width("8rem"),
				entries.NewTableColumn("Placed"),
			),
	)
}

```

If the panel has a resource for the related records, Halogen only loads those the user may list. A record that its policy doesn't let the user view shows without its private files.

The entries inside read the item itself. They can't show another relationship or sit in a section that loads later.

## Arranging the items

By default, the items stack and their entries share one column. You may put the items side by side using `Grid` and arrange the entries inside each item using `Columns`:

```go title="admin/customers.go" preview="A View page with Home and Office side by side, each with a check or a cross, a street, a city and a country."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// AddressesInfolist shows a customer's addresses as cards, two beside each
// other.
func AddressesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Label("Addresses").
			Grid(2).
			Columns(2).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label).HiddenLabel().Weight(schema.FontWeightMedium),
					entries.NewIconEntry(&a.Primary).
						Boolean().
						Labels(table.ValueLabel(true, "Primary"), table.ValueLabel(false, "Other")).
						IconOnly(),
					entries.NewTextEntry(&a.Street).ColumnSpanFull(),
					entries.NewTextEntry(&a.City),
					entries.NewTextEntry(&a.Country),
				}
			}),
	)
}

```

When there's less room, fewer items share a row.

If the items are short, you may leave out the lines and the cards using `WithoutContainer`:

```go title="admin/customers.go" preview="A View page with the Home and Office addresses below each other without a line between them."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// PlainAddressesInfolist lists a customer's addresses without a card
// around each.
func PlainAddressesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Label("Addresses").
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&a.Label),
					entries.NewTextEntry(&a.Street),
				}
			}).
			WithoutContainer(),
	)
}

```

## Showing the items in a table

If your team compares the items, a table is easier to read. Pass a heading for each entry to `Table`, as the orders above do. Use `entries.NewTableColumn` to create one.

The first heading belongs to the first entry in `Schema`, the second to the second, and so on. If the numbers differ, the panel fails to start. If a user may not see an entry, its heading disappears too.

If you put several entries in a [group](../forms/layout.md), they share one cell and need one heading. If you call `Schema` again, its entries come after the ones you already added.

You may align a column using `Alignment` and give it a fixed CSS width using `Width`. The orders use both for their totals.

### Changing the headings

A narrow column may not need a visible heading. Use `HiddenHeaderLabel` to keep it for screen readers alone. To let a long heading take several lines, use `WrapHeader`:

```go title="admin/customers.go" preview="A table of addresses with a check or a cross under an empty heading and a heading on two lines."
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// AddressTableInfolist shows a customer's addresses in a table.
func AddressTableInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		entries.NewRepeatableEntry(&c.Addresses).
			Schema(func(a *models.Address) []form.Component {
				return []form.Component{
					entries.NewIconEntry(&a.Primary).Boolean().IconOnly(),
					entries.NewTextEntry(&a.Label),
					entries.NewTextEntry(&a.Street),
				}
			}).
			Table(
				entries.NewTableColumn("Primary").HiddenHeaderLabel().Width("3rem"),
				entries.NewTableColumn("What the customer calls it").WrapHeader().Width("8rem"),
				entries.NewTableColumn("Street"),
			),
	)
}

```

## Limiting the number of items

By default, a repeatable entry shows up to 1,000 items. You may set another limit using `MaxItemsForProcessing`:

```go title="admin/orders.go"
import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"

	"shop/models"
)

// ItemsInfolist shows an order's items, refusing an order of more than 100.
func ItemsInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		entries.NewRelationshipRepeatableEntry(&o.Items).
			Schema(func(i *models.OrderItem) []form.Component {
				return []form.Component{
					entries.NewTextEntry(&i.Quantity),
					entries.NewTextEntry(&i.UnitPrice).Money("USD"),
				}
			}).
			MaxItemsForProcessing(100),
	)
}

```

If a record has more items than that, the View page fails with a 413 error. This way, your team never reads part of a list as if it were all of it.

If the list can keep growing, show the records in a [table below the page](../resources/managing-relationships.md) instead, which loads them a page at a time.

## Available methods

A repeatable entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Stored items | `NewRepeatableEntry` | Read a list from one field. |
| Related records | `NewRelationshipRepeatableEntry` | Read a relationship to many records. |
| Contents | `Schema` | Set the entries that each item shows. |
| Arrangement | `Grid`, `Columns`, `ResponsiveColumns` | Set the items in a row and the columns inside each. |
| Plain list | `WithoutContainer` | Leave out the lines or cards between the items. |
| Table | `Table`, `NewTableColumn` | Show the items as rows under headings. |
| Heading | `HiddenHeaderLabel`, `WrapHeader` | Hide a heading from view or let it wrap. |
| Column | `Alignment`, `Width` | Align a column or fix its width. |
| Limit | `MaxItemsForProcessing` | Change the limit on items. |
