package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/column-basics/3

// TotalTable says in its header what an order's total covers.
func TotalTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewTextColumn(&o.Total).
			Money("USD").
			HeaderTooltip("Shipping included"),
	)
}

//#endregion tables/column-basics/3

//#region tables/column-basics/5

// PlacedTable sorts the orders by when they were placed.
func PlacedTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.PlacedAt).DateTime().Sortable())
}

//#endregion tables/column-basics/5

//#region tables/column-basics/13

// TopTable keeps the placement time at the top of a tall row.
func TopTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Notes).Wrap().Width("16rem"),
		table.NewTextColumn(&o.PlacedAt).
			DateTime().
			VerticalAlignment(schema.VerticalAlignmentStart),
	)
}

//#endregion tables/column-basics/13

//#region tables/column-basics/14

// NumberTable gives the order numbers a width of their own.
func NumberTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Notes).Wrap(), table.NewTextColumn(&o.Number).Width("8rem"))
}

//#endregion tables/column-basics/14

//#region tables/column-basics/15

// NotesTable gives the notes the width that the other columns leave.
func NotesTable(o *models.Order) *table.Table {
	return table.New(table.NewTextColumn(&o.Number), table.NewTextColumn(&o.Notes).LineClamp(2).Grow())
}

//#endregion tables/column-basics/15

//#region tables/column-basics/16

// WaitingFirst sorts the orders that haven't shipped above the others.
func WaitingFirst(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.ShippedAt).
			DateTime().
			Sortable().
			SortNulls(table.NullsFirst),
	)
}

//#endregion tables/column-basics/16

//#region tables/column-basics/17

// CardTable heads each order's card with its number.
func CardTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number).CardTitle(),
		table.NewTextColumn(&o.ShippingCountry).CardDescription(),
		table.NewTextColumn(&o.Status).Badge().CardBadge(),
		table.NewTextColumn(&o.Total).Money("USD").CardMeta(),
	)
}

//#endregion tables/column-basics/17

//#region tables/column-basics/19

// CustomerTable links each order's customer to their own page.
func CustomerTable(o *models.Order) *table.Table {
	return table.New(
		table.NewRelationshipTextColumn(&o.Customer, "name").
			Label("Customer").
			URLToRelated().OpenURLInNewTab(),
	)
}

//#endregion tables/column-basics/19

//#region tables/column-basics/peek

// CustomerCardTable opens a card of each order's customer beside their name.
func CustomerCardTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewRelationshipTextColumn(&o.Customer, "name").
			Label("Customer").
			PeekFunc(func(c *models.Customer) *entries.Peek {
				return entries.NewPeek(&c.Email, &c.Phone, &c.Country)
			}),
	)
}

//#endregion tables/column-basics/peek
