package table

import (
	"context"
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// In CSS pixels.
const maxRing = 8

// ImageColumn is a column that shows the image at its value's URL, or a
// stack of the images of a list column. Each image has Alt as its text
// alternative, or is Decorative and has none, and a column must say which.
// With Disk or Visibility, the values are paths on a disk, whose URLs the
// list sends in their place: a private image's is signed, and only for a
// record that the user may view.
//
//	table.NewImageColumn(&p.Cover).Alt("Cover").Disk("local").ImageWidth(48).ImageHeight(32)
type ImageColumn struct {
	column[*ImageColumn]

	builtin schema.ImageColumn
	storage *files.Storage
	list    bool
	named   bool
	ring    int64
	newTab  bool
	cells   cells
}

// NewImageColumn returns a column of the images that field's column holds:
// a URL or a path, or a list of them.
func NewImageColumn[V any](field *V) *ImageColumn {
	c := &ImageColumn{}
	c.column = newColumn(c, field)

	return c
}

// NewRelatedImageColumn returns a column of the images that value, a plugin's
// form.RelatedValue, loads for the records of a page, under name, with one
// Load for the page, such as the media of a collection. Each image's own name
// is its text alternative, and a file without a picture shows as an icon:
//
//	table.NewRelatedImageColumn("photos", photos()).Square().Limit(3)
//
// The column is lazy, as [NewRelatedTextColumn]'s is, and loads the images
// itself, so give it the field's VisibleFor.
func NewRelatedImageColumn[M any, I schema.Pictured](name string, value RelatedLoader[M, []I]) *ImageColumn {
	c := &ImageColumn{named: true}
	c.column = newColumn(c, nil)
	c.kind, c.name, c.model, c.computed = kindComputed, name, reflect.TypeFor[M](), reflect.TypeFor[[]schema.NamedImage]()
	c.state = func(context.Context, any) any { return nil }
	load := loadRelated(value)
	c.load = func(ctx context.Context, records []any) ([]any, error) {
		values, err := load(ctx, records)
		for at, value := range values {
			items, _ := value.([]I)
			values[at] = files.NamedImages(ctx, items)
		}

		return values, err
	}

	return c
}

// Alt sets the text alternative of each image, such as "Cover".
func (c *ImageColumn) Alt[T i18n.Words](alt T) *ImageColumn {
	words, key := messages.WordsOf(alt)
	c.builtin.Alt = &words
	c.texts.set("alt", key)

	return c
}

// Decorative marks the images as decorative, with an empty alt, for a
// column whose row already says what they show, such as a portrait beside a
// name.
func (c *ImageColumn) Decorative() *ImageColumn {
	c.builtin.Decorative = new(true)

	return c
}

// CardImage shows the first image at the start of the record's card, beside
// its lines, as a portrait or a cover tells the record at a glance. The card
// shows where the table's container is too narrow for its rows. Without a
// column that takes a place on the card, the first image column that isn't
// hidden by default takes this one.
func (c *ImageColumn) CardImage() *ImageColumn {
	c.card = schema.CardRoleImage

	return c
}

// Circular crops the images to circles.
func (c *ImageColumn) Circular() *ImageColumn {
	c.builtin.Circular = new(true)

	return c
}

// Square crops the images to squares.
func (c *ImageColumn) Square() *ImageColumn {
	c.builtin.Square = new(true)

	return c
}

// ImageHeight sets the height of each image, in CSS pixels. It defaults to
// 40.
func (c *ImageColumn) ImageHeight(pixels int64) *ImageColumn {
	c.builtin.Size = &pixels

	return c
}

// ImageWidth sets the width of each image, in CSS pixels.
func (c *ImageColumn) ImageWidth(pixels int64) *ImageColumn {
	c.builtin.ImageWidth = &pixels

	return c
}

// ImageSize sets the width and the height of each image, in CSS pixels.
func (c *ImageColumn) ImageSize(pixels int64) *ImageColumn {
	return c.ImageHeight(pixels).ImageWidth(pixels)
}

// Disk reads the images from the disk named disk: the values are paths,
// whose URLs the list sends. The files of the disk named public have public
// URLs, and any other disk's are signed URLs that expire, unless Visibility
// says otherwise.
func (c *ImageColumn) Disk(disk string) *ImageColumn {
	c.storageOf().Disk = disk

	return c
}

// Visibility sets whether the images have public URLs, or signed URLs that
// last 30 minutes.
func (c *ImageColumn) Visibility(visibility schema.FileVisibility) *ImageColumn {
	c.storageOf().Visibility = visibility

	return c
}

// Openable opens each image over the page, where the user zooms, walks
// through a list's images and downloads them. The server reads the first
// bytes of each file that shows, and one that is no PNG, JPEG, GIF, WebP or
// AVIF, such as an SVG, shows without opening. The panel fails to boot
// without a Disk or a Visibility to read the files from.
func (c *ImageColumn) Openable() *ImageColumn {
	c.builtin.Openable = new(true)

	return c
}

// URLFunc links each record's image to the URL that url returns for it, in
// place of the row's link, or to none for "" or a URL that isn't safe to
// follow. The list runs it on the server, for each row, and an error
// fails the list. The panel fails to boot when the images are Openable too,
// which a click also opens, or Decorative, which leaves the link without a
// name.
func (c *ImageColumn) URLFunc[M any](url func(ctx context.Context, record *M) (string, error)) *ImageColumn {
	c.cells.over(reflect.TypeFor[M](), "URLFunc")
	c.cells.url = urlOver(url)

	return c
}

// OpenURLInNewTab opens the URL of URLFunc in a new tab.
func (c *ImageColumn) OpenURLInNewTab() *ImageColumn {
	c.newTab = true

	return c
}

// DefaultURL sets the URL of the image shown for a missing value.
func (c *ImageColumn) DefaultURL(url string) *ImageColumn {
	c.builtin.DefaultURL = &url

	return c
}

// Stacked overlaps the images of a list column.
func (c *ImageColumn) Stacked() *ImageColumn {
	c.list = true
	c.builtin.Stacked = new(true)

	return c
}

// Limit shows the first images images of a list column, followed by how
// many more there are.
func (c *ImageColumn) Limit(images int64) *ImageColumn {
	c.list = true
	c.builtin.Limit = &images

	return c
}

// Ring sets the width of the ring around each stacked image of a list
// column, in CSS pixels, at most 8.
func (c *ImageColumn) Ring(pixels int64) *ImageColumn {
	c.list, c.ring = true, pixels
	c.builtin.Ring = &pixels

	return c
}

// Overlap sets how far each stacked image of a list column overlaps the one
// before it, in CSS pixels.
func (c *ImageColumn) Overlap(pixels int64) *ImageColumn {
	c.list = true
	c.builtin.Overlap = &pixels

	return c
}

// Wrap wraps the images of a list column onto more lines, rather than
// keeping them on one.
func (c *ImageColumn) Wrap() *ImageColumn {
	c.list = true
	c.builtin.Wrap = new(true)

	return c
}

func (c *ImageColumn) storageOf() *files.Storage {
	if c.storage == nil {
		c.storage = &files.Storage{}
	}

	return c.storage
}

func (c *ImageColumn) bind(probe *bind.Probe) (bound, error) {
	shown, base, err := c.resolve(probe)
	if err != nil {
		return bound{}, err
	}
	name := shown.field.Column
	var problems []error
	switch described, decorative := c.builtin.Alt != nil, c.builtin.Decorative != nil; {
	case !described && !decorative && !c.named:
		problems = append(problems, fmt.Errorf("the %s column's images have no text alternative: call Alt, or Decorative for images that the row already describes", name))
	case described && decorative:
		problems = append(problems, fmt.Errorf("the %s column's images have a text alternative and are decorative: keep one", name))
	}
	if c.list && shown.computed == nil && !bind.IsList(shown.field.Type) {
		problems = append(problems, fmt.Errorf("the %s column shows one image, a %s, which Stacked, Limit, Ring, Overlap and Wrap don't apply to: use a list column", name, shown.field.Type))
	}
	if c.ring > maxRing {
		problems = append(problems, fmt.Errorf("the %s column's ring is %d pixels wide: a stacked image's ring is at most %d", name, c.ring, maxRing))
	}
	switch {
	case c.named && (c.builtin.Openable != nil || c.storage != nil):
		problems = append(problems, fmt.Errorf("the %s column's images come with their own URLs, which it reads from no disk: leave out Disk, Visibility and Openable", name))
	case c.builtin.Openable != nil && c.storage == nil:
		problems = append(problems, fmt.Errorf("the %s column opens its images' files, which it reads from no disk: call Disk", name))
	}
	if c.cells.url != nil && c.builtin.Openable != nil {
		problems = append(problems, fmt.Errorf("the %s column's images open over the page and link to a URL: drop Openable or URLFunc", name))
	}
	if c.cells.url != nil && c.builtin.Decorative != nil {
		problems = append(problems, fmt.Errorf("the %s column links images that are decorative, and a link needs a name: call Alt in place of Decorative", name))
	}
	cell, err := c.cells.state(probe, name)
	problems = append(problems, err)
	image := c.builtin
	image.ColumnBase = base
	if c.newTab {
		image.OpenURLInNewTab = new(true)
	}
	if c.named {
		image.Lazy = new(true)
		shown.computed.Lazy = true
	}

	return bound{base: &image.ColumnBase, label: c.shownLabel(), source: shown, image: true, storage: c.storage, opensImages: c.builtin.Openable != nil, cell: cell, builtin: schema.BuiltinColumn{ImageColumn: &image}}, errors.Join(problems...)
}
