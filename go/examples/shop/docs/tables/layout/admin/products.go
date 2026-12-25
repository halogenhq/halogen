package admin

import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/layout/heading

// CountTable says what the warehouse does with the list.
func CountTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		Heading("Stock count").
		Description("Compare each shelf with these numbers.")
}

//#endregion tables/layout/heading

//#region tables/layout/striped

// StripedTable shades every other product.
func StripedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		Striped()
}

//#endregion tables/layout/striped

//#region tables/layout/column-borders

// BorderedTable parts the columns with lines.
func BorderedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		ColumnBorders()
}

//#endregion tables/layout/column-borders

//#region tables/layout/5

// StockTable tints the products that run low.
func StockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		RecordColorFunc(func(product *models.Product) schema.Color {
			if product.Stock < 30 {
				return schema.ColorDanger
			}
			return ""
		})
}

//#endregion tables/layout/5

//#region tables/layout/density

// ComfortableTable gives each product a taller row.
func ComfortableTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		Density(schema.TableDensityComfortable)
}

//#endregion tables/layout/density

//#region tables/layout/record-actions-position

// ActionsFirstTable puts each row's actions before its columns.
func ActionsFirstTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Stock),
	).
		RecordActionsPosition(schema.RecordActionsPositionBeforeColumns)
}

//#endregion tables/layout/record-actions-position

//#region tables/layout/record-url

// StoreTable opens each product that the store sells on its page there.
func StoreTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
	).
		RecordURLFunc(func(_ context.Context, product *models.Product) (string, error) {
			if product.Status != models.ProductStatusActive {
				return "", nil
			}
			return "/products/" + product.Slug, nil
		})
}

//#endregion tables/layout/record-url

//#region tables/layout/without-record-url

// UnlinkedTable leaves the rows without a link.
func UnlinkedTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
	).
		WithoutRecordURL()
}

//#endregion tables/layout/without-record-url

//#region tables/layout/without-stacked-on-mobile

// ScrolledTable keeps its rows on a phone, which scrolls them sideways.
func ScrolledTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD"),
		table.NewTextColumn(&p.Stock),
	).
		WithoutStackedOnMobile()
}

//#endregion tables/layout/without-stacked-on-mobile
