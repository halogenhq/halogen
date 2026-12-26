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
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewTextColumn(&p.Stock).Numeric(0),
			)
		}).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewDetachAction()).
		ToolbarActions(action.NewDetachBulkAction())
}

//#endregion resources/relation-managers/5

// DeliveriesManager keeps what the shop knows about each delivery beside the
// product.
func DeliveriesManager() *halogen.RelationManager[models.Supplier, models.Product, models.User] {
	return panels.NewRelationManager(func(s *models.Supplier) *[]models.Product { return &s.Products }).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		//#region resources/managing-relationships/join-row
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Searchable(),
				table.NewJoinRowIconColumn(func(s *models.Supply) *bool { return &s.Preferred }).Boolean(),
				table.NewJoinRowTextColumn(func(s *models.Supply) **int32 { return &s.LeadTimeDays }).Suffix(" days"),
			)
		}).
		JoinRowForm(func(s *models.Supply) *form.Form {
			return form.New(
				form.NewToggle(&s.Preferred),
				form.NewTextInput(&s.LeadTimeDays).MinValue(0).Suffix("days"),
			)
		}).
		HeaderActions(action.NewAttachAction()).
		Form(func(p *models.Product) *form.Form {
			return form.New(form.NewTextInput(&p.Name).Required().MaxLength(255))
		}).
		RecordActions(action.NewEditAction(), action.NewDetachAction())
	//#endregion resources/managing-relationships/join-row
}

// ManualsManager takes the manual of a supplier's product beside its name.
func ManualsManager() *halogen.RelationManager[models.Supplier, models.Product, models.User] {
	return panels.NewRelationManager(func(s *models.Supplier) *[]models.Product { return &s.Products }).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name).Searchable())
		}).
		HeaderActions(action.NewAttachAction()).
		RecordActions(action.NewEditAction()).
		//#region resources/managing-relationships/files
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewTextInput(&p.Name).Required().MaxLength(255),
				form.NewFileUpload(&p.Manual).
					Disk("public").
					Directory("manuals").
					AcceptedFileTypes("application/pdf"),
			)
		})
	//#endregion resources/managing-relationships/files
}

// Suppliers lists the suppliers, each with the products that manager shows.
func Suppliers(manager halogen.RelationManagerItem) *Resource[models.Supplier] {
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
		RelationManagers(manager)
}
