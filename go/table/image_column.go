package table

import (
	"errors"
	"fmt"
	"reflect"
	"strings"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// maxRing is the widest ring around a stacked image, in CSS pixels.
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
	ring    int64
}

// NewImageColumn returns a column of the images that field's column holds:
// a URL or a path, or a list of them.
func NewImageColumn[V any](field *V) *ImageColumn {
	c := &ImageColumn{}
	c.column = newColumn(c, field)

	return c
}

// Alt sets the text alternative of each image, such as "Cover": words, or a
// catalog's label, which reads in the request's locale.
func (c *ImageColumn) Alt[T i18n.Words](alt T) *ImageColumn {
	words, key := wordsOf(alt)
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
func (c *ImageColumn) Visibility(visibility form.FileVisibility) *ImageColumn {
	c.storageOf().Visibility = string(visibility)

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
	case !described && !decorative:
		problems = append(problems, fmt.Errorf("the %s column's images have no text alternative: call Alt, or Decorative for images that the row already describes", name))
	case described && decorative:
		problems = append(problems, fmt.Errorf("the %s column's images have a text alternative and are decorative: keep one", name))
	}
	if c.list && shown.computed == nil && !isList(shown.field.Type) {
		problems = append(problems, fmt.Errorf("the %s column shows one image, a %s, which Stacked, Limit, Ring, Overlap and Wrap don't apply to: use a list column", name, shown.field.Type))
	}
	if c.ring > maxRing {
		problems = append(problems, fmt.Errorf("the %s column's ring is %d pixels wide: a stacked image's ring is at most %d", name, c.ring, maxRing))
	}
	image := c.builtin
	image.ColumnBase = base

	return bound{base: &image.ColumnBase, label: c.labelKey, source: shown, image: true, storage: c.storage, builtin: schema.BuiltinColumn{ImageColumn: &image}}, errors.Join(problems...)
}

// isList reports whether a column of type t holds a list, such as a
// []string or a db.JSON[[]string].
func isList(t reflect.Type) bool {
	if t.Kind() == reflect.Pointer {
		t = t.Elem()
	}
	if t.Kind() == reflect.Struct && t.PkgPath() == "go.laravel.com/db" && strings.HasPrefix(t.Name(), "JSON[") {
		if field, ok := t.FieldByName("V"); ok {
			t = field.Type
		}
	}

	return t.Kind() == reflect.Slice || t.Kind() == reflect.Array
}
