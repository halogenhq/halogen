// Package admin holds the constraint examples for "QueryBuilder".
package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/filters/query-builder-3

// StockRules limits the size of a stock query.
func StockRules(p *models.Product) *table.QueryBuilder {
	return table.NewQueryBuilder().
		Constraints(table.NewNumberConstraint(&p.Stock), table.NewBooleanConstraint(&p.Featured)).
		MaxRules(10).
		MaxDepth(2)
}

//#endregion tables/filters/query-builder-3

//#region tables/filters/query-builder-4

// Email offers matches on an address or its domain.
func Email(c *models.Customer) *table.TextConstraint {
	return table.NewTextConstraint(&c.Email).
		Operators(schema.QueryOperatorEndsWith, schema.QueryOperatorEquals)
}

//#endregion tables/filters/query-builder-4

//#region tables/filters/query-builder-5

// Featured lets the team find products on the home page.
func Featured(p *models.Product) *table.BooleanConstraint {
	return table.NewBooleanConstraint(&p.Featured).Label("On the home page")
}

//#endregion tables/filters/query-builder-5
