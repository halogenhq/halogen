package admin

import (
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"

	shop "shop/models"
)

func searchColumns() *action.AttachAction {
	//#region resources/managing-relationships/search-columns
	attach := action.NewAttachAction().Preload().
		SearchColumns(func(p *shop.Product) []any { return []any{&p.SKU, &p.Name} })
	//#endregion resources/managing-relationships/search-columns

	return attach
}

func activeProducts() *action.AttachAction {
	//#region resources/managing-relationships/query
	attach := action.NewAttachAction().
		Scope(func(products *model.Builder[shop.Product]) *model.Builder[shop.Product] {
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
