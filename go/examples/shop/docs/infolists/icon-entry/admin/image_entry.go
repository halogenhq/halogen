package admin

//#region infolists/icon-entry/image-entry-1
import (
	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// PhotosInfolist shows up to four of a product's photos from the public
// disk, stacked and 96 pixels high.
func PhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Stacked().
			Limit(4).
			Size(96).
			Placeholder("No photos").
			ColumnSpanFull(),
	)
}

//#endregion infolists/icon-entry/image-entry-1

// CoverInfolist shows a product's first photo beside its name, which says
// what it shows.
func CoverInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		entries.NewTextEntry(&p.Name),
		//#region infolists/icon-entry/image-entry-4
		entries.NewImageEntry(&p.Images).
			Decorative().
			Disk("public").
			Limit(1),
		//#endregion infolists/icon-entry/image-entry-4
	)
}

// StoredPhotosInfolist reads a product's photos from the disk that its
// upload field stores them on.
func StoredPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-5
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public"),
		//#endregion infolists/icon-entry/image-entry-5
	)
}

// CheckedPhotosInfolist leaves the photos missing from the disk out.
func CheckedPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-6
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			CheckFileExistence(),
		//#endregion infolists/icon-entry/image-entry-6
	)
}

// FallbackPhotoInfolist shows a stand-in for a product without photos.
func FallbackPhotoInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-7
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			DefaultURL("/images/no-photo.svg"),
		//#endregion infolists/icon-entry/image-entry-7
	)
}

// RingedPhotosInfolist stacks round photos, each set apart by a 3-pixel
// ring.
func RingedPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-8
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Circular().
			Stacked().
			Ring(3).
			Overlap(12),
		//#endregion infolists/icon-entry/image-entry-8
	)
}
