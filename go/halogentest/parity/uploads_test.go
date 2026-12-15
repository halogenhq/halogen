package parity

import (
	"maps"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"v1/file-upload.json":          fileUpload,
		"v1/file-upload-handling.json": fileUploadHandling,
	})
}

// feature is a post with its files: a cover and a gallery of images.
type feature struct {
	ID      int64             `json:"id"`
	Title   string            `json:"title"`
	Cover   *string           `json:"cover"`
	Gallery db.JSON[[]string] `json:"gallery"`
}

func fileUpload(t testing.TB) []halogentest.Parts {
	return []halogentest.Parts{
		{Form: new(formOf(t, func(f *feature) *form.Form {
			return form.New(
				form.NewFileUpload(&f.Cover).Image().MaxSize(2048),
				form.NewFileUpload(&f.Gallery).AcceptedFileTypes("image/png", "image/jpeg").Reorderable(),
			)
		}))},
	}
}

func fileUploadHandling(t testing.TB) []halogentest.Parts {
	wide := form.AspectRatio{Width: 16, Height: 9}

	return []halogentest.Parts{
		{Form: new(formOf(t, func(f *feature) *form.Form {
			return form.New(
				form.NewFileUpload(&f.Cover).Avatar().CircleCropper(),
				form.NewFileUpload(&f.Gallery).
					MaxParallelUploads(2).
					MinSize(10).
					MaxFiles(6).
					ImageDimensions(form.ImageDimensions{MinWidth: 1200}).
					ImageAspectRatio(wide).
					ImageEditorAspectRatios(wide, form.AspectRatio{Width: 1, Height: 1}).
					AutomaticallyResizeToWidth(1920).
					WithoutPasting().
					PanelLayout(schema.PanelLayoutGrid).
					AppendFiles(),
			)
		}))},
		{Form: new(formOf(t, func(f *feature) *form.Form {
			return form.New(
				form.NewFileUpload(&f.Gallery).WithoutDeleting().Downloadable().Openable().WithoutPreviews(),
			)
		}))},
	}
}
