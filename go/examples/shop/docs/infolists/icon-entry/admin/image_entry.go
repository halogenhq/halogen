package admin

import (
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

// StoredPhotosInfolist shows the photos that the public disk holds.
func StoredPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-5
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public"),
		//#endregion infolists/icon-entry/image-entry-5
	)
}

// CoverInfolist shows the first photo, which screen readers skip.
func CoverInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-4
		entries.NewImageEntry(&p.Images).
			Decorative().
			Disk("public").
			Limit(1),
		//#endregion infolists/icon-entry/image-entry-4
	)
}

// BucketPhotosInfolist shows public photos from a bucket.
func BucketPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/visibility
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("s3").
			Visibility(schema.FileVisibilityPublic),
		//#endregion infolists/image-entry/visibility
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

const noPhotoURL = "data:image/svg+xml,<svg xmlns='http://www.w3.org/2000/svg' width='168' height='128'><rect width='168' height='128' fill='silver'/><path d='M14 104 62 46 92 78 112 58 154 104Z' fill='gray'/></svg>"

// FallbackPhotoInfolist shows a stand-in for a product without photos.
func FallbackPhotoInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-7
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			DefaultURL(noPhotoURL),
		//#endregion infolists/icon-entry/image-entry-7
	)
}

// SmallPhotosInfolist shows the photos 64 pixels tall.
func SmallPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/size
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Size(64),
		//#endregion infolists/image-entry/size
	)
}

// WidePhotosInfolist crops each photo to 128 by 64 pixels.
func WidePhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/width
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Size(64).
			ImageWidth(128),
		//#endregion infolists/image-entry/width
	)
}

// SquarePhotosInfolist crops each photo to a square.
func SquarePhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/square
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Size(96).
			Square(),
		//#endregion infolists/image-entry/square
	)
}

// RoundPhotosInfolist crops each photo to a circle.
func RoundPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/circular
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Size(96).
			Circular(),
		//#endregion infolists/image-entry/circular
	)
}

// PhotosInfolist stacks two photos and counts the others.
func PhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/icon-entry/image-entry-1
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Size(96).
			Stacked().
			Limit(2),
		//#endregion infolists/icon-entry/image-entry-1
	)
}

// RingedPhotosInfolist stacks round photos, each set apart by a 3-pixel ring.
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

// WrappedPhotosInfolist lets the photos continue on another line.
func WrappedPhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/wrap
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Wrap(),
		//#endregion infolists/image-entry/wrap
	)
}

// OpenablePhotosInfolist opens each photo over the page.
func OpenablePhotosInfolist(p *models.Product) *entries.Infolist {
	return entries.New(
		//#region infolists/image-entry/openable
		entries.NewImageEntry(&p.Images).
			Alt("Photo of the product").
			Disk("public").
			Openable(),
		//#endregion infolists/image-entry/openable
	)
}
