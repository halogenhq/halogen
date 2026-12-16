// Package admin holds the samples of the Go edition's page "Entry basics"
// (docs/go/infolists/entry-basics.md) that a panel's package holds.
package admin

//#region infolists/entry-basics/1
import (
	"context"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// ProductInfolist shows a product's name as the page's heading, its store
// page with a preview beside it, its price and stock, and what it costs the
// shop, which only the admins receive.
func ProductInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name).
			HiddenLabel().
			ColumnSpanFull(),
		entries.NewTextEntry(&p.Slug).
			Label("Store page").
			ColumnSpan(1).
			URLFunc(func(p *models.Product) string {
				return "https://shop.example.com/products/" + p.Slug
			}).
			OpenURLInNewTab().
			SuffixURLAction(action.NewURLAction[models.Product]("Preview").
				Icon(schema.IconExternalLink).
				URLFunc(func(_ context.Context, p *models.Product) (string, error) {
					return "https://shop.example.com/products/" + p.Slug + "?preview=1", nil
				}).
				OpenURLInNewTab()),
		entries.NewTextEntry(&p.Price).
			Money("USD").
			InlineLabel().
			ColumnSpan(1),
		entries.NewTextEntry(&p.Cost).
			Money("USD").
			InlineLabel().
			Placeholder("Not set").
			HelperText("What the supplier charges for one.").
			VisibleFor(policies.ViewProductCost).
			ColumnSpan(1),
		entries.NewTextEntry(&p.Stock).
			Numeric(0).
			ColumnSpan(1).
			Alignment(schema.AlignmentEnd).
			Tooltip("Units on the warehouse's shelf"),
	).Columns(2)
}

//#endregion infolists/entry-basics/1
