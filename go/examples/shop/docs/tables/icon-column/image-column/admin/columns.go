package admin

import (
	"context"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/icon-column/image-column-4

// CoverPhoto shows the product's cover beside its name, which describes it.
func CoverPhoto(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Decorative().
		Disk("public").
		Limit(1)
}

//#endregion tables/icon-column/image-column-4

//#region tables/icon-column/image-column-6

// BucketPhotos reads the photos from a bucket at their public URLs.
func BucketPhotos(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("s3").
		Visibility(schema.FileVisibilityPublic)
}

//#endregion tables/icon-column/image-column-6

const placeholderURL = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='48' height='40'><rect width='48' height='40' fill='silver'/><path d='M4 32 18 14 26 24 32 18 44 32Z' fill='gray'/></svg>"

//#region tables/icon-column/image-column-7

// PhotosOrPlaceholder shows a placeholder for a product without photos.
func PhotosOrPlaceholder(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public").
		DefaultURL(placeholderURL)
}

//#endregion tables/icon-column/image-column-7

//#region tables/icon-column/image-column-8

// SmallCover shows the product's cover in a 32-pixel square.
func SmallCover(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public").
		ImageSize(32).
		Limit(1)
}

//#endregion tables/icon-column/image-column-8

//#region tables/icon-column/image-column-9

// RoundStack overlaps round photos, set apart by a wider ring.
func RoundStack(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public").
		Circular().
		Stacked().
		Overlap(12).
		Ring(3)
}

//#endregion tables/icon-column/image-column-9

// Thumbnails crops photos to a landscape rectangle.
func Thumbnails(p *models.Product) *table.Table {
	return table.New(
		//#region tables/image-column/dimensions
		table.NewImageColumn(&p.Images).Alt("Product photo").
			Disk("public").
			ImageHeight(48).ImageWidth(72),
	//#endregion tables/image-column/dimensions
	)
}

// WrappedPhotos lets a narrow column use several lines.
func WrappedPhotos(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		//#region tables/image-column/wrap
		table.NewImageColumn(&p.Images).Alt("Product photo").
			Disk("public").
			Square().Width("8rem").Wrap(),
	//#endregion tables/image-column/wrap
	)
}

// ProductCards puts a photo beside the product name.
func ProductCards(p *models.Product) *table.Table {
	return table.New(
		//#region tables/image-column/card
		table.NewImageColumn(&p.Images).Alt("Product photo").
			Disk("public").
			CardImage(),
		table.NewTextColumn(&p.Name).CardTitle(),
	//#endregion tables/image-column/card
	)
}

// OpenablePhotos opens each photo over the list.
func OpenablePhotos(p *models.Product) *table.Table {
	return table.New(
		//#region tables/image-column/openable
		table.NewImageColumn(&p.Images).Alt("Product photo").
			Disk("public").
			Openable(),
	//#endregion tables/image-column/openable
	)
}

// LinkedPhotos links each photo to the product's page in the store.
func LinkedPhotos(p *models.Product) *table.Table {
	return table.New(
		//#region tables/image-column/url
		table.NewImageColumn(&p.Images).Alt("Product photo").
			Disk("public").
			URLFunc(func(_ context.Context, product *models.Product) (string, error) {
				return "https://shop.example/products/" + product.Slug, nil
			}).
			OpenURLInNewTab(),
	//#endregion tables/image-column/url
	)
}
