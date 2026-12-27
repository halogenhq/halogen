package admin

import (
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Orders is the customers' orders, whose group shows the five closest
// matches, after the groups that keep the default order.
func Orders() *Resource[models.Order] {
	return panels.NewResource[models.Order]().
		Policy(Policy[models.Order]{
			ViewAny: policies.ViewAnyOrders,
			Create:  policies.CreateOrder,
			Update:  policies.UpdateOrder,
			Delete:  policies.DeleteOrder,
		}).
		RecordTitleAttribute(func(o *models.Order) *string { return &o.Number }).
		GloballySearchableAttributes(func(o *models.Order) []any {
			return []any{
				&o.Number,
				&o.Customer.Name,
			}
		}).
		//#region resources/global-search/7
		GlobalSearchResultsLimit(5).
		GlobalSearchSort(1).
		//#endregion resources/global-search/7
		//#region resources/global-search/ranking
		RankGlobalSearchResults().
		//#endregion resources/global-search/ranking
		Form(func(o *models.Order) *form.Form {
			return form.New(form.NewTextInput(&o.Number).Required().MaxLength(20))
		}).
		Table(func(o *models.Order) *table.Table {
			return table.New(table.NewTextColumn(&o.Number).Searchable())
		})
}

// Products is the catalog, which the palette searches by the whole phrase.
func Products() *Resource[models.Product] {
	return panels.NewResource[models.Product]().
		Policy(Policy[models.Product]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/global-search/whole-phrase
		GloballySearchableAttributes(func(p *models.Product) []any { return []any{&p.Name, &p.SKU} }).
		WithoutSplitGlobalSearchTerms().
		//#endregion resources/global-search/whole-phrase
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		})
}
