package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region infolists/text-entry/1

// NameInfolist shows a customer's name.
func NameInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Name))
}

//#endregion infolists/text-entry/1

//#region infolists/text-entry/phone

// PhoneInfolist shows a customer's number with a link that calls it.
func PhoneInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Phone).Phone(schema.PhoneFormatInternational))
}

//#endregion infolists/text-entry/phone

//#region infolists/text-entry/country-name

// CountryNameInfolist shows the name of the customer's country.
func CountryNameInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Country).CountryName())
}

//#endregion infolists/text-entry/country-name

//#region infolists/text-entry/avatar

// PersonInfolist shows the customer's initials before the name.
func PersonInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(entries.NewTextEntry(&c.Name).Avatar())
}

//#endregion infolists/text-entry/avatar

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

// ShortTagsInfolist shows two tags and counts the others.
func ShortTagsInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/limit-list
		entries.NewTextEntry(&c.Tags).LimitList(2),
		//#endregion infolists/text-entry/limit-list
	)
}

// OrderNumbersInfolist shows the first five of the customer's order
// numbers, and the rest on request.
func OrderNumbersInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/text-entry/29
		entries.NewRelationshipTextEntry(&c.Orders, func(o *models.Order) *string { return &o.Number }).
			Label("Orders").
			Badge().
			Prefix("#").
			LimitList(5).
			ExpandableLimitedList(),
		//#endregion infolists/text-entry/29
	)
}
