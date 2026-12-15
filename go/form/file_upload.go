package form

import (
	"errors"
	"fmt"
	"reflect"
	"slices"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// avatarSize is the width that an avatar's image is scaled to, in pixels,
// as Filament's.
const avatarSize = 500

// AspectRatio is a shape, as its width's and its height's shares, such as
// AspectRatio{Width: 16, Height: 9}.
type AspectRatio = schema.AspectRatio

// ImageDimensions is the bounds of an image's width and height, in pixels,
// each 0 for none.
type ImageDimensions struct {
	MinWidth, MaxWidth, MinHeight, MaxHeight int64
}

// FileUpload is a drop zone that uploads files as the user picks them, drops
// them or pastes them, for a column that holds a file's path, or with a list
// column, such as a db.JSON[[]string], the paths of several files.
//
// Each file uploads on its own to POST {panel}/uploads, which validates it,
// keeps it on the panel's files disk for a day, and answers a token that the
// form submits in its place. The token binds to the form that the field
// belongs to and to the field's path in it. A save takes only the tokens that
// the session uploaded for the field, and the paths that the record being
// edited already holds: any other value, such as another record's path, is a
// 422. The save copies each upload to the field's disk and directory under a
// random name of its own, and once it commits, deletes the upload and the
// files that the record no longer holds:
//
//	form.NewFileUpload(&p.Cover).Image().Disk("public").Directory("covers").MaxSize(2048)
type FileUpload struct {
	field[*FileUpload]

	upload                  files.Upload
	namesPtr                any
	avatar                  bool
	imageEditor             bool
	imageEditorAspectRatios []AspectRatio
	circleCropper           bool
	automaticallyCropTo     *AspectRatio
	automaticallyResizeTo   int64
	minFiles, maxFiles      int64
	reorderable             bool
	reorderableWithButtons  bool
	appendFiles             bool
	maxParallelUploads      int64
	downloadable            bool
	openable                bool
	withoutPreviews         bool
	withoutDeleting         bool
	withoutPasting          bool
	panelLayout             schema.PanelLayout
}

// NewFileUpload returns a field for one file, or over a list column, as many
// files as the user picks. It stores them on the default disk at its root.
func NewFileUpload[V any](field *V) *FileUpload {
	f := &FileUpload{}
	f.field = newField(f, field)

	return f
}

// Disk stores the files on the disk named disk. The files of the disk named
// public have public URLs, and any other disk's previews use signed URLs
// that expire, unless Visibility says otherwise.
func (f *FileUpload) Disk(disk string) *FileUpload {
	f.upload.Storage.Disk = disk

	return f
}

// Directory stores the files in directory of the disk, such as "covers".
func (f *FileUpload) Directory(directory string) *FileUpload {
	f.upload.Directory = strings.Trim(directory, "/")

	return f
}

// FileVisibility is who may download a stored file: anyone with its URL, or
// only the holders of a signed URL that expires.
type FileVisibility string

// The visibilities of a file.
const (
	// FileVisibilityPublic is a file at a URL that anyone may open.
	FileVisibilityPublic FileVisibility = files.Public
	// FileVisibilityPrivate is a file at a signed URL that lasts 30 minutes.
	FileVisibilityPrivate FileVisibility = files.Private
)

// Visibility sets whether the previews use the files' public URLs, or
// signed URLs that last 30 minutes.
func (f *FileUpload) Visibility(visibility FileVisibility) *FileUpload {
	f.upload.Storage.Visibility = string(visibility)

	return f
}

// Image takes only images, as the image rule checks them by their content,
// and previews them.
func (f *FileUpload) Image() *FileUpload {
	f.upload.Rules.Image = true

	return f
}

// Avatar makes the field a round portrait: one square image, which the
// browser crops about its middle and scales to 500 pixels before it
// uploads, shown in a circle.
func (f *FileUpload) Avatar() *FileUpload {
	f.avatar = true
	square := AspectRatio{Width: 1, Height: 1}

	return f.ImageAspectRatio(square).AutomaticallyCropTo(square).AutomaticallyResizeToWidth(avatarSize)
}

// ImageEditor opens each image the user picks in an editor first, where they
// crop, turn and flip it before it uploads.
func (f *FileUpload) ImageEditor() *FileUpload {
	f.imageEditor = true

	return f.Image()
}

// ImageEditorAspectRatios offers these shapes in the image editor, which
// opens with the first.
func (f *FileUpload) ImageEditorAspectRatios(ratios ...AspectRatio) *FileUpload {
	f.imageEditorAspectRatios = ratios

	return f.ImageEditor()
}

// CircleCropper crops a circle in the image editor.
func (f *FileUpload) CircleCropper() *FileUpload {
	f.circleCropper = true

	return f.ImageEditor()
}

// AutomaticallyCropTo crops each image to ratio about its middle, in the
// browser, before it uploads.
func (f *FileUpload) AutomaticallyCropTo(ratio AspectRatio) *FileUpload {
	f.automaticallyCropTo = &ratio

	return f.Image()
}

// AutomaticallyResizeToWidth scales each image wider than pixels down to
// that width, in the browser, before it uploads.
func (f *FileUpload) AutomaticallyResizeToWidth(pixels int64) *FileUpload {
	f.automaticallyResizeTo = pixels

	return f.Image()
}

// AcceptedFileTypes takes only files of these types: MIME types such as
// application/pdf or image/*, or extensions such as pdf, which the mimes
// rule checks by the file's content.
func (f *FileUpload) AcceptedFileTypes(types ...string) *FileUpload {
	f.upload.Rules.AcceptedFileTypes = types

	return f
}

// MinSize takes files of at least kilobytes kilobytes of 1,024 bytes.
func (f *FileUpload) MinSize(kilobytes int64) *FileUpload {
	f.upload.Rules.MinSize = kilobytes

	return f
}

// MaxSize takes files of at most kilobytes kilobytes of 1,024 bytes. An
// upload request also stays under the application's request limit.
func (f *FileUpload) MaxSize(kilobytes int64) *FileUpload {
	f.upload.Rules.MaxSize = kilobytes

	return f
}

// ImageDimensions takes only images within dimensions, in pixels.
func (f *FileUpload) ImageDimensions(dimensions ImageDimensions) *FileUpload {
	bound := func(pixels int64) *int64 {
		if pixels <= 0 {
			return nil
		}
		return &pixels
	}
	f.upload.Rules.Dimensions = schema.ImageDimensions{
		MinWidth:  bound(dimensions.MinWidth),
		MaxWidth:  bound(dimensions.MaxWidth),
		MinHeight: bound(dimensions.MinHeight),
		MaxHeight: bound(dimensions.MaxHeight),
	}

	return f.Image()
}

// ImageAspectRatio takes only images of the shape ratio, within a pixel of
// rounding. The image editor keeps it.
func (f *FileUpload) ImageAspectRatio(ratio AspectRatio) *FileUpload {
	f.upload.Rules.AspectRatio = &ratio

	return f.Image()
}

// MinFiles requires at least count files in a list.
func (f *FileUpload) MinFiles(count int64) *FileUpload {
	f.minFiles = count

	return f
}

// MaxFiles takes at most count files in a list: the drop zone takes no more
// once it holds them.
func (f *FileUpload) MaxFiles(count int64) *FileUpload {
	f.maxFiles = count

	return f
}

// Reorderable lets the user reorder the files of a list, which the column
// then holds in their order.
func (f *FileUpload) Reorderable() *FileUpload {
	f.reorderable = true

	return f
}

// ReorderableWithButtons adds buttons that move each file of a reorderable
// list up and down, beside its handle.
func (f *FileUpload) ReorderableWithButtons() *FileUpload {
	f.reorderableWithButtons = true

	return f.Reorderable()
}

// AppendFiles adds new files to the end of a list rather than its start.
func (f *FileUpload) AppendFiles() *FileUpload {
	f.appendFiles = true

	return f
}

// MaxParallelUploads uploads at most count of the files that the user picks
// at once, and the others as those end.
func (f *FileUpload) MaxParallelUploads(count int64) *FileUpload {
	f.maxParallelUploads = max(count, 1)

	return f
}

// Downloadable offers a link that downloads each stored file. A private
// file's link is signed, and shows only to a user whom the policy lets view
// the record.
func (f *FileUpload) Downloadable() *FileUpload {
	f.downloadable = true

	return f
}

// Openable offers a link that opens each stored file in a new tab, signed as
// a download's is.
func (f *FileUpload) Openable() *FileUpload {
	f.openable = true

	return f
}

// WithoutPreviews shows the files by name alone, without an image's
// preview.
func (f *FileUpload) WithoutPreviews() *FileUpload {
	f.withoutPreviews = true

	return f
}

// WithoutDeleting keeps the user from removing a file once it is chosen.
func (f *FileUpload) WithoutDeleting() *FileUpload {
	f.withoutDeleting = true

	return f
}

// WithoutPasting leaves a file pasted into the drop zone alone, rather than
// uploading it.
func (f *FileUpload) WithoutPasting() *FileUpload {
	f.withoutPasting = true

	return f
}

// PanelLayout lays out the files as layout says, such as
// schema.PanelLayoutGrid for photos side by side.
func (f *FileUpload) PanelLayout(layout schema.PanelLayout) *FileUpload {
	f.panelLayout = layout

	return f
}

// StoreFileNamesIn keeps the names that the files had on the user's
// computer in field, a pointer to the probe's field of another field of the
// same form, such as a form.Hidden: one file's name, or a list's names by
// path in a JSON object. The save writes them from the uploads it takes,
// whatever the input holds for the column.
func (f *FileUpload) StoreFileNamesIn[V any](field *V) *FileUpload {
	f.namesPtr = field

	return f
}

// FileNameFunc stores each file under the name that name gives it from the
// name it had on the user's computer, rather than a random name, in a random
// directory of its own within Directory, so that two files of one name never
// meet.
func (f *FileUpload) FileNameFunc(name func(original string) string) *FileUpload {
	f.upload.FileName = name

	return f
}

func (f *FileUpload) bind(probe *bind.Probe) (schema.Component, []bind.Input, error) {
	column, err := probe.Resolve(f.ptr)
	if err != nil {
		return schema.Component{}, nil, err
	}
	var problems []error
	multiple := bind.IsList(column.Type)
	if !multiple && valueType(column.Type).Kind() != reflect.String {
		problems = append(problems, fmt.Errorf("the %s file upload writes a file's path, which its column, whose type is %s, can't hold: use a string column, or a list column for several files", column.Column, column.Type))
	}
	if !multiple && (f.minFiles > 0 || f.maxFiles > 0 || f.reorderable || f.appendFiles) {
		problems = append(problems, fmt.Errorf("the %s file upload holds one file, which takes no MinFiles, MaxFiles, Reorderable or AppendFiles", column.Column))
	}
	var own []validation.Rule
	if f.minFiles > 0 {
		own = append(own, rule.Min(f.minFiles))
	}
	if f.maxFiles > 0 {
		own = append(own, rule.Max(f.maxFiles))
	}
	upload := f.upload
	upload.Multiple = multiple
	if f.namesPtr != nil {
		names, err := probe.Resolve(f.namesPtr)
		switch {
		case err != nil:
			problems = append(problems, fmt.Errorf("the %s file upload's names: %w", column.Column, err))
		case !multiple && valueType(names.Type).Kind() != reflect.String:
			problems = append(problems, fmt.Errorf("the %s file upload keeps its file's name in %s, whose type %s isn't a string: use a string or *string column", column.Column, names.Column, names.Type))
		case multiple && !isNameMap(names.Type):
			problems = append(problems, fmt.Errorf("the %s file upload keeps its files' names by path in %s, whose type %s isn't a map of strings: use a map[string]string column, or a db.JSON of one", column.Column, names.Column, names.Type))
		default:
			upload.Names = names.Column
		}
	}
	if multiple {
		f.defaultUnlessSet([]string{})
	}
	resolved, err := f.resolve(probe, own...)
	if err != nil {
		problems = append(problems, err)
	}
	if err := errors.Join(problems...); err != nil {
		return schema.Component{}, nil, err
	}
	rules := upload.Rules
	field := &schema.FileUpload{
		FieldBase:                  resolved.base,
		AcceptedFileTypes:          rules.AcceptedFileTypes,
		AutomaticallyCropTo:        f.automaticallyCropTo,
		ImageAspectRatio:           rules.AspectRatio,
		ImageEditorAspectRatios:    f.imageEditorAspectRatios,
		PanelLayout:                f.panelLayout,
		AutomaticallyResizeToWidth: positive(f.automaticallyResizeTo),
		MaxFiles:                   positive(f.maxFiles),
		MinFiles:                   positive(f.minFiles),
		MaxParallelUploads:         positive(f.maxParallelUploads),
		MaxSize:                    positive(rules.MaxSize),
		MinSize:                    positive(rules.MinSize),
	}
	if rules.Dimensions != (schema.ImageDimensions{}) {
		field.ImageDimensions = &rules.Dimensions
	}
	if upload.Names != "" {
		field.FileNamesField = &upload.Names
	}
	setFlags(map[**bool]bool{
		&field.AppendFiles:            f.appendFiles,
		&field.Avatar:                 f.avatar,
		&field.CircleCropper:          f.circleCropper,
		&field.Downloadable:           f.downloadable,
		&field.Image:                  rules.Image,
		&field.ImageEditor:            f.imageEditor,
		&field.Multiple:               multiple,
		&field.Openable:               f.openable,
		&field.Reorderable:            f.reorderable,
		&field.ReorderableWithButtons: f.reorderableWithButtons,
		&field.WithoutDeleting:        f.withoutDeleting,
		&field.WithoutPasting:         f.withoutPasting,
		&field.WithoutPreviews:        f.withoutPreviews,
	})
	input := resolved.input
	input.Upload = &upload
	if wire, dehydrate := unwrapped(column.Type); wire != nil {
		input.Wire, input.Dehydrate = wire, dehydrate
	}
	component, err := schema.ComponentOf(schema.BuiltinComponent{FileUpload: field})

	return component, []bind.Input{input}, err
}

// positive returns n, or nil for none.
func positive(n int64) *int64 {
	if n <= 0 {
		return nil
	}

	return &n
}

// isNameMap reports whether t holds a list's names by path: a
// map[string]string, a pointer to one, or a db.JSON of one.
func isNameMap(t reflect.Type) bool {
	t = valueType(t)
	if inner, ok := bind.JSONValue(t); ok {
		t = inner
	}

	return t.Kind() == reflect.Map && t.Key().Kind() == reflect.String && t.Elem().Kind() == reflect.String
}

// namesProblems returns a problem for each file upload among inputs, the
// fields of what, that keeps its files' names in a column that no field of
// what writes, where the names would go nowhere.
func namesProblems(inputs []bind.Input, what string) []error {
	var problems []error
	for _, input := range inputs {
		if input.Upload == nil || input.Upload.Names == "" {
			continue
		}
		names := input.Upload.Names
		if !slices.ContainsFunc(inputs, func(other bind.Input) bool {
			return other.Field.Column == names && slices.ContainsFunc(saves, other.Writes)
		}) {
			problems = append(problems, fmt.Errorf("the %s file upload keeps its files' names in %s, which no field of %s writes", input.Field.Column, names, what))
		}
	}

	return problems
}
