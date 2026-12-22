package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// CustomerSinceTable shows the day each customer joined.
func CustomerSinceTable(c *models.Customer) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-2
		table.NewTextColumn(&c.CreatedAt).
			Label("Customer since").
			Date(),
		//#endregion tables/text-column/text-formatting-2
	)
}

// PhoneTable shows each customer's number with a link that calls it.
func PhoneTable(c *models.Customer) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-phone
		table.NewTextColumn(&c.Phone).Phone(schema.PhoneFormatInternational),
		//#endregion tables/text-column/text-formatting-phone
	)
}

// CountryNameTable shows the name of each customer's country.
func CountryNameTable(c *models.Customer) *table.Table {
	return table.New(
		//#region tables/text-column/text-formatting-country-name
		table.NewTextColumn(&c.Country).CountryName(),
		//#endregion tables/text-column/text-formatting-country-name
	)
}
