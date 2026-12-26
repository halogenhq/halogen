package admin

import (
	"context"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// EmailInfolist links a customer's email address to a new message.
func EmailInfolist(c *models.Customer) *entries.Infolist {
	return entries.New(
		//#region infolists/entry-basics/7
		entries.NewTextEntry(&c.Email).
			URLFunc(func(_ context.Context, c *models.Customer) (string, error) { return "mailto:" + c.Email, nil }),
		//#endregion infolists/entry-basics/7
	)
}
