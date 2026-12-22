package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/relationship-columns/peek

// PeekedCustomerTable opens a card of each order's customer beside their name.
func PeekedCustomerTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewRelationshipTextColumn(&o.Customer, "name").
			Label("Customer").
			Peek(),
	)
}

//#endregion tables/relationship-columns/peek

//#region tables/relationship-columns/peek-with

// ContactCardTable shows on the card how to reach the customer.
func ContactCardTable(o *models.Order) *table.Table {
	return table.New(
		table.NewTextColumn(&o.Number),
		table.NewRelationshipTextColumn(&o.Customer, "name").
			Label("Customer").
			PeekFunc(func(c *models.Customer) *entries.Peek {
				return entries.NewPeek(&c.Email, &c.Phone, &c.Country)
			}),
	)
}

//#endregion tables/relationship-columns/peek-with
