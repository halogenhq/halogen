// Package admin holds the samples of the page "Planner" (docs/tables/planner.md).
package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/planner/options-limit

// EveryCategoryTable shows a row for up to 100 categories.
func EveryCategoryTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Planner(table.NewPlanner(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Relationship(&p.Category, &p.Category.Name).
			OptionsLimit(100))
}

//#endregion tables/planner/options-limit

//#region tables/planner/default-view

// SalesByMonthTable shows the sales of a month.
func SalesByMonthTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Planner(table.NewPlanner(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Relationship(&p.Category, &p.Category.Name).
			DefaultView(schema.PlannerViewMonth))
}

//#endregion tables/planner/default-view

//#region tables/planner/hours

// OpeningHoursTable shows the hours when the store is open.
func OpeningHoursTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Planner(table.NewPlanner(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Relationship(&p.Category, &p.Category.Name).
			Hours("08:00", "18:00"))
}

//#endregion tables/planner/hours

//#region tables/planner/without-moves

// FixedSalesTable keeps each sale at its time and in its row.
func FixedSalesTable(p *models.Product) *table.Table {
	return table.New(table.NewTextColumn(&p.Name)).
		Planner(table.NewPlanner(&p.SaleStartsAt).
			End(&p.SaleEndsAt).
			Relationship(&p.Category, &p.Category.Name).
			WithoutMoves())
}

//#endregion tables/planner/without-moves
