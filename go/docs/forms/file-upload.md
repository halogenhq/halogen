# File Upload

Let your team upload files and images, and choose where to keep them.

## Introduction

A file upload lets your team drop a file on the form or browse for one. You may add it for a string field:

```go title="admin/products.go" preview="A Manual field holding aria-manual.pdf, with a button to replace it."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products uploads a product's manual.
func Products() *halogen.Resource[models.Product, models.User] {
	return panels.NewResource[models.Product]().
		Policy(halogen.Policy[models.Product, models.User]{
			ViewAny: policies.ViewAnyProducts,
			Create:  policies.CreateProduct,
			Update:  policies.UpdateProduct,
			Delete:  policies.DeleteProduct,
		}).
		RecordTitleAttribute(func(p *models.Product) *string { return &p.Name }).
		Form(func(p *models.Product) *form.Form {
			return form.New(
				form.NewFileUpload(&p.Manual),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(table.NewTextColumn(&p.Name))
		})
}

```

The column holds the file's path. The file itself goes to one of your application's [disks](#choosing-where-files-go).

A file uploads as soon as someone chooses it, but it isn't part of the record yet. When they save the form, Halogen moves the file to its place and writes the path. The server checks each file twice, on upload and on save.

The form only accepts two kinds of files: those already on the record, and those uploaded in this field during the same session in the last day.

Like every field, a file upload has methods for its [label, help and required mark](fields.md).

The file belongs to its record. To use one file in many records, build a [file library](../resources/file-library.md).

To attach files through Spatie's media library, use the [Media Library plugin](https://halogenhq.dev/plugins/media-library).

## Uploading several files

To accept several files, use a field that holds a list. Its type is `db.JSON[[]string]`, or a pointer to it:

```go title="admin/products.go" preview="An Images field holding three files, with room to drop more."

// PhotosForm uploads several photos.
func PhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images),
	)
}

```

You don't need to call a method for this.

### Limiting the number of files

You may set the lowest and highest number of files using `MinFiles` and `MaxFiles`:

```go title="admin/products.go" preview="An empty Images field that says how many files it takes."

// PhotoCountForm takes up to eight photos.
func PhotoCountForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).MinFiles(1).MaxFiles(8),
	)
}

```

The field tells your team both numbers before they upload anything.

### Reordering files

The files are saved in the order they appear, so your store may use the first photo as the cover. You may let your team move the files using the `Reorderable` method:

```go title="admin/products.go" preview="Three images, each with a handle and buttons to move it up or down."

// OrderedPhotosForm lets the team drag the photos.
func OrderedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Reorderable(),
	)
}

```

Each file gets a handle to drag it by, and buttons that move it up or down. In a [grid](#panel_layout), the buttons move a picture back or forward. The handles also work from the keyboard. Press Space to pick up a file, move it with the arrow keys and press Space again.

You may leave out the buttons using `WithoutReorderingButtons`. Some people can't drag, so only do this if the order hardly matters:

```go title="admin/products.go" preview="Three images, each with a handle and no buttons to move it."

// DraggedPhotosForm moves a photo by its handle alone.
func DraggedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Reorderable().WithoutReorderingButtons(),
	)
}

```

### Adding files to the end

By default, the latest files go to the start of the list. If the first one is your cover, you may add them to the end using `AppendFiles`:

```go title="admin/products.go"

// AppendedPhotosForm puts the latest photos last.
func AppendedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).AppendFiles(),
	)
}

```

### Uploading a few at a time

By default, the browser uploads all the chosen files at once. For a slow connection, you may limit how many files upload together using `MaxParallelUploads`:

```go title="admin/products.go"

// PairedUploadsForm uploads two photos at a time.
func PairedUploadsForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).MaxParallelUploads(2),
	)
}

```

You may use `MaxParallelUploads` on any upload. The other methods of this section need a list, and the panel doesn't start if a single file has one.

## Choosing where files go

By default, files go to the root of your application's default disk. You may choose another disk using `Disk` and a folder using `Directory`:

```go title="admin/products.go"

// StoredPhotosForm stores the photos on the public disk.
func StoredPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Disk("public").Directory("products"),
	)
}

```

Each file gets a random name, so two uploads never replace each other. To keep the original name, see [file names](#keeping-file-names).

### Public and private files

Files on the disk named `public` have public URLs. On any other disk, the form shows them with signed URLs that work for at least 30 minutes. If another disk is public, such as an S3 bucket, you may say so using `Visibility`:

```go title="admin/products.go"

// PublicPhotosForm shows the photos by their public URLs.
func PublicPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).
			Disk("s3").
			Directory("products").
			Visibility(schema.FileVisibilityPublic),
	)
}

```

This only chooses the kind of URL. It doesn't change the permissions of the bucket. To show the bucket's images in the form, allow the disk in your [content security policy](../production/security.md#allowing-the-files-of-a-disk).

The form shows a private file only to a user who may view the record that holds it. For [related records](repeater.md#editing-related-records) that the form edits, the policy of each one decides.

## Limiting what your team may upload

### File types

You may limit the types using `AcceptedFileTypes`. Pass MIME types such as `application/pdf`, groups such as `image/*` or extensions such as `pdf`:

```go title="admin/products.go"

// ManualTypeForm takes a PDF.
func ManualTypeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).AcceptedFileTypes("application/pdf"),
	)
}

```

The server looks at the content of the file, not only at its name.

### File sizes

The `MinSize` and `MaxSize` methods take a number of kilobytes, each of 1,024 bytes. This manual may be as large as 20 MB:

```go title="admin/products.go" preview="An empty Manual field that says it takes a file of up to 20 MB."

// ManualSizeForm takes a file of 10 KB to 20 MB.
func ManualSizeForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).MinSize(10).MaxSize(20_480),
	)
}

```

If you don't set a maximum, an upload may be up to 16 MB. A larger `MaxSize` raises this limit for you, but a proxy in front of your application may have a limit of its own.

### Uploads waiting to be saved

Each user may send 60 uploads per minute. By default, there is no limit on the total size of the files they have waiting to be saved. You may set one in bytes, for all forms together, using the panel's `MaxPendingUploadBytes` method:

```go title="admin/panel.go"

// LimitUploads caps the team's pending uploads per person.
func LimitUploads(panel *halogen.Panel[models.User]) {
	panel.MaxPendingUploadBytes(200 * 1024 * 1024)
}

```

An upload that goes over it gets a `422` response, and the form shows the error on the file.

## Uploading images

The `Image` method only accepts images, and shows a preview of each one:

```go title="admin/products.go"

// PhotoForm takes images.
func PhotoForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Image(),
	)
}

```

### Checking the shape and size

If a photo has to fit a place on your site, you may check its proportions using `ImageAspectRatio`. The `ImageDimensions` method checks its width and height in pixels:

```go title="admin/categories.go" preview="An empty Image field that asks for an aspect ratio of 16:9 and at least 1200 pixels of width."

// BannerShapeForm checks a banner's shape and width.
func BannerShapeForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			Image().
			ImageAspectRatio(form.AspectRatio{Width: 16, Height: 9}).
			ImageDimensions(form.ImageDimensions{MinWidth: 1200}),
	)
}

```

The width and the height each take a minimum and a maximum, and you may set any of the four. This photo must have between 800 and 4,000 pixels on each side:

```go title="admin/categories.go" preview="An empty Image field that asks for 800 to 4000 pixels of width and of height."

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

```

The server checks the image after any cropping. The proportions may be off by one pixel, since cropping rounds the size.

### Cropping before the upload

You may let your team crop a photo of the wrong shape instead of refusing it. The `ImageEditor` method opens each photo in an editor, where they may also turn and flip it:

```go title="admin/categories.go"

// CroppedBannerForm lets the team crop the banner.
func CroppedBannerForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).ImageEditor(),
	)
}

```

If you set an aspect ratio, the crop keeps it. Otherwise, your team crops as they like. If they close the editor, the photo isn't added.

To offer a few shapes to choose from, use `ImageEditorAspectRatios`. The editor opens with the first one, even if the field has an aspect ratio of its own:

```go title="admin/categories.go"

// BannerRatiosForm offers two shapes in the editor.
func BannerRatiosForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			ImageEditorAspectRatios(form.AspectRatio{Width: 16, Height: 9}, form.AspectRatio{Width: 1, Height: 1}),
	)
}

```

For a round logo or portrait, use `CircleCropper`. The corners of the saved image are transparent:

```go title="admin/categories.go"

// CircleForm crops the image to a circle.
func CircleForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).CircleCropper(),
	)
}

```

Both methods also turn on the editor. The server still checks the aspect ratio that you require, so only offer shapes that pass.

### Cropping and resizing automatically

You may also prepare photos without asking. The `AutomaticallyCropTo` method crops each one around its center. The `AutomaticallyResizeToWidth` method makes wide photos smaller:

```go title="admin/categories.go"

// PreparedBannerForm crops and scales the banner before it uploads.
func PreparedBannerForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).
			Image().
			AutomaticallyCropTo(form.AspectRatio{Width: 16, Height: 9}).
			AutomaticallyResizeToWidth(2400),
	)
}

```

A photo that is already narrower keeps its size.

The browser does this for JPEG, PNG and WebP images. Other images, such as GIFs, upload as they are. If your site depends on the result, also [check the shape and size](#checking-the-shape-and-size).

### Uploading an avatar

For a profile picture, you may use the `Avatar` method. It crops the image to a square of at most 500 pixels and shows it in a circle. The column must hold one file:

```go title="admin/categories.go" preview="An empty Image field with a round placeholder beside the place to drop an image."

// RoundImageForm shows one image in a circle.
func RoundImageForm(c *models.Category) *form.Form {
	return form.New(
		form.NewFileUpload(&c.Image).Avatar(),
	)
}

```

## Changing how files appear

### Showing images in a grid

By default, each file has a row. You may show photos side by side using `PanelLayout`:

```go title="admin/products.go" preview="Three pictures side by side in a grid, each with its name and a delete button."

// PhotoGridForm shows the photos side by side.
func PhotoGridForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Image().PanelLayout(schema.PanelLayoutGrid),
	)
}

```

To go back to rows, pass `schema.PanelLayoutList`.

### Hiding the previews

If the names are enough, you may leave out the previews using `WithoutPreviews`:

```go title="admin/products.go"

// NamedPhotosForm lists the photos by name.
func NamedPhotosForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Images).Image().WithoutPreviews(),
	)
}

```

### Opening and downloading files

You may let your team look at a stored file over the form using `Openable`. The `Downloadable` method adds a button that downloads it:

```go title="admin/products.go" preview="A Manual field holding aria-manual.pdf, with buttons to open, download and remove it."

// LinkedManualForm opens and downloads the manual.
func LinkedManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).Openable().Downloadable(),
	)
}

```

Images, PDFs, audio and video open in the same [viewer as on a View page](../infolists/file-entry.md#opening-a-file), so nobody loses what they have typed. The server finds out the type from the content of the file. For any other type, a download button takes the place of the one that opens it.

For a private file, the buttons only appear if the user may view the record that holds it.

## Limiting what the form offers

If your team should replace a file rather than remove it, you may hide the delete button using `WithoutDeleting`:

```go title="admin/products.go" preview="A Manual field holding a file without a button to remove it."

// KeptManualForm keeps a manual on the product.
func KeptManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).WithoutDeleting(),
	)
}

```

They may still replace the file, or add others to a list. The field may also stay empty. If a product must have a manual, use `Required` as on [any field](fields.md#requiring-a-value).

By default, your team may also paste a file from the clipboard. You may turn this off using `WithoutPasting`:

```go title="admin/products.go"

// UnpastedManualForm ignores a pasted file.
func UnpastedManualForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).WithoutPasting(),
	)
}

```

## Keeping file names

Since each file gets a random name, you may want to keep the name it had. The `StoreFileNamesIn` method saves it in a second column. That column needs a field of its own in the form, such as a [hidden field](hidden.md):

```go title="admin/products.go" preview="A Manual field showing the original name, Aria Headphones Manual.pdf."

// OriginalNameForm keeps the name of the uploaded file.
func OriginalNameForm(p *models.Product) *form.Form {
	return form.New(
		form.NewFileUpload(&p.Manual).StoreFileNamesIn(&p.ManualName),
		form.NewHidden(&p.ManualName),
	)
}

```

The form shows the file under this name and uses it for downloads. The second field's type is `string` or `*string`. For a list of files, use `db.JSON[map[string]string]`, which holds each name by its path.

### Choosing the stored name

If the name on the disk matters, pass a function to `FileNameFunc`. It receives the original name and returns the one to store:

```go title="admin/products.go"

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

```

Halogen puts each of these files in a random folder of its own, so two files may have the same name.

## Keeping or removing stored files

When someone replaces or removes a file and saves, Halogen deletes the old file from the disk. When a record is permanently deleted, its files are deleted too. If the save or the delete fails, the record keeps its files.

Halogen also deletes files that were uploaded but never saved, after a day. This needs the [scheduled cleanup](../production/queues-and-files.md#schedule-halogenprune).

Before it deletes a file, Halogen searches the forms of the resources in the same panel, and keeps a file that another record still uses. It doesn't search other panels, custom pages, other relation managers or your own tables. If one of them uses the same files, you may keep the files of a deleted record using `WithoutDeletingFilesWithRecord`:

```go title="admin/products.go"

// ArchivedManualForm keeps the manual after its product.
func ArchivedManualForm(p *models.Product) *form.Form {
	return form.New(
		// The confirmation emails of past orders link to the manual.
		form.NewFileUpload(&p.Manual).WithoutDeletingFilesWithRecord(),
	)
}

```

## Available methods

A file upload also has the [methods fields share](fields.md).

| Option | Method | Does |
|---|---|---|
| Upload | `NewFileUpload` | Upload one file, or several into a list. |
| Count | `MinFiles`, `MaxFiles` | Limit the number of files. |
| Order | `Reorderable`, `WithoutReorderingButtons` | Move the files in a list, or by their handles alone. |
| Position | `AppendFiles` | Add the latest files to the end. |
| Simultaneous uploads | `MaxParallelUploads` | Upload a few files at a time. |
| Place | `Disk`, `Directory` | Choose the disk and folder. |
| URLs | `Visibility` | Use public or signed URLs. |
| Types | `AcceptedFileTypes` | Limit the types of file. |
| Size | `MinSize`, `MaxSize` | Limit each file's size in kilobytes. |
| Waiting uploads | `MaxPendingUploadBytes` | Limit each user's unsaved uploads, on the panel. |
| Images | `Image` | Accept images and preview them. |
| Shape | `ImageAspectRatio`, `ImageDimensions` | Check an image's proportions and pixels. |
| Proportions | `form.AspectRatio` | Give a width and a height, such as 16 and 9. |
| Pixels | `form.ImageDimensions` | Limit the width and height. |
| Editor | `ImageEditor`, `ImageEditorAspectRatios`, `CircleCropper` | Crop, turn and flip an image first. |
| Preparation | `AutomaticallyCropTo`, `AutomaticallyResizeToWidth` | Crop or scale images in the browser. |
| Avatar | `Avatar` | Take one square image and show it round. |
| Layout | `PanelLayout` | Show files in rows or a grid. |
| Previews | `WithoutPreviews` | Show names without previews. |
| Viewing | `Openable`, `Downloadable` | Open a stored file over the form, or download it. |
| Removing | `WithoutDeleting` | Hide the delete button. |
| Pasting | `WithoutPasting` | Ignore pasted files. |
| Original name | `StoreFileNamesIn` | Save the name in another column. |
| Stored name | `FileNameFunc` | Choose the name on the disk. |
| Deleted records | `WithoutDeletingFilesWithRecord` | Keep files after their record. |
