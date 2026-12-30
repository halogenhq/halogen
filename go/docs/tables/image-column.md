# Image Column

Show photos from URLs, a storage disk or another service, crop, stack and describe them, and open them over the list.

## Introduction

An image column shows a photo or a list of photos in each row. Pass the field to `table.NewImageColumn`, describe the photos using `Alt` and name the storage disk that holds them using `Disk`:

```go title="admin/products.go" preview="Two pairs of headphones side by side in the Images column."
import (
	"halogenhq.dev/halogen"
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
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewImageColumn(&p.Images).
					Alt("Product photo").
					Disk("public"),
			)
		})
}

```

A screen reader announces the description in place of each photo. If the row already says what the photo shows, you may use `Decorative` to let screen readers skip it:

```go title="admin/products.go"

// CoverPhoto shows the product's cover beside its name, which describes it.
func CoverPhoto(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Decorative().
		Disk("public").
		Limit(1)
}

```

Use either `Alt` or `Decorative`. Halogen checks the choice when the panel registers.

To change the heading or choose who may see the photos, see [columns](columns.md).

## Reading files from a disk

A [file upload](../forms/file-upload.md) saves a path on a disk, and Halogen turns it into a URL. Pass the same disk to `Disk`. If the values are already URLs, leave it out.

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes, and only sends them for records the user may view.

If you keep public photos on another disk, you may ask for public URLs using `Visibility`:

```go title="admin/products.go"

// BucketPhotos reads the photos from a bucket at their public URLs.
func BucketPhotos(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("s3").
		Visibility(schema.FileVisibilityPublic)
}

```

If you set the visibility without naming a disk, Halogen uses the default disk.

### Showing a fallback image

By default, a row without a photo shows a gray square with an image icon, and a row whose list is empty shows a dash. You may show a picture instead using `DefaultURL`. Here, `placeholderURL` holds a URL such as `/images/no-photo.svg`:

```go title="admin/products.go" preview="An Images column with headphones in the first row and a gray placeholder picture in the second."

// PhotosOrPlaceholder shows a placeholder for a product without photos.
func PhotosOrPlaceholder(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public").
		DefaultURL(placeholderURL)
}

```

The fallback is always a URL, even if the photos come from a disk.

## Loading photos from elsewhere

The photos may live outside the record's own columns, such as in the service of your photo studio or in the table of a [plugin](../plugins/index.md). You may load the photos of a whole page at once using `table.NewRelatedImageColumn`:

```go title="admin/products.go"
import (
	"context"

	"go.laravel.com/httpclient"

	"halogenhq.dev/halogen/schema"
	"halogenhq.dev/halogen/table"

	"shop/models"
)

// StudioTable lists the products with the first photos that the studio keeps
// of each.
func StudioTable(p *models.Product) *table.Table {
	return table.New(
		table.NewTextColumn(&p.Name),
		table.NewRelatedImageColumn("studio_photos", StudioPhotos{}).Square().Limit(3),
	)
}

// StudioPhotos are the photos that the studio keeps of each product.
type StudioPhotos struct{}

// Load asks the studio for the photos of products, in one request, and
// returns them in the products' order.
func (StudioPhotos) Load(ctx context.Context, products []*models.Product) ([][]schema.NamedImage, error) {
	slugs := make([]string, len(products))
	for i, product := range products {
		slugs[i] = product.Slug
	}
	answer, err := httpclient.JSON(slugs).PostJSON[map[string][]schema.NamedImage](ctx, "https://api.studio.example/photos")
	if err != nil {
		return nil, err
	}
	photos := make([][]schema.NamedImage, len(products))
	for i, slug := range slugs {
		photos[i] = answer[slug]
	}

	return photos, nil
}

```

The first argument names the column. The second has a `Load` method, which receives the records of the page and returns the photos of each record in the same order. The photos may be of any type with a `NamedImage` method.

Each photo has a name, which a screen reader announces, so you don't need `Alt`. It also has the URL to show. A file without a URL, such as a PDF, shows as an icon.

The rows appear before the photos arrive. Since the photos have their own URLs, the methods that need a disk don't apply here. You also can't sort by this column. In a relation manager or a table widget, it stays empty.

The column loads the photos for everyone who sees the list. If only some users may see them, use `VisibleFor`.

## Sizing the images

