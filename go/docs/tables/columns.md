# Columns

Choose column headings, control who sees each value and arrange rows on narrow screens.

## Introduction

A column shows one value from each record in your [table](index.md). By default, Halogen looks for its heading in your catalog. If there isn't one, it turns the field name into a heading such as **Created at**.

You may write your own heading using the `Label` method. Here, one column counts each customer's orders:

```go title="admin/customers.go" preview="An Orders column holding the two customers’ order counts, 7 and 1."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Customers counts the orders of each customer.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(
				form.NewTextInput(&c.Name).Required(),
			)
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewCountTextColumn(&c.Orders).Label("Orders"),
			)
		})
}

```

The options on this page work on several kinds of columns. Each kind also has its own, such as formatting a [price](text-column.md) or cropping a [photo](image-column.md).

## Explaining a heading

If your team needs to know what a total includes, you may explain it using `HeaderTooltip`. A help icon appears beside the heading, and the explanation opens when the user hovers over the icon, focuses it or presses it:

```go title="admin/orders.go" preview="Order numbers beside a Total column with $378.00, $129.00 and $64.50 and a help icon beside its heading."

// TotalTable says in its header what an order's total covers.
func TotalTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).
			Money("USD").
			HeaderTooltip("Shipping included"),
	)
}

```

A long heading can take up more room than the values below it. To let it continue on a second line, use `WrapHeader`:

```go title="admin/customers.go" preview="Customer names beside 7 and 1 under the heading Number of orders placed, split across lines."

// YearTable lists the customers beside a narrow count under a long header.
func YearTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewCountTextColumn(&c.Orders).
			Label("Number of orders placed").
			Width("1%").
			WrapHeader(),
	)
}

```

## Sorting and searching

To let your team sort the table by clicking a heading, use `Sortable`:

```go title="admin/orders.go" preview="A Placed at column of order dates and times under a sortable header."

// PlacedTable sorts the orders by when they were placed.
func PlacedTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.PlacedAt).DateTime().Sortable())
}

```

By default, records without a value come last in both directions. If you're packing orders, you may want those that haven't shipped to come first. Pass `table.NullsFirst` to `SortNulls`:

```go title="admin/orders.go" preview="A Shipped at column sorted with an empty date above November 15, 2026."

// WaitingFirst sorts the orders that haven't shipped above the others.
func WaitingFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

```

