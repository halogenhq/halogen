package admin

import (
	"context"

	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/models"
)

func searchColumns() *action.AttachAction {
	//#region resources/managing-relationships/search-columns
	attach := action.NewAttachAction().Preload().SearchColumns("sku", "name")
	//#endregion resources/managing-relationships/search-columns

	return attach
}

func activeProducts() *action.AttachAction {
	//#region resources/managing-relationships/query
	attach := action.NewAttachAction().
		QueryFunc(func(_ context.Context, products *model.Builder[shop.Product], _ *shop.User) *model.Builder[shop.Product] {
			return products.WhereEq("status", shop.ProductStatusActive)
		})
	//#endregion resources/managing-relationships/query

	return attach
}

func fromTable() *action.AttachAction {
	//#region resources/relation-managers/6
	attach := action.NewAttachAction().PickFromTable().ModalWidth(schema.Width4XL)
	//#endregion resources/relation-managers/6

	return attach
}

func repeatDeliveries() *action.AttachAction {
	//#region resources/managing-relationships/duplicates
	attach := action.NewAttachAction().AllowDuplicates()
	//#endregion resources/managing-relationships/duplicates

	return attach
}
