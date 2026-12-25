package admin

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StorePageInfolist opens the store page in another tab.
func StorePageInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/new-tab
		entries.NewTextEntry(&p.Slug).
			Label("Store page").
			URLFunc(func(_ context.Context, p *models.Product) (string, error) {
				return "https://shop.example.com/products/" + p.Slug, nil
			}).
			OpenURLInNewTab(),
		//#endregion infolists/entries/new-tab
	)
}

// PreviewInfolist offers a preview beside the name.
func PreviewInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/suffix-url-action
		entries.NewTextEntry(&p.Name).
			SuffixURLAction(action.NewURLAction[models.Product]("Preview").
				Icon(schema.IconExternalLink).
				URLFunc(func(_ context.Context, p *models.Product) (string, error) {
					return "https://shop.example.com/products/" + p.Slug + "?preview=1", nil
				}).
				OpenURLInNewTab()),
		//#endregion infolists/entries/suffix-url-action
	)
}

// CustomerSectionInfolist links the section to its customer.
func CustomerSectionInfolist(o *models.Order) *entries.Infolist {
	return entries.New(
		//#region infolists/entries/header-url-action
		form.NewSection("Customer").
			HeaderActions(entries.HeaderURLAction(
				action.NewURLAction[models.Order]("Open customer").
					URLFunc(func(_ context.Context, o *models.Order) (string, error) {
						return fmt.Sprintf("/admin/customers/%d/edit", o.CustomerID), nil
					}),
			)).
			Schema(entries.NewTextEntry(&o.ShippingCountry).Label("Ships to")),
		//#endregion infolists/entries/header-url-action
	)
}
