package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/docs/resources/file-library/models"
	"shop/docs/resources/file-library/policies"
)

//#region resources/file-library/assets

// Assets is the library, whose pictures many records may use.
func Assets() *halogen.Resource[models.Asset, models.User] {
	return panels.NewResource[models.Asset]().
		Policy(halogen.Policy[models.Asset, models.User]{
			ViewAny: policies.ViewAnyAssets,
			Create:  policies.CreateAsset,
			Update:  policies.UpdateAsset,
			Delete:  policies.DeleteAsset,
		}).
		NavigationLabel("Library").
		NavigationIcon(schema.IconImages).
		RecordTitleAttribute(func(a *models.Asset) *string { return &a.Title }).
		Form(func(a *models.Asset) *form.Form {
			return form.New(
				form.NewTextInput(&a.Title).Required().MaxLength(255),
				form.NewFileUpload(&a.File).Image().Disk("public").Directory("library").Required(),
				form.NewTreeSelect(&a.FolderID, &a.Folder, &a.Folder.Name, &a.Folder.ParentID).Label("Folder"),
			)
		}).
		Table(func(a *models.Asset) *table.Table {
			return table.New(
				table.NewImageColumn(&a.File).Label("Picture").Decorative().Disk("public"),
				table.NewTextColumn(&a.Title).Searchable().Sortable(),
				table.NewTextColumn(&a.Folder.Name).Label("Folder").Placeholder("No folder"),
			).Filters(
				table.NewRelationshipSelectFilter(&a.Folder, &a.Folder.Name).Label("Folder"),
			)
		})
}

//#endregion resources/file-library/assets
