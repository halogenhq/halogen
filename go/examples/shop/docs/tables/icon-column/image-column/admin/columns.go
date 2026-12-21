package admin

import (
	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

//#region tables/icon-column/image-column-3

// DescribedPhotos describes each of the product's photos.
func DescribedPhotos(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public")
}

//#endregion tables/icon-column/image-column-3

//#region tables/icon-column/image-column-4

// CoverPhoto shows the product's cover beside its name, which describes it.
func CoverPhoto(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Decorative().
		Disk("public").
		Limit(1)
}

//#endregion tables/icon-column/image-column-4

//#region tables/icon-column/image-column-5

// StoredPhotos reads the photos from the public disk.
func StoredPhotos(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public")
}

//#endregion tables/icon-column/image-column-5

//#region tables/icon-column/image-column-6

// BucketPhotos reads the photos from a bucket at their public URLs.
func BucketPhotos(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("s3").
		Visibility(schema.FileVisibilityPublic)
}

//#endregion tables/icon-column/image-column-6

//#region tables/icon-column/image-column-7

// PhotosOrPlaceholder shows a placeholder for a product without photos.
func PhotosOrPlaceholder(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public").
		DefaultURL("/images/no-photo.svg")
}

//#endregion tables/icon-column/image-column-7

//#region tables/icon-column/image-column-8

// SmallCover shows the product's cover in a 32-pixel square.
func SmallCover(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Decorative().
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
