package admin

//#region tables/image-column/related
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StudioTable lists the products with the first photos that the studio keeps
// of each.
func StudioTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedImageColumn("studio_photos", StudioPhotos{}).Square().Limit(3),
	)
}

// StudioPhotos are the photos that the studio keeps of each product.
type StudioPhotos struct{}

// Load asks the studio for the photos of products, in one request, and
// returns them in the products' order.
func (StudioPhotos) Load(ctx context.Context, products []*models.Product) ([][]schema.NamedImage, error) {
	slugs := make([]string, len(products))
	for i, product := range products {
		slugs[i] = product.Slug
	}
	answer, err := httpclient.JSON(slugs).PostJSON[map[string][]schema.NamedImage](ctx, "https://api.studio.example/photos")
	if err != nil {
		return nil, err
	}
	photos := make([][]schema.NamedImage, len(products))
	for i, slug := range slugs {
		photos[i] = answer[slug]
	}

	return photos, nil
}

//#endregion tables/image-column/related
