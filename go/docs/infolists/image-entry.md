# Image Entry

Show a record's photos from a disk, a URL or a plugin's table, size, crop and stack them, and open them over the page.

## Introduction

An image entry shows a photo or a list of photos. Pass the field that holds them to `entries.NewImageEntry` and name the files' disk using `Disk`:

```go title="admin/products.go" preview="A photo of headphones."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products shows a product's photos.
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
				form.NewTextInput(&p.Name).Required(),
			)
		}).
		Infolist(func(p *models.Product) *entries.Infolist {
			return entries.New(
				entries.NewImageEntry(&p.Images).
					Alt("Photo of the product").
					Disk("public"),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

If the field already holds URLs, leave out the disk. If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value).

An image entry only works in an infolist. In a form, a [file upload](../forms/file-upload.md) shows the photos your team has uploaded.

## Describing the photos

A screen reader can't see a photo. It announces the text you pass to `Alt` instead. If the text around a photo already says what it shows, use `Decorative` to let screen readers skip it:

```go title="admin/products.go" preview="One photo of headphones followed by a count of two more."
entries.NewImageEntry(&p.Images).
	Decorative().
	Disk("public").
	Limit(1),
```

Every image entry over a field of the model needs one of the two.

Halogen checks this when the panel registers.

## Choosing the kind of URL

A file upload saves a path, and Halogen turns it into a URL. Use the same disk as the upload. By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes.

If you keep public photos on another disk, you may ask for public URLs using `Visibility`:

```go title="admin/products.go"
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("s3").
	Visibility(schema.FileVisibilityPublic),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

### Skipping missing files

A photo may be gone from the disk while its path is still on the record. You may leave such photos out using `CheckFileExistence`:

```go title="admin/products.go"
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	CheckFileExistence(),
```

Halogen looks up each path on the disk every time the page opens, which takes time on a remote disk. The check needs a disk or a visibility, and the panel fails to start without one.

### Showing a fallback image

If there's no photo to show, you may show a stand-in using `DefaultURL`. Here, `noPhotoURL` holds a URL such as `/images/no-photo.svg`:

```go title="admin/products.go" preview="A gray picture of mountains in place of the photos."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	DefaultURL(noPhotoURL),
```

## Showing photos that a plugin stores

A [plugin](../plugins/index.md) or a [field of your own](../customization/custom-components.md#storing-a-value-in-another-table) may keep the photos in another table. Pass the pointer that the field takes to `entries.NewRelatedImageEntry`, such as `entries.NewRelatedImageEntry(&p.Photos)`.

The entry shows the photos to a user who may see the field. Each photo brings its own name and URL, so you don't need `Alt` or a disk. A file without a URL, such as a PDF, shows as an icon.

A photo may also have a caption, such as who took it. Set the `Caption` of its `schema.NamedImage`, and the entry shows it under the photo. Photos that you [stack](#showing-several-photos) show no captions.

## Sizing the photos

By default, photos are 128 pixels tall and keep their proportions. You may set another height using `Size`:

```go title="admin/products.go" preview="Three small photos, each 64 pixels tall."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Size(64),
```

To give every photo the same width too, use `ImageWidth`. Halogen crops a photo that doesn't fit:

```go title="admin/products.go" preview="Two wide photos, each 128 by 64 pixels, cropped at the top and bottom."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Size(64).
	ImageWidth(128),
```

### Cropping to a shape

You may crop each photo to a square using `Square`:

```go title="admin/products.go" preview="Two square photos."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Size(96).
	Square(),
```

To crop them to circles, use `Circular`:

```go title="admin/products.go" preview="Two round photos."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Size(96).
	Circular(),
```

## Showing several photos

If a product has many photos, you may overlap them using `Stacked`. To show the first few and count the others, use `Limit`:

```go title="admin/products.go" preview="Two overlapping photos followed by a count of one more."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Size(96).
	Stacked().
	Limit(2),
```

By default, each photo overlaps the last by 8 pixels and has a 2-pixel ring around it. You may change both using `Overlap` and `Ring`. The ring may be between 0 and 8 pixels wide:

```go title="admin/products.go" preview="Two round photos overlapping by 12 pixels, each with a 3-pixel ring."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Circular().
	Stacked().
	Ring(3).
	Overlap(12),
```

### Wrapping onto another line

By default, photos stay on one line. If you want to see each of them in full, use `Wrap`:

```go title="admin/products.go" preview="Three photos that continue on another line in a narrow container."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Wrap(),
```

## Opening the photos

You may let your team open a photo in full size over the page using `Openable`:

```go title="admin/products.go" preview="A photo of headphones open in a viewer over the page, with buttons to zoom, download it and go to the next of three photos."
entries.NewImageEntry(&p.Images).
	Alt("Photo of the product").
	Disk("public").
	Openable(),
```

In the viewer, they may zoom in, download the photo and walk through the others with the arrow keys. A stack of photos opens at the first one. If the entry has a limit, the viewer also shows the photos beyond it. The [file entry](file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. An SVG shows in the entry as usual, but doesn't open.

This method needs a disk or a visibility, and the panel won't start without one.

It works on the View page only. The panel won't start if you use it in a table row's infolist or an action's modal, or on an entry that is also a link.

## Available methods

An image entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Photos | `NewImageEntry` | Read one image or a list. |
| Photos of a plugin | `NewRelatedImageEntry` | Show photos that another table or service holds. |
| Description | `Alt`, `Decorative` | Describe the photos or let screen readers skip them. |
| Storage | `Disk`, `Visibility` | Choose a disk and public or signed URLs. |
| Missing files | `CheckFileExistence` | Leave out photos that aren't on the disk. |
| Fallback | `DefaultURL` | Show an image when there's no photo. |
| Dimensions | `Size`, `ImageWidth` | Set the height and width in pixels. |
| Shape | `Square`, `Circular` | Crop the photos to squares or circles. |
| Stack | `Stacked`, `Overlap`, `Ring` | Overlap the photos and set the space around each. |
| Limit | `Limit` | Show the first photos and count the others. |
| Wrapping | `Wrap` | Let the photos continue on another line. |
| Viewer | `Openable` | Open a photo over the page. |
