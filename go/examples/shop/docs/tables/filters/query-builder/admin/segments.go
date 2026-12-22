// Package admin holds the samples of the page "Query Builder"
// (docs/tables/query-builder.md).
package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/query-builder-1

// Rules lets the team combine the country, the status and the day placed.
func Rules(o *models.Order) *table.QueryBuilder {
	return table.NewQueryBuilder().Label("Rules").Constraints(
		table.NewTextConstraint(&o.ShippingCountry).Label("Ships to"),
		table.NewSelectConstraint(&o.Status).EnumOptions(models.OrderStatuses...),
		table.NewDateConstraint(&o.PlacedAt).Label("Placed"),
	)
}

//#endregion tables/filters/query-builder-1

//#region tables/query-builder/text

// AnyEmail compares an address in four ways.
func AnyEmail(c *models.Customer) *table.TextConstraint {
	return table.NewTextConstraint(&c.Email)
}

//#endregion tables/query-builder/text

//#region tables/filters/query-builder-4

// Email offers matches on an address or its domain.
func Email(c *models.Customer) *table.TextConstraint {
	return table.NewTextConstraint(&c.Email).
		Operators(schema.QueryOperatorEndsWith, schema.QueryOperatorEquals)
}

//#endregion tables/filters/query-builder-4

//#region tables/query-builder/number

// Stock compares the units on the shelf.
func Stock(p *models.Product) *table.NumberConstraint {
	return table.NewNumberConstraint(&p.Stock)
}

//#endregion tables/query-builder/number

//#region tables/query-builder/date

// Placed compares the day an order was placed.
func Placed(o *models.Order) *table.DateConstraint {
	return table.NewDateConstraint(&o.PlacedAt).Label("Placed")
}

//#endregion tables/query-builder/date

//#region tables/filters/query-builder-5

// Featured lets the team find products on the home page.
func Featured(p *models.Product) *table.BooleanConstraint {
	return table.NewBooleanConstraint(&p.Featured).Label("Home page")
}

//#endregion tables/filters/query-builder-5

//#region tables/query-builder/select

// Stage offers two of the orders' statuses, in the team's words.
func Stage(o *models.Order) *table.SelectConstraint {
	return table.NewSelectConstraint(&o.Status).Options(
		form.Option(string(models.OrderStatusPending), "Waiting for payment"),
		form.Option(string(models.OrderStatusProcessing), "Being packed"),
	)
}

//#endregion tables/query-builder/select

//#region tables/query-builder/relationship

// HasOrders tells the customers with an order from the others.
func HasOrders(c *models.Customer) *table.RelationshipConstraint {
	return table.NewRelationshipConstraint(&c.Orders)
}

//#endregion tables/query-builder/relationship

//#region tables/query-builder/nullable

// Region also asks whether a customer has a region.
func Region(c *models.Customer) *table.SelectConstraint {
	return table.NewSelectConstraint(&c.Region).
		Options(form.Option("CA", "California"), form.Option("NY", "New York")).
		Nullable()
}

//#endregion tables/query-builder/nullable

//#region tables/filters/query-builder-3

// StockRules limits the size of a stock query.
func StockRules(p *models.Product) *table.QueryBuilder {
	return table.NewQueryBuilder().
		Constraints(table.NewNumberConstraint(&p.Stock), table.NewBooleanConstraint(&p.Featured)).
		MaxRules(10).
		MaxDepth(2)
}

//#endregion tables/filters/query-builder-3
