# Query Builder

Let your team build a filter from rules they choose and combine.

## Introduction

A query builder is a [filter](filters.md) that your team puts together from rules. You decide which fields they may use by passing a list of constraints to the `Constraints` method:

```go title="admin/orders.go" preview="The open Filters panel with two rules, Ships to starts with United and Status isn’t Cancelled, above the Add rule and Add “or” groups buttons."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders lets the team write its own rules.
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
			return form.New(
				form.NewTextInput(&o.Number).Required(),
			)
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(
				table.NewTextColumn(&o.Number),
			).Filters(
				table.NewQueryBuilder().Label("Rules").Constraints(
					table.NewTextConstraint(&o.ShippingCountry).Label("Ships to"),
					table.NewSelectConstraint(&o.Status).EnumOptions(models.OrderStatuses...),
					table.NewDateConstraint(&o.PlacedAt).Label("Placed"),
				),
			)
		})
}

```

Each rule has a field, a comparison and, when it needs one, a value. A record must match every rule to stay in the table.

To accept one thing or another, your team may press **Add “or” groups**. Each group holds its own rules, and a record needs to match only one of the groups.

The filter is called **Builder** unless you give it a `Label`. A constraint may have a label too, as above. If a table has two query builders, give one another `Name`, as you do for [two filters on one column](filters.md#using-a-column-twice).

If a rule in the URL isn't valid, the query builder doesn't filter the table at all, and a notice names it.

## Text constraint

A text constraint checks what a value contains, starts with, ends with or equals:

```go title="admin/customers.go" preview="An Email rule with its comparisons open: contains, doesn’t contain, starts with, doesn’t start with, ends with, doesn’t end with and equals."

// AnyEmail compares an address in four ways.
func AnyEmail(c *models.Customer) *table.TextConstraint {
	return table.NewTextConstraint(&c.Email)
}

```

Every comparison comes with its opposite, such as **doesn't contain**, which also finds the records without a value. Capital letters don't matter, except that **equals** follows your database's own rules. If the column may be `null`, your team can also ask whether it is filled or blank.

### Choosing the comparisons

If some comparisons don't help your team, you may list the ones to offer using `Operators`. They appear in the order you give:

```go title="admin/customers.go" preview="An Email rule offering ends with, doesn’t end with, equals and doesn’t equal."

// Email offers matches on an address or its domain.
func Email(c *models.Customer) *table.TextConstraint {
	return table.NewTextConstraint(&c.Email).
		Operators(schema.QueryOperatorEndsWith, schema.QueryOperatorEquals)
}

```

This works on text, number and date constraints. The names start with `schema.QueryOperator`, and the panel won't start if one doesn't fit the constraint.

## Number constraint

A number constraint sets the lowest or highest value to accept, or asks for an exact one:

```go title="admin/products.go" preview="A Stock rule with its comparisons open."

// Stock compares the units on the shelf.
func Stock(p *models.Product) *table.NumberConstraint {
	return table.NewNumberConstraint(&p.Stock)
}

```

It takes any number column, decimals included.

## Date constraint

A date constraint finds records after or before a day, on that day, in a month or year, or in a range that moves with today, such as the last seven days:

```go title="admin/orders.go" preview="A Placed rule with its comparisons open, from is after to isn’t in the range."

// Placed compares the day an order was placed.
func Placed(o *models.Order) *table.DateConstraint {
	return table.NewDateConstraint(&o.PlacedAt).Label("Placed")
}

```

If the column may be `null`, your team can also ask whether the date is filled or blank.

## Boolean constraint

A boolean constraint asks whether a column is true or false:

```go title="admin/products.go" preview="A Home page rule set to is true, with Studio Headphones in the list behind it."

// Featured lets the team find products on the home page.
func Featured(p *models.Product) *table.BooleanConstraint {
	return table.NewBooleanConstraint(&p.Featured).Label("Home page")
}

```

## Select constraint

A select constraint offers the values and labels you pass to `Options`. Your team may choose more than one, and a record matches if it has any of them:

```go title="admin/orders.go" preview="A Status rule set to is Waiting for payment, with order 10265 in the list behind it."

// Stage offers two of the orders' statuses, in the team's words.
func Stage(o *models.Order) *table.SelectConstraint {
	return table.NewSelectConstraint(&o.Status).Options(
		form.Option(string(models.OrderStatusPending), "Waiting for payment"),
		form.Option(string(models.OrderStatusProcessing), "Being packed"),
	)
}

```

If the column holds an [enum](../resources/enums.md), you may offer all of its values using `EnumOptions`, as the first example does.

## Relationship constraint

A relationship constraint asks whether a record has any related records. Here, your team can find customers who have never ordered:

```go title="admin/customers.go" preview="An Orders rule offering has any and has none, with has none chosen and Yuki Tanaka in the list behind it."

// HasOrders tells the customers with an order from the others.
func HasOrders(c *models.Customer) *table.RelationshipConstraint {
	return table.NewRelationshipConstraint(&c.Orders)
}

```

## Finding empty values

Text and date constraints notice when a column may be `null`. For a number or a select, add the `Nullable` method to offer **is filled** and **is blank**:

```go title="admin/customers.go" preview="A Region rule offering is, isn’t, is filled and is blank, with is blank chosen and Poppy Turner in the list."

// Region also asks whether a customer has a region.
func Region(c *models.Customer) *table.SelectConstraint {
	return table.NewSelectConstraint(&c.Region).
		Options(form.Option("CA", "California"), form.Option("NY", "New York")).
		Nullable()
}

```

A record without a value also matches **isn't** on a select, **doesn't equal**, and the opposite of every text comparison. A customer without a region is found by **Region isn't California**. To leave those customers out, your team adds a second rule, **Region is filled**.

The opposites that compare with a bound or a date, such as **is less than** and **isn't on**, leave out the records without a value. So does **is false**.

## Limiting the rules

By default, a query builder accepts 100 rules, with groups up to five levels deep. A long list of rules makes a slow query, so you may lower both limits using `MaxRules` and `MaxDepth`:

```go title="admin/products.go"

// StockRules limits the size of a stock query.
func StockRules(p *models.Product) *table.QueryBuilder {
	return table.NewQueryBuilder().
		Constraints(table.NewNumberConstraint(&p.Stock), table.NewBooleanConstraint(&p.Featured)).
		MaxRules(10).
		MaxDepth(2)
}

```

Neither limit can be zero or higher than its default. With a depth of one, there are no "or" groups.

## Available methods

| Option | Method | Does |
|---|---|---|
| Fields | `Constraints` | Choose what your team may write rules about. |
| Label | `Label` | Name the query builder or a constraint. |
| URL name | `Name` | Tell two query builders apart. |
| Limits | `MaxRules`, `MaxDepth` | Lower the number of rules or of nested levels. |
| Text | `NewTextConstraint` | Compare part or all of a text. |
| Number | `NewNumberConstraint` | Compare with a number. |
| Date | `NewDateConstraint` | Compare with a day, a month, a year or a range such as the last seven days. |
| Boolean | `NewBooleanConstraint` | Ask whether a value is true. |
| Select | `NewSelectConstraint`, `Options`, `EnumOptions` | Compare with values from a list. |
| Relationship | `NewRelationshipConstraint` | Ask whether related records exist. |
| Comparisons | `Operators` | Choose the comparisons for text, numbers or dates. |
| Empty values | `Nullable` | Add **is filled** and **is blank** to a constraint. |

A query builder is a filter, so you may also keep it [in view](filters.md#keeping-a-filter-in-view).
