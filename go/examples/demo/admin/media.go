package admin

import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/api"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"demo/admin/newsroom"
	"demo/models"
	"demo/policies"
	"demo/stores"
)

// Media is the Media library: the images that writers attach to their
// articles, which MediaStore reads from the rich editor's folder, with no
// table. Editors find the newest uploads first and the largest by size,
// rename an image for what it shows, which its articles follow, and delete
// the ones that no article shows. The store creates nothing, since images
// arrive through the editor, and an image has nothing to show on a page of
// its own beyond its row.
func Media() *halogen.StoreResource[stores.MediaFile, models.User] {
	return halogen.NewStoreResource(stores.MediaStore{}, func(f *stores.MediaFile) *string { return &f.Name }).
		Slug("media").
		ModelLabel(newsroom.Words.Label("media.model")).
		PluralModelLabel(newsroom.Words.Label("media.plural")).
		NavigationLabel(newsroom.Words.Label("media.navigation")).
		NavigationIcon(schema.IconImages).
		NavigationGroup(deskNewsroom).
		NavigationSort(3).
		RecordTitleAttribute(func(f *stores.MediaFile) *string { return &f.Name }).
		// The newsletter's layout script, on an editor's personal access
		// token, asks for each image that it places by name, since an editor
		// may have renamed or deleted it.
		API(func(*stores.MediaFile) *api.Access { return api.NewReadAccess() }).
		Policy(policies.Media()).
		WithoutCreatePage().
		WithoutViewPage().
		Form(func(f *stores.MediaFile) *form.Form {
			return form.New(form.NewTextInput(&f.Name).
				Label(newsroom.Words.Label("media.file_name")).
				HelperText(newsroom.Words.Label("media.file_name_help")).
				Required().
				MaxLength(255))
		}).
		Table(func(f *stores.MediaFile) *table.Table {
			return table.New(
				table.NewTextColumn(&f.Name).Label(newsroom.Words.Label("media.file_name")).Searchable().Sortable(),
				// In kilobytes of 1,000 bytes, as a photo is weighed for the web.
				// An editor clearing the library reads what the files that her
				// search finds weigh together.
				table.NewTextColumn(&f.Size).DivideBy(1000).Numeric(1).Suffix(" kB").Sortable().Summarize(table.NewSum()),
				table.NewTextColumn(&f.ModifiedAt).Label(newsroom.Words.Label("media.uploaded")).Since().Sortable(),
			).DefaultSort(&f.ModifiedAt, table.SortDirectionDesc).Paginated(25, 50)
		})
}
