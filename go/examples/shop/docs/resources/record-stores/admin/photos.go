// Package admin holds the resource of the page "Custom Data Sources"
// (docs/resources/custom-data-sources.md).
package admin

//#region resources/record-stores/2
import (
	"context"

	"go.laravel.com/auth"
	"go.laravel.com/model"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/docs/resources/record-stores/stores"
	"shop/models"
	"shop/policies"
)

// Photos lists the photos that the product form uploads, which arrive and
// change through that form, largest first.
func Photos() *halogen.StoreResource[stores.ProductPhoto, models.User] {
	return halogen.NewStoreResource(stores.ProductPhotos{}, func(p *stores.ProductPhoto) *string { return &p.Name }).
		Slug("photos").
		ModelLabel("photo").
		PluralModelLabel("photos").
		NavigationLabel("Photos").
		NavigationIcon(schema.IconImages).
		NavigationGroup("Catalog").
		NavigationSort(3).
		RecordTitleAttribute(func(p *stores.ProductPhoto) *string { return &p.Name }).
		WithoutCreatePage().
		WithoutEditPage().
		WithoutViewPage().
		Policy(halogen.Policy[stores.ProductPhoto, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Delete:  DeletePhoto,
		}).
		Table(func(p *stores.ProductPhoto) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name).Label("File name").Sortable().Searchable(),
				table.NewTextColumn(&p.Size).Numeric(0).Suffix(" bytes").Sortable(),
			).
				DefaultSort(&p.Size, table.SortDirectionDesc).
				Paginated(25, 50)
		}).
		ToolbarActions(action.NewDeleteBulkAction())
}

// DeletePhoto lets an admin delete a photo that no product shows.
func DeletePhoto(photo *stores.ProductPhoto) auth.Ability[models.User] {
	return func(ctx context.Context, user *models.User) error {
		if user.Role != models.RoleAdmin {
			return auth.Deny("Only an admin deletes a photo.")
		}
		shown, err := model.Query[models.Product]().
			WhereJSONContains("images", "products/"+photo.Name).
			Exists(ctx)
		if err != nil {
			return err
		}
		if shown {
			return auth.Deny("A product shows this photo: remove it from the product first.")
		}

		return nil
	}
}

//#endregion resources/record-stores/2
