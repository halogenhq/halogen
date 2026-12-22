package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// SKUInfolist shows the stock code under a label that keeps its capitals.
func SKUInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entry-basics/2
		entries.NewTextEntry(&p.SKU).Label("SKU"),
		//#endregion infolists/entry-basics/2
	)
}

//#region infolists/entry-basics/4

// NameBesidePriceInfolist gives the name two of three columns and the price
// the third.
func NameBesidePriceInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpan(2),
		entries.NewTextEntry(&p.Price).Money("USD").ColumnSpan(1),
	).Columns(3)
}

//#endregion infolists/entry-basics/4

//#region infolists/entry-basics/5

// NameInSecondColumnInfolist leaves the first of three columns free, and
// starts the name in the second.
func NameInSecondColumnInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpan(1).ColumnStart(schema.NewResponsive(2)),
		entries.NewTextEntry(&p.SKU).Label("SKU").ColumnSpan(1),
	).Columns(3)
}

//#endregion infolists/entry-basics/5

//#region infolists/entry-basics/6

// NameFirstInfolist shows the name before the stock code, which it declares
// first.
func NameFirstInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.SKU).Label("SKU").ColumnSpan(1),
		entries.NewTextEntry(&p.Name).
			ColumnSpan(1).
			ColumnOrder(schema.NewResponsive(-1)),
	)
}

//#endregion infolists/entry-basics/6

//#region infolists/entry-basics/16

// ThreeColumnsInfolist fits the name, the stock code and the stock in three
// columns where the page is wide enough.
func ThreeColumnsInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ColumnSpan(1),
		entries.NewTextEntry(&p.SKU).Label("SKU").ColumnSpan(1),
		entries.NewTextEntry(&p.Stock).Numeric(0).ColumnSpan(1),
	).Columns(3)
}

//#endregion infolists/entry-basics/16

//#region infolists/entries/responsive

// ResponsiveInfolist puts the name beside the price once the container is 32rem wide.
func ResponsiveInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).ResponsiveColumnSpan(
			schema.NewResponsive(schema.NewColumnSpan(1)).From(schema.ContainerSizeLG, schema.NewColumnSpan(2)),
		),
		entries.NewTextEntry(&p.Price).Money("USD").ColumnSpan(1),
	).ResponsiveColumns(schema.NewResponsive(1).From(schema.ContainerSizeLG, 3))
}

//#endregion infolists/entries/responsive
