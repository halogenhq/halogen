package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

//#region infolists/text-entry/country-name

// CountryNameInfolist shows the name of the customer's country.
func CountryNameInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Country).CountryName())
}

//#endregion infolists/text-entry/country-name

//#region infolists/text-entry/27

// TagLinesInfolist puts each of the customer's tags on a line.
func TagLinesInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Tags).List())
}

//#endregion infolists/text-entry/27

//#region infolists/text-entry/28

// TagBulletsInfolist shows the customer's tags as bullet points.
func TagBulletsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Tags).Bulleted())
}

//#endregion infolists/text-entry/28

// OrderNumbersInfolist shows the first five of the customer's order
// numbers, and the rest on request.
func OrderNumbersInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/29
		entries.NewRelationshipTextEntry(&c.Orders, "number").
			Label("Orders").
			Badge().
			Prefix("#").
			LimitList(5).
			ExpandableLimitedList(),
		//#endregion infolists/text-entry/29
	)
}
