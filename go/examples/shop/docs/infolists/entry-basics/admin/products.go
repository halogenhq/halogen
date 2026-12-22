// Package admin holds the samples of docs/infolists/entries.md that a
// panel's package holds.
package admin

//#region infolists/entry-basics/1
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// ProductInfolist shows a product's name and price.
func ProductInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		entries.NewTextEntry(&p.Price).Money("USD"),
	)
}

//#endregion infolists/entry-basics/1
