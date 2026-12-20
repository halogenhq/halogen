package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/file-upload/3

// PublicPhotos uploads the photos to a bucket.
func PublicPhotos(p *models.Product) *form.FileUpload {
	// The bucket serves the photos to the store, so the previews need no signature.
	return form.NewFileUpload(&p.Images).
		Image().
		Disk("s3").
		Directory("products").
		Visibility(schema.FileVisibilityPublic)
}

//#endregion forms/file-upload/3

//#region forms/file-upload/4

// Banner uploads a shelf's banner.
func Banner(c *models.Category) *form.FileUpload {
	// A shelf's banner fills the store's 16:9 header, 1,200 pixels wide or more.
	return form.NewFileUpload(&c.Image).
		Label("Banner").
		Disk("public").
		Directory("categories").
		ImageEditor().
		ImageAspectRatio(form.AspectRatio{Width: 16, Height: 9}).
		ImageDimensions(form.ImageDimensions{MinWidth: 1200}).
		AutomaticallyResizeToWidth(2400)
}

//#endregion forms/file-upload/4

//#region forms/file-upload/5

// AppendedPhotos uploads the photos two at a time.
func AppendedPhotos(p *models.Product) *form.FileUpload {
	// New photos join the end, after the cover.
	return form.NewFileUpload(&p.Images).
		Image().
		ReorderableWithButtons().
		AppendFiles().
		MaxParallelUploads(2)
}

//#endregion forms/file-upload/5

//#region forms/file-upload/6

// NamedManual stores the manual under the name it was uploaded with.
func NamedManual(p *models.Product) *form.FileUpload {
	// "Aria Headphones Manual.PDF" is stored as ".../aria-headphones-manual.pdf".
	return form.NewFileUpload(&p.Manual).
		FileNameFunc(func(name string) string {
			return strings.ReplaceAll(strings.ToLower(name), " ", "-")
		})
}

//#endregion forms/file-upload/6

//#region forms/file-upload/8

// KeptManual outlives its product: the confirmation emails of past orders
// link to it.
func KeptManual(p *models.Product) *form.FileUpload {
	return form.NewFileUpload(&p.Manual).WithoutDeletingFilesWithRecord()
}

//#endregion forms/file-upload/8
