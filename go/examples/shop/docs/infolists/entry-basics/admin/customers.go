package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// EmailInfolist links a customer's email address to a new message.
func EmailInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/entry-basics/7
		entries.NewTextEntry(&c.Email).
			URLFunc(func(c *models.Customer) string { return "mailto:" + c.Email }),
		//#endregion infolists/entry-basics/7
	)
}
