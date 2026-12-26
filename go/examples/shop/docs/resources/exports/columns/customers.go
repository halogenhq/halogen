package admin

import (
	"context"
	"time"

	"go.laravel.com/numeric"

	"halogenhq.dev/halogen/export"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region resources/exporting/aggregates

func customersExport(c *models.Customer) *export.Exporter {
	return export.New(
		export.NewColumn(&c.Name),
		export.NewCountColumn(&c.Orders).Label("Orders"),
		export.NewSumColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Spent"),
		export.NewAvgColumn(&c.Orders, func(o *models.Order) *numeric.Decimal { return &o.Total }).Label("Average order"),
	)
}

//#endregion resources/exporting/aggregates

//#region resources/exporting/state

func productsExport(p *models.Product) *export.Exporter {
	return export.New(
		export.NewColumn(&p.Name),
		export.NewColumn(&p.Stock).
			Label("To order").
			StateFunc(func(_ context.Context, p *models.Product) any { return max(10-p.Stock, 0) }),
		export.NewRelationshipColumn(&p.Tags, func(t *models.Tag) *string { return &t.Name }).Label("Tags").Separator("; "),
	)
}

//#endregion resources/exporting/state

func skusExport(p *models.Product) *export.Exporter {
	//#region resources/exporting/formulas
	return export.New(
		export.NewColumn(&p.SKU).Label("SKU").WithoutFormulaInjectionProtection(),
	)
	//#endregion resources/exporting/formulas
}

// UncheckedProducts is the catalog, whose dialog starts with no columns.
func UncheckedProducts() *Resource[models.Product] {
	return Products().
		Export(unselectedExport).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextColumn(&p.SKU).Label("SKU"),
				table.NewTextColumn(&p.Price).Money("USD"),
				table.NewTextColumn(&p.Stock).Numeric(0),
			)
		})
}

func unselectedExport(*models.Product) *export.Exporter {
	//#region resources/exporting/selection
	return export.New().WithoutDefaultSelection()
	//#endregion resources/exporting/selection
}

func boundedExport(*models.Product) *export.Exporter {
	//#region resources/exporting/limits
	return export.New().MaxRows(10_000).Timeout(2 * time.Minute)
	//#endregion resources/exporting/limits
}

func queuedExport(*models.Product) *export.Exporter {
	//#region resources/exporting/queued
	return export.New().Queued().FileDisk("exports")
	//#endregion resources/exporting/queued
}
