// Package admin holds the samples of docs/forms/file-upload.md.
package admin

import (
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"

	"shop/models"
)

//#region forms/file-upload/1

// ManualForm uploads the product's manual.
func ManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual),
	)
}

//#endregion forms/file-upload/1

//#region forms/file-upload/list

// PhotosForm uploads several photos.
func PhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images),
	)
}

//#endregion forms/file-upload/list

//#region forms/file-upload/disk

// StoredPhotosForm stores the photos on the public disk.
func StoredPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Disk("public").Directory("products"),
	)
}

//#endregion forms/file-upload/disk

//#region forms/file-upload/3

// PublicPhotosForm shows the photos by their public URLs.
func PublicPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).
			Disk("s3").
			Directory("products").
			Visibility(schema.FileVisibilityPublic),
	)
}

//#endregion forms/file-upload/3

//#region forms/file-upload/types

// ManualTypeForm takes a PDF.
func ManualTypeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).AcceptedFileTypes("application/pdf"),
	)
}

//#endregion forms/file-upload/types

//#region forms/file-upload/sizes

// ManualSizeForm takes a file of 10 KB to 20 MB.
func ManualSizeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).MinSize(10).MaxSize(20_480),
	)
}

//#endregion forms/file-upload/sizes

//#region forms/file-upload/count

// PhotoCountForm takes up to eight photos.
func PhotoCountForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).MinFiles(1).MaxFiles(8),
	)
}

//#endregion forms/file-upload/count

//#region forms/file-upload/image

// PhotoForm takes images.
func PhotoForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Image(),
	)
}

//#endregion forms/file-upload/image

//#region forms/file-upload/avatar

// RoundImageForm shows one image in a circle.
func RoundImageForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).Avatar(),
	)
}

//#endregion forms/file-upload/avatar

//#region forms/file-upload/4

// BannerShapeForm checks a banner's shape and width.
func BannerShapeForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			Image().
			ImageAspectRatio(form.AspectRatio{Width: 16, Height: 9}).
			ImageDimensions(form.ImageDimensions{MinWidth: 1200}),
	)
}

//#endregion forms/file-upload/4

//#region forms/file-upload/image-dimensions

// SizedImageForm checks an image's width and height.
func SizedImageForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			Image().
			ImageDimensions(form.ImageDimensions{
				MinWidth: 800, MaxWidth: 4000,
				MinHeight: 800, MaxHeight: 4000,
			}),
	)
}

//#endregion forms/file-upload/image-dimensions

//#region forms/file-upload/image-editor

// CroppedBannerForm lets the team crop the banner.
func CroppedBannerForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).ImageEditor(),
	)
}

//#endregion forms/file-upload/image-editor

//#region forms/file-upload/editor-ratios

// BannerRatiosForm offers two shapes in the editor.
func BannerRatiosForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			ImageEditorAspectRatios(form.AspectRatio{Width: 16, Height: 9}, form.AspectRatio{Width: 1, Height: 1}),
	)
}

//#endregion forms/file-upload/editor-ratios

//#region forms/file-upload/circle-cropper

// CircleForm crops the image to a circle.
func CircleForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).CircleCropper(),
	)
}

//#endregion forms/file-upload/circle-cropper

//#region forms/file-upload/crop-and-resize

// PreparedBannerForm crops and scales the banner before it uploads.
func PreparedBannerForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			Image().
			AutomaticallyCropTo(form.AspectRatio{Width: 16, Height: 9}).
			AutomaticallyResizeToWidth(2400),
	)
}

//#endregion forms/file-upload/crop-and-resize

//#region forms/file-upload/reorderable

// OrderedPhotosForm lets the team drag the photos.
func OrderedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Reorderable(),
	)
}

//#endregion forms/file-upload/reorderable

//#region forms/file-upload/5

// MovablePhotosForm adds buttons that move a photo.
func MovablePhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).ReorderableWithButtons(),
	)
}

//#endregion forms/file-upload/5

//#region forms/file-upload/append-files

// AppendedPhotosForm puts the latest photos last.
func AppendedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).AppendFiles(),
	)
}

//#endregion forms/file-upload/append-files

//#region forms/file-upload/parallel

// PairedUploadsForm uploads two photos at a time.
func PairedUploadsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).MaxParallelUploads(2),
	)
}

//#endregion forms/file-upload/parallel

//#region forms/file-upload/grid

// PhotoGridForm shows the photos side by side.
func PhotoGridForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Image().PanelLayout(schema.PanelLayoutGrid),
	)
}

//#endregion forms/file-upload/grid

//#region forms/file-upload/without-previews

// NamedPhotosForm lists the photos by name.
func NamedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Image().WithoutPreviews(),
	)
}

//#endregion forms/file-upload/without-previews

//#region forms/file-upload/links

// LinkedManualForm opens and downloads the manual.
func LinkedManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).Openable().Downloadable(),
	)
}

//#endregion forms/file-upload/links

//#region forms/file-upload/without-deleting

// KeptManualForm keeps a manual on the product.
func KeptManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).WithoutDeleting(),
	)
}

//#endregion forms/file-upload/without-deleting

//#region forms/file-upload/without-pasting

// UnpastedManualForm ignores a pasted file.
func UnpastedManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).WithoutPasting(),
	)
}

//#endregion forms/file-upload/without-pasting

//#region forms/file-upload/file-names

// OriginalNameForm keeps the name of the uploaded file.
func OriginalNameForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).StoreFileNamesIn(&p.ManualName),
		form.NewHidden(&p.ManualName),
	)
}

//#endregion forms/file-upload/file-names

//#region forms/file-upload/6

// RenamedManualForm stores the manual under a tidy name.
func RenamedManualForm(p *models.Product) *form.Form {
	return form.New(
		// "Aria Headphones Manual.PDF" becomes "aria-headphones-manual.pdf".
		form.NewFileUpload(&p.Manual).
			FileNameFunc(func(name string) string {
				return strings.ReplaceAll(strings.ToLower(name), " ", "-")
			}),
	)
}

//#endregion forms/file-upload/6

//#region forms/file-upload/8

// ArchivedManualForm keeps the manual after its product.
func ArchivedManualForm(p *models.Product) *form.Form {
	return form.New(
		// The confirmation emails of past orders link to the manual.
		form.NewFileUpload(&p.Manual).WithoutDeletingFilesWithRecord(),
	)
}

//#endregion forms/file-upload/8
