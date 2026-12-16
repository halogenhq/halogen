package admin

//#region actions/modals/4
import (
	"context"
	"slices"

	"go.laravel.com/db"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
	"shop/policies"
)

// AddPhotosInput is the paths of the photos that AddPhotos stores.
type AddPhotosInput struct {
	Photos []string `json:"photos"`
}

// AddPhotos adds up to eight photos to a product's gallery.
type AddPhotos struct{}

// Definition stores the photos under products on the public disk.
func (AddPhotos) Definition(d *action.Definition[models.Product, AddPhotosInput]) *action.Definition[models.Product, AddPhotosInput] {
	return d.Icon(schema.IconImagePlus).
		Schema(func(in *AddPhotosInput) []form.Component {
			return []form.Component{
				form.NewFileUpload(&in.Photos).
					Image().
					Disk("public").
					Directory("products").
					Required().
					MaxFiles(8),
			}
		})
}

// Authorize lets the team members who change the catalog add photos.
func (AddPhotos) Authorize(ctx context.Context, user *models.User, p *models.Product) error {
	return policies.UpdateProduct(p)(ctx, user)
}

// Handle appends the photos to the product's.
func (AddPhotos) Handle(ctx context.Context, p *models.Product, _ *models.User, input AddPhotosInput) (*action.Result, error) {
	var images []string
	if p.Images != nil {
		images = p.Images.V
	}
	images = slices.Concat(images, input.Photos)
	if err := model.Update(ctx, p, db.Values{"images": db.NewJSON(images)}); err != nil {
		return nil, err
	}

	return action.Success("Photos added."), nil
}

//#endregion actions/modals/4
