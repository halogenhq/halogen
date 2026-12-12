package parity

import (
	"maps"
	"testing"

	"go.laravel.com/db"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/halogentest"
	"halogenhq.dev/halogen/schema"
)

func init() {
	maps.Copy(declarations, halogentest.Declarations{
		"forms/file-upload":          fileUpload,
		"forms/file-upload-handling": fileUploadHandling,
	})
}

// feature is a post with its files: a cover and a gallery of images.
type feature struct {
	ID      int64             `json:"id"`
	Title   string            `json:"title"`
	Cover   *string           `json:"cover"`
	Gallery db.JSON[[]string] `json:"gallery"`
}

func fileUpload(t testing.TB) []any {
	return []any{formCase("an image, and files that can be reordered", halogen.OperationCreate,
		formOf(t, func(f *feature) *form.Form {
			return form.New(
				form.NewFileUpload(&f.Cover).Image().MaxSize(2048),
				form.NewFileUpload(&f.Gallery).AcceptedFileTypes("image/png", "image/jpeg").Reorderable(),
			)
		}),
		none, text("Cover"), text("Gallery"),
	)}
}

func fileUploadHandling(t testing.TB) []any {
	wide := form.AspectRatio{Width: 16, Height: 9}

	return []any{
		formCase("an avatar that the image editor crops round, and a grid of images", halogen.OperationCreate,
			formOf(t, func(f *feature) *form.Form {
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
			}),
			none, text("Cover"), text("Gallery"), text("Up to 6 files."),
		),
		formCase("stored files that download and open, and that stay", halogen.OperationEdit,
			formOf(t, func(f *feature) *form.Form {
				return form.New(
					form.NewFileUpload(&f.Gallery).WithoutDeleting().Downloadable().Openable().WithoutPreviews(),
				)
			}),
			map[string]any{"gallery": []string{"files/agenda.pdf"}}, text("Gallery"), text("agenda.pdf"),
		),
	}
}
