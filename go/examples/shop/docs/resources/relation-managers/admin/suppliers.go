package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/docs/resources/relation-managers/models"
	"shop/docs/resources/relation-managers/policies"
)

//#region resources/relation-managers/5

// ProductsManager links a supplier to the products it sells.
func ProductsManager() *halogen.RelationManager[models.Supplier, models.Product, models.User] {
	return panels.NewRelationManager(func(s *models.Supplier) *[]models.Product { return &s.Products }).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Description(&p.SKU).Searchable(),
				table.NewTextColumn(&p.Stock).Numeric(0),
				table.NewJoinRowIconColumn(func(s *models.Supply) *bool { return &s.Preferred }).Boolean(),
				table.NewJoinRowTextColumn(func(s *models.Supply) **int32 { return &s.LeadTimeDays }).Suffix(" days"),
			)
		}).
		JoinRowForm(func(s *models.Supply) *form.Form {
			return form.New(
				form.NewToggle(&s.Preferred),
				form.NewTextInput(&s.LeadTimeDays).Integer().MinValue(0).Suffix("days"),
			)
		}).
		// The team knows a product by its SKU as often as by its name.
		HeaderActions(action.NewAttachAction().Preload().SearchColumns("sku", "name")).
		RecordActions(action.NewDetachAction()).
		ToolbarActions(action.NewDetachBulkAction())
}

// Suppliers lists the suppliers, each with its products.
func Suppliers() *Resource[models.Supplier] {
	return panels.NewResource[models.Supplier]().
		Policy(Policy[models.Supplier]{
			ViewAny: policies.ViewAnySuppliers,
			Create:  policies.CreateSupplier,
			Update:  policies.UpdateSupplier,
			Delete:  policies.DeleteSupplier,
		}).
		RecordTitleAttribute(func(s *models.Supplier) *string { return &s.Name }).
		Form(func(s *models.Supplier) *form.Form {
			return form.New(form.NewTextInput(&s.Name).Required().MaxLength(255))
		}).
		Table(func(s *models.Supplier) *table.Table {
			return table.New(table.NewTextColumn(&s.Name).Searchable())
		}).
		RelationManagers(ProductsManager())
}

//#endregion resources/relation-managers/5

//#region resources/relation-managers/6

// ProductsFromTable gives the picker of Attach the product resource's table.
func ProductsFromTable() *halogen.RelationManager[models.Supplier, models.Product, models.User] {
	return ProductsManager().HeaderActions(action.NewAttachAction().PickFromTable())
}

//#endregion resources/relation-managers/6
