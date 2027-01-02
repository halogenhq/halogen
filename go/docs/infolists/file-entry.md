# File Entry

List a record's files with their name, type and size, and open them without leaving the page.

## Introduction

A file entry lists the files of a record, such as a product's manual. Pass the field that holds the path to `entries.NewFileEntry` and name the file's disk using `Disk`:

```go title="admin/products.go" preview="A Manual entry that lists 9f2c61d4.pdf, a PDF of 1.2 MB, with a button to download it."
import (
	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/table"

	"shop/models"
	"shop/policies"
)

// Products links to a product's manual.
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
				entries.NewFileEntry(&p.Manual).Disk("public"),
			)
		}).
		Table(func(p *models.Product) *table.Table {
			return table.New(
				table.NewTextColumn(&p.Name),
			)
		})
}

```

Your team sees the name, type and size of the file. If they click the name, [the file opens over the page](#opening-a-file).

If the field is empty, the entry shows its [placeholder](entries.md#explaining-a-value). If the file is gone from the disk, the entry shows its name and says that it's missing.

## Listing several files

To list several files, pass a field that holds a list. A [file upload](../forms/file-upload.md#multiple) saves this kind of field:

```go title="admin/products.go" preview="An Images entry that lists aria-front.png, aria-side.png and aria-case.png with their sizes."
entries.NewFileEntry(&p.Images).Disk("public"),
```

If you'd rather show the pictures themselves, use an [image entry](image-entry.md).

## Showing the original names

A file upload gives each file a random name. If yours [keeps the original names](../forms/file-upload.md#keeping-file-names) in another column, you may show them using `FileNames`:

```go title="admin/products.go" preview="A Manual entry that lists Aria Headphones Manual.pdf, a PDF of 1.2 MB, with a button to download it."
entries.NewFileEntry(&p.Manual).
	Disk("public").
	FileNames(&p.ManualName),
```

The file also has this name when someone downloads it.

## Loading files from elsewhere

A product's certificates may be in a directory or a table of their own, and not in one of the product's fields. You may list them using `entries.NewLoadedFileEntry`. Give the entry a name, a function that returns the key to look up and one that loads the files:

```go title="admin/products.go"
import (
	"context"
	"fmt"

	"go.laravel.com/storage"

	"halogenhq.dev/halogen/entries"

	"shop/models"
)

// CertificatesInfolist lists the product's safety certificates.
func CertificatesInfolist(*models.Product) *entries.Infolist {
	return entries.New(
		entries.NewLoadedFileEntry("certificates", func(p *models.Product) int64 { return p.ID }, certificates).
			Disk("local"),
	)
}

// certificates lists the files in the directory of each product.
func certificates(ctx context.Context, products []int64) (map[int64][]entries.EntryFile, error) {
	files := make(map[int64][]entries.EntryFile)
	for _, id := range products {
		for path, err := range storage.Use("local").Files(ctx, fmt.Sprintf("certificates/%d", id)) {
			if err != nil {
				return nil, err
			}
			name := fmt.Sprintf("Certificate %d.pdf", len(files[id])+1)
			files[id] = append(files[id], entries.EntryFile{Path: path, Name: name})
		}
	}

	return files, nil
}

```

An `EntryFile` holds the path on the entry's disk and the name that your team sees. Without a name, the entry shows the last part of the path. The files appear in the order that you return them.

If the answer leaves the key out, the entry shows its placeholder.

## Opening a file

Images, PDFs, audio and video open in a viewer over the page. In the viewer, your team may zoom an image, walk through the files with the arrow keys, download the file or open it in another tab. When they close it, they're back where they were.

Every other type of file, such as a spreadsheet, only downloads.

The [image entry](image-entry.md#opening-the-photos), the [image column](../tables/image-column.md#opening-the-photos) and the [file upload](../forms/file-upload.md#opening-and-downloading-files) open their files in the same viewer.

### Which files open

The server reads the first bytes of each file to learn its type. It doesn't trust the name, because any file can be called `invoice.pdf`. These types open:

| Kind | Types |
|---|---|
| Images | PNG, JPEG, GIF, WebP, AVIF |
| Documents | PDF |
| Audio | MP3, M4A, WAV, Ogg, FLAC |
| Video | MP4, WebM, QuickTime |

HTML, SVG and XML files never open, since they can run scripts. Your team may still download them.

Some browsers can't play every type of video, and most phones can't show a PDF inside a page. The viewer then says so and offers the download.

Halogen reads each file from its disk every time the page opens. This takes longer on a remote disk, so keep long lists of files off the View page.

### Files on another address

The panel serves PDFs itself, but the browser loads images, audio and video straight from the disk. If the disk has an address of its own, such as an S3 bucket, allow the disk in your [content security policy](../production/security.md#allowing-the-files-of-a-disk).

## Choosing the kind of URL

By default, files on the `public` disk have public URLs. On other disks, Halogen signs URLs that last 30 minutes. If someone leaves the page open for longer, the panel asks for fresh URLs before it opens or downloads a file.

If you keep public files on another disk, you may say so using `Visibility`:

```go title="admin/products.go"
entries.NewFileEntry(&p.Manual).
	Disk("s3").
	Visibility(schema.FileVisibilityPublic),
```

If you set the visibility without naming a disk, Halogen uses the default disk.

## Where you may use a file entry

A file entry works in the infolist of a [View page](../resources/viewing-records.md). The policy's `view` ability decides who sees the record and its files.

You may put it in a section, a tab or a [repeatable entry](repeatable-entry.md). The panel won't start if you put one in a table row's infolist, an action's modal or a form.

The name of the file opens the viewer, so the entry can't also be a [link](entries.md#linking-a-value).

If your team should change the files, use a [file upload](../forms/file-upload.md) in the form.

## Available methods

A file entry also has the [methods that entries share](entries.md).

| Option | Method | Does |
|---|---|---|
| Files | `NewFileEntry` | List one file or several. |
| Files from elsewhere | `NewLoadedFileEntry`, `EntryFile` | List the files that your function returns. |
| Storage | `Disk`, `Visibility` | Choose a disk and public or signed URLs. |
| Names | `FileNames` | Show the names that the files had when they were uploaded. |
