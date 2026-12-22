package admin

import (
	"context"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/widgets"

	shop "shop/admin"
	shopwidgets "shop/admin/widgets"
	"shop/models"
)

// PlacedSettingsPage is Shop's settings page at a path of its own.
func PlacedSettingsPage() *halogen.Page[shop.StoreSettings, models.User] {
	return shop.SettingsPage().
		//#region panels/pages/page-options
		Slug("store").
		MaxContentWidth(schema.Width3XL).
		NavigationLabel("Store").
		NavigationIcon(schema.IconStore).
		NavigationGroup("Catalog").
		NavigationSort(9).
		WithoutActivityLog()
	//#endregion panels/pages/page-options
}

// SummedSettingsPage is Shop's settings page between two widgets.
func SummedSettingsPage() *halogen.Page[shop.StoreSettings, models.User] {
	return shop.SettingsPage().
		//#region panels/pages/widgets
		HeaderWidgets(widgets.New(shopwidgets.ShopOverview{})).
		FooterWidgets(widgets.New(shopwidgets.OrdersByStatus{}))
	//#endregion panels/pages/widgets
}

// RedirectingArrivalPage is the page that receives stock, which leads to the
// products.
func RedirectingArrivalPage() *halogen.Page[Arrival, models.User] {
	products := shop.Products()

	return ReceiveStockPage().
		//#region panels/pages/redirect
		RedirectFunc(func(ctx context.Context, _ *models.User, _ Arrival) (string, error) {
			return products.IndexURL(ctx)
		})
	//#endregion panels/pages/redirect
}
