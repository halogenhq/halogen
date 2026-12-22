// Package admin holds the samples of the page "TextColumn formatting"
// (docs/tables/text-column.md) that a panel's package holds.
package admin

//#region tables/text-column/text-formatting-1
import (
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// PriceTable shows each product's price in whole US dollars.
func PriceTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewTextColumn(&p.Price).Money("USD").Numeric(0),
	)
}

//#endregion tables/text-column/text-formatting-1

// WholeUnitsTable shows the stock as whole units.
func WholeUnitsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		//#region tables/text-column/text-formatting-13
		table.NewTextColumn(&p.Stock).Numeric(0),
		//#endregion tables/text-column/text-formatting-13
	)
}

// DollarsTable shows the price as an amount in dollars.
func DollarsTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		//#region tables/text-column/text-formatting-14
		table.NewTextColumn(&p.Price).Money("USD"),
		//#endregion tables/text-column/text-formatting-14
	)
}

// DozensTable counts the stock in dozens.
func DozensTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		//#region tables/text-column/text-formatting-15
		table.NewTextColumn(&p.Stock).
			Numeric(1).
			DivideBy(12).
			Suffix(" dozen"),
		//#endregion tables/text-column/text-formatting-15
	)
}

// CompactStockTable shows the stock in the locale's short form.
func CompactStockTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		//#region tables/text-column/text-formatting-17
		table.NewTextColumn(&p.Stock).Numeric(0).Compact(),
		//#endregion tables/text-column/text-formatting-17
	)
}

// FilesTable lists the paths of each product's photos, one per line.
func FilesTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-18
		table.NewTextColumn(&p.Images).Label("Files").List(),
		//#endregion tables/text-column/text-formatting-18
	)
}

// BulletedFilesTable lists the paths as bullet points.
func BulletedFilesTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-19
		table.NewTextColumn(&p.Images).Label("Files").Bulleted(),
		//#endregion tables/text-column/text-formatting-19
	)
}

// FirstFilesTable shows the first two paths and how many more there are.
func FirstFilesTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-20
		table.NewTextColumn(&p.Images).
			Label("Files").
			List().
			LimitList(2),
		//#endregion tables/text-column/text-formatting-20
	)
}

// ExpandableFilesTable lets the user show the paths past the first two.
func ExpandableFilesTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-21
		table.NewTextColumn(&p.Images).
			List().
			LimitList(2).
			ExpandableLimitedList(),
		//#endregion tables/text-column/text-formatting-21
	)
}

// DescriptionTable shows the description from the rich editor, up to three
// lines of it.
func DescriptionTable(p *models.Product) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-24
		table.NewTextColumn(&p.Description).HTML().LineClamp(3),
		//#endregion tables/text-column/text-formatting-24
	)
}