If the table uses [cursor pagination](sorting-and-pagination.md#keep-a-cursor-stable), only make a column sortable if every record has a value for it.

To include a column in the table's search, use `Searchable`:

```go title="admin/customers.go" preview="An Email column with ethan.carter@example.com and poppy.turner@example.com under a Search by Email box."

// EmailTable finds the customers by their address.
func EmailTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Email).Searchable())
}

```

You may also give a column [its own search box](searching.md#giving-a-column-its-own-search-box).

## Letting users choose their columns

If some people need a column and others don't, you may make it `Toggleable`. Your team can then hide it under **Display**:

```go title="admin/customers.go" preview="The open Columns menu with Created at selected."

// SignupTable shows the signup day until the user hides it.
func SignupTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.CreatedAt).Date().Toggleable())
}

```

To leave a column hidden until someone chooses it, use `ToggleableHiddenByDefault`:

```go title="admin/customers.go" preview="The open Columns menu with Name visible and Phone unchecked."

// PhoneTable hides the phone numbers until the user shows them.
func PhoneTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name), table.NewTextColumn(&c.Phone).ToggleableHiddenByDefault())
}

```

The browser remembers each user's choices for the resource.

:::warning
A column hidden by default still reaches the browser. If only some users may read it, check a policy ability instead.
:::

## Restricting access to a column

If only some users may see a column, pass a policy ability to `VisibleFor`. The ability receives the user without a record, since it decides about the whole column:

```go title="admin/customers.go"

// SpentTable shows an admin what each customer's orders came to.
func SpentTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).
			Money("USD").
			VisibleFor(ViewRevenue),
	)
}

```

For example, only admins may see how much a customer has spent. Here is the policy and the customer table as a member of staff sees it:

```go title="admin/customers.go" preview="Customers under a search box and a Display button, with sortable Name, Country, Orders and Customer since columns: Ethan Carter with 7 orders and Poppy Turner with 1."
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/numeric"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// ViewRevenue lets an admin read what the customers spend.
func ViewRevenue() auth.Ability[models.User] {
	return func(_ context.Context, user *models.User) error {
		return auth.Allow(user.Role == models.RoleAdmin)
	}
}

// Customers lists who buys from the shop, with how many orders each has
// placed and, for an admin, what they came to.
func Customers() *halogen.Resource[models.Customer, models.User] {
	return panels.NewResource[models.Customer]().
		Policy(halogen.Policy[models.Customer, models.User]{
			ViewAny: policies.ViewAnyCustomers,
			Create:  policies.CreateCustomer,
			Update:  policies.UpdateCustomer,
			Delete:  policies.DeleteCustomer,
		}).
		RecordTitleAttribute(func(c *models.Customer) *string { return &c.Name }).
		Form(func(c *models.Customer) *form.Form {
			return form.New(form.NewTextInput(&c.Name).Required())
		}).
		Table(func(c *models.Customer) *table.Table {
			return table.New(
				table.NewTextColumn(&c.Name).Sortable().Searchable(),
				table.NewTextColumn(&c.Phone).ToggleableHiddenByDefault(),
				table.NewTextColumn(&c.Country).
					Sortable().
					VisibleFrom(schema.ContainerSizeMD),
				table.NewCountTextColumn(&c.Orders).
					Label("Orders").
					Sortable(),
				table.NewSumTextColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).
					Label("Spent").
					Money("USD").
					HeaderTooltip("Every order's total, shipping included").
					VisibleFor(ViewRevenue),
				table.NewTextColumn(&c.CreatedAt).
					Label("Customer since").
					Date().
					Sortable().
					Toggleable(),
			)
		})
}

```

Halogen checks the ability on every request. For a user who doesn't pass, the server leaves out the column and its values. They can't search, sort or filter by it either.

To leave a column out for everyone, use the `Hidden` method:

```go title="admin/customers.go"

// WithheldPhoneTable shows nobody the phone numbers.
func WithheldPhoneTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Phone).Hidden())
}

```

## Fitting the available space

If a column is useful only when there's room, you may set a minimum size using `VisibleFrom`. Halogen measures the table and not the window, so the same table can show fewer columns in a side panel:

```go title="admin/customers.go" preview="A Name column with Country beside it."

// CountryTable shows the countries where the table has room for them.
func CountryTable(c *models.Customer) *table.Table {
	return table.New(table.NewTextColumn(&c.Name), table.NewTextColumn(&c.Country).VisibleFrom(schema.ContainerSizeMD))
}

```

When rows turn into [cards](#cards), a card may still show the column.

To set a column's width, pass a CSS value to `Width`. In this example, the order number takes up `8rem`:

```go title="admin/orders.go" preview="A narrow Number column beside a delivery note that wraps."

// NumberTable gives the order numbers a width of their own.
func NumberTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Wrap(), table.NewTextColumn(&o.Number).Width("8rem"))
}

```

To give a column the space the others leave, use `Grow`. This also works inside a [split](layout.md#laying-out-a-card):

```go title="admin/orders.go" preview="A Number column beside a Notes column that fills the rest of the row."

// NotesTable gives the notes the width that the other columns leave.
func NotesTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Notes).LineClamp(2).Grow())
}

```

### Aligning the values

Text starts at the start of its column. Counts, sums and averages of related records line up at the end, as do numbers that you [format](text-column.md#text-formatting). To move the values of a column, use `Alignment`. The heading follows them:

```go title="admin/customers.go" preview="Customer names beside a Country column, whose values line up at the end of their cells."

// AlignedCountryTable lines the countries up at the end of their cells.
func AlignedCountryTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Name),
		table.NewTextColumn(&c.Country).Alignment(schema.AlignmentEnd),
	)
}

```

By default, values sit in the middle of a tall row. To line up a date with the first line of a note, use `VerticalAlignment`:

```go title="admin/orders.go" preview="A placement date aligned with the top of a delivery note that takes several lines."

// TopTable keeps the placement time at the top of a tall row.
func TopTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Notes).Wrap().Width("16rem"),
		table.NewTextColumn(&o.PlacedAt).
			DateTime().
			VerticalAlignment(schema.VerticalAlignmentStart),
	)
}

```

### Choosing what appears on a card

When the table is too narrow for rows, such as on a phone, Halogen shows a card for each record. By default, the card's heading is the record title or the first plain text column. The card also shows a badge, an image and up to two more values if the table has them.

You may choose the heading and the line below it using `CardTitle` and `CardDescription`. Use `CardBadge` for the badge that starts the last line, and `CardMeta` for each fact after it. If several columns have a badge, the first one with a value starts the line and the others follow it:

```go title="admin/orders.go" preview="Order 10263 with its destination, status badge and total. On a narrow screen, they form a card."

// CardTable heads each order's card with its number.
func CardTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).CardTitle(),
		table.NewTextColumn(&o.ShippingCountry).CardDescription(),
		table.NewTextColumn(&o.Status).Badge().CardBadge(),
		table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
	)
}

```

If you narrow your browser window, the example turns into a card.

A card leaves out a fact that's empty, unless its column has a placeholder. Once you assign a place to any column, the card shows only the columns with a place and the one that links to the record. You may also [put a photo beside the title](image-column.md#card_image).

## Linking a cell

You may link a text or icon cell to a different address for each record using `URLFunc`. Here, clicking a customer's email address opens a message to them:

```go title="admin/customers.go" preview="Two linked customer email addresses under the Email heading."

// WriteToTable links each address to a message to it.
func WriteToTable(c *models.Customer) *table.Table {
	return table.New(
		table.NewTextColumn(&c.Email).
			URLFunc(func(_ context.Context, customer *models.Customer) (string, error) {
				return "mailto:" + customer.Email, nil
			}),
	)
}

```

The function runs on the server for each row. If a row should keep its usual link, return an empty string.

By default, the link opens in the same tab. To keep the table open, add `OpenURLInNewTab`.

### Linking to a related record

If the text comes from a [related record](relationship-columns.md), you may link to that record's page using `URLToRelated`. This example opens the page in a new tab:

```go title="admin/orders.go" preview="A Customer column with links to Ethan Carter and Poppy Turner."

// CustomerTable links each order's customer to their own page.
func CustomerTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Customer.Name).
			Label("Customer").
			URLToRelated().OpenURLInNewTab(),
	)
}

```

The relationship must point to one record, and its model must have a resource in the panel. For a belongs-to relationship, the foreign key must hold the related record's primary key.

The link opens the page that [the row of the record's own list](layout.md#choosing-what-a-click-does) opens: the edit page, or the view page if the user may only view the record. If the scope or policy rules out both, the user sees the text alone. Halogen looks up the related records of a page together, so a long page doesn't mean a query for each row.

## Available methods

These are the options you may use on a column. Sorting, searching and links depend on the kind of column and where its value comes from.

| Option | Method | Does |
|---|---|---|
| Heading | `Label` | Choose the text above the values. |
| Help | `HeaderTooltip` | Explain a heading with a help icon. |
| Long headings | `WrapHeader` | Let a heading take several lines. |
| Sorting | `Sortable`, `SortNulls` | Allow sorting and place missing values first or last. |
| Search | `Searchable` | Look for matches in this column. |
| User choice | `Toggleable`, `ToggleableHiddenByDefault` | Let each user show or hide the column. |
| Access | `VisibleFor`, `Hidden` | Check an ability or omit the column for everyone. |
| Container | `VisibleFrom` | Show the column when the table has room. |
| Width | `Width`, `Grow` | Set a width or fill the remaining space. |
| Alignment | `Alignment`, `VerticalAlignment` | Position the heading and the values. |
| Cards | `CardTitle`, `CardDescription`, `CardBadge`, `CardMeta` | Choose which values appear on a card and where. |
| Links | `URLFunc`, `OpenURLInNewTab` | Choose a cell's destination and tab. |
| Relationship | `URLToRelated` | Link to the related record's page. |