By default, images are 40 pixels tall and keep their proportions. You may set the height and width in CSS pixels using `ImageHeight` and `ImageWidth`:

```go title="admin/columns.go" preview="Two rectangular thumbnails, each 72 pixels wide and 48 pixels tall."
table.NewImageColumn(&p.Images).Alt("Product photo").
	Disk("public").
	ImageHeight(48).ImageWidth(72),
```

To give both sides the same length, use `ImageSize`. If the field holds a list, you may also show the first few photos and count the others using `Limit`:

```go title="admin/products.go" preview="A 32-pixel thumbnail followed by a count of two more photos."

// SmallCover shows the product's cover in a 32-pixel square.
func SmallCover(p *models.Product) *table.ImageColumn {
	return table.NewImageColumn(&p.Images).
		Alt("Product photo").
		Disk("public").
		ImageSize(32).
		Limit(1)
}

```

## Showing several photos

To stack, limit or wrap photos, the field must hold a list.

You may crop each photo to a square using `Square`. If there are several photos, `Stacked` overlaps them to save space:

```go title="admin/products.go" preview="A Photos column with two overlapping square thumbnails and a count of one more photo."
table.NewImageColumn(&p.Images).
	Label("Photos").
	Alt("Product photo").
	Disk("public").
	Square().
	Stacked().
	Limit(2),
```

### Overlapping round photos

To crop photos to circles, use `Circular`. By default, each stacked photo overlaps the last by 8 pixels and has a 2-pixel ring around it.

You may change both using `Overlap` and `Ring`. The ring may be between 0 and 8 pixels wide:

```go title="admin/products.go" preview="Three round thumbnails overlapping by 12 pixels, each separated by a 3-pixel ring."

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

```

### Wrapping onto another line

If you want to see each photo in full, you may let them continue on another line using `Wrap`:

```go title="admin/columns.go" preview="Aria Wireless Headphones beside three square thumbnails, with two on the first line and one below."
table.NewImageColumn(&p.Images).Alt("Product photo").
	Disk("public").
	Square().Width("8rem").Wrap(),
```

## Choosing the photo on a card

When the table shows [cards](columns.md#cards), a card uses the first image column that isn't hidden by default. If you choose which columns appear on the card, give the image a place too. The `CardImage` method puts the first photo beside the title:

```go title="admin/columns.go" preview="Photos and the name Aria Wireless Headphones. On a narrow screen, the first photo sits beside the name on a card."
table.NewImageColumn(&p.Images).Alt("Product photo").
	Disk("public").
	CardImage(),
table.NewTextColumn(&p.Name).CardTitle(),
```

## Opening the photos

You may let your team open a photo in full size over the list using `Openable`:

```go title="admin/products.go"
table.NewImageColumn(&p.Images).Alt("Product photo").
	Disk("public").
	Openable(),
```

A click on a photo then opens the photo and not the record. In the viewer, your team may zoom in, download the photo and walk through the others of the same row with the arrow keys. A stack of photos opens at the first one. The [file entry](../infolists/file-entry.md#opening-a-file) uses the same viewer.

The server reads the first bytes of each photo, and only a PNG, JPEG, GIF, WebP or AVIF image opens. This costs one read from the disk for each photo in the list, so show fewer rows on a page if the disk is remote.

This method needs a disk or a visibility. The panel won't start without one.

## Available methods

An image column also has the [methods that columns share](columns.md).

| Option | Method | Does |
|---|---|---|
| Images | `NewImageColumn` | Read one image or a list. |
| Images from elsewhere | `NewRelatedImageColumn` | Load the images of a page in one call. |
| Description | `Alt`, `Decorative` | Give the images alternative text or mark them as decorative. |
| Storage | `Disk`, `Visibility` | Choose a disk and public or signed URLs. |
| Fallback | `DefaultURL` | Show an image when the field is empty. |
| Dimensions | `ImageHeight`, `ImageWidth`, `ImageSize` | Set one or both dimensions in pixels. |
| Shape | `Square`, `Circular` | Crop images to squares or circles. |
| Stack | `Stacked`, `Overlap`, `Ring` | Overlap photos and set the space around each one. |
| Limit | `Limit` | Show the first photos and count the rest. |
| Wrapping | `Wrap` | Let images continue on another line. |
| Viewer | `Openable` | Open a photo over the list. |
| Card | `CardImage` | Use the first image beside the card title. |
