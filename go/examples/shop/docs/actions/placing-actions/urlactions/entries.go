package admin

import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// EmailEntry reads the customer's address with a link that writes to them.
func EmailEntry(c *models.Customer) *entries.TextEntry {
	//#region actions/placing-actions/url-actions-2
	return entries.NewTextEntry(&c.Email).SuffixURLAction(Email())
	//#endregion actions/placing-actions/url-actions-2
}
