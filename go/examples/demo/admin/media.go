package admin

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/table"

	"demo/models"
	"demo/stores"
)

// Media lets the editors and board browse the images attached to articles.
func Media() *halogen.SourceResource[stores.MediaFile, models.User] {
	images := halogen.NewSourceTable(stores.MediaStore{}, func(f *stores.MediaFile) *string { return &f.Name }, func(f *stores.MediaFile) *table.Table {
		return table.New(
			table.NewTextColumn(&f.Name).Label("File name").Searchable().Sortable(),
			table.NewTextColumn(&f.Size).Numeric(0).Suffix(" bytes").Sortable(),
			table.NewTextColumn(&f.ModifiedAt).Label("Uploaded").Since().Sortable(),
		).DefaultSort(&f.ModifiedAt, table.SortDirectionDesc).Paginated(25, 50)
	})
	labels := halogen.Labels{Slug: "media", ModelLabel: "image", PluralModelLabel: "images", NavigationLabel: "Media"}
	return halogen.NewSourceResource(labels, viewMedia, images).NavigationIcon("images").NavigationGroup(deskNewsroom).NavigationSort(3)
}

func viewMedia() auth.Ability[models.User] {
	return func(_ context.Context, u *models.User) error {
		if u.Role.CanEdit() || u.Role == models.RoleViewer {
			return nil
		}
		return auth.Deny("The editors keep the articles' images.")
	}
}
