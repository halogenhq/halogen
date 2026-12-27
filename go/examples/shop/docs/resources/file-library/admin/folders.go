package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/docs/resources/file-library/models"
	"shop/docs/resources/file-library/policies"
)

//#region resources/file-library/folders

// Folders is the library's folders, which the list creates and edits in its
// modal.
func Folders() *halogen.Resource[models.Folder, models.User] {
	return panels.NewResource[models.Folder]().
		Simple().
		Policy(halogen.Policy[models.Folder, models.User]{
			ViewAny: policies.ViewAnyFolders,
			Create:  policies.CreateFolder,
			Update:  policies.UpdateFolder,
			Delete:  policies.DeleteFolder,
		}).
		NavigationIcon(schema.IconFolderTree).
		RecordTitleAttribute(func(f *models.Folder) *string { return &f.Name }).
		Form(func(f *models.Folder) *form.Form {
			return form.New(
				form.NewTextInput(&f.Name).Required().MaxLength(255),
				form.NewTreeSelect(&f.ParentID, &f.Parent, &f.Parent.Name, &f.Parent.ParentID).
					Label("Inside").
					IgnoreRecord(),
			)
		}).
		Table(func(f *models.Folder) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Name).Searchable().Sortable(),
				table.NewTextColumn(&f.Parent.Name).Label("Inside").Placeholder("Top level"),
			)
		})
}

//#endregion resources/file-library/folders
