package entries

import (
	"context"
	"fmt"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ImageEntry shows the image at its value's URL, or the images of a list of
// URLs. Each image has Alt as its text alternative, or is Decorative, and
// the panel refuses to boot with neither. An infolist's entry alone, it
// shows on the View page.
type ImageEntry struct {
	entry[*ImageEntry]

	image    schema.ImageEntry
	problems []error
}

// NewImageEntry returns an entry of the column of field, a pointer to a
// field of the probe that holds a URL or a list of them:
//
//	entries.NewImageEntry(&p.Cover).Alt("The post's cover")
func NewImageEntry[V any](field *V) *ImageEntry {
	e := &ImageEntry{}
	e.of(e, e, field)

	return e
}

// Alt sets the text alternative of each image.
func (e *ImageEntry) Alt(alt string) *ImageEntry {
	e.image.Alt = &alt

	return e
}

// Decorative marks the images as decorative, with an empty alt, so
// assistive technology skips them.
func (e *ImageEntry) Decorative() *ImageEntry {
	e.image.Decorative = new(true)

	return e
}

// Circular crops the images to circles.
func (e *ImageEntry) Circular() *ImageEntry {
	e.image.Circular = new(true)

	return e
}

// Square crops the images to squares.
func (e *ImageEntry) Square() *ImageEntry {
	e.image.Square = new(true)

	return e
}

// Size sets the height of each image, in CSS pixels.
func (e *ImageEntry) Size(pixels uint16) *ImageEntry {
	e.image.Size = &pixels

	return e
}

// ImageWidth sets the width of each image, in CSS pixels.
func (e *ImageEntry) ImageWidth(pixels uint16) *ImageEntry {
	e.image.ImageWidth = &pixels

	return e
}

// DefaultURL sets the URL of the image shown for a missing value.
func (e *ImageEntry) DefaultURL(url string) *ImageEntry {
	e.image.DefaultURL = &url

	return e
}

// Stacked overlaps the images of a list.
func (e *ImageEntry) Stacked() *ImageEntry {
	e.image.Stacked = new(true)

	return e
}

// Limit shows images of a list, followed by how many more there are.
func (e *ImageEntry) Limit(images int) *ImageEntry {
	e.image.Limit = new(int64(images))

	return e
}

// Ring sets the width of the ring that sets each stacked image apart, in
// CSS pixels, from 0 to 8.
func (e *ImageEntry) Ring(pixels uint8) *ImageEntry {
	if pixels > 8 {
		e.problems = append(e.problems, fmt.Errorf("a stacked image's ring is at most 8 pixels wide, not %d", pixels))
	}
	e.image.Ring = &pixels

	return e
}

// Overlap sets how far each stacked image overlaps the one before it, in
// CSS pixels.
func (e *ImageEntry) Overlap(pixels uint8) *ImageEntry {
	e.image.Overlap = &pixels

	return e
}

// Wrap wraps the images of a list onto more lines.
func (e *ImageEntry) Wrap() *ImageEntry {
	e.image.Wrap = new(true)

	return e
}

// BindEntry binds the entry over probe in place.
func (e *ImageEntry) BindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	image := e.image
	image.EntryBase = b.base
	problems := append([]error{err}, e.problems...)
	if image.Alt == nil && image.Decorative == nil {
		problems = append(problems, fmt.Errorf("the %s entry's images have no text alternative: describe them with Alt, or mark them Decorative", b.entry.Name))
	}
	if !place.Infolist {
		problems = append(problems, fmt.Errorf("the %s entry shows images on the View page: put it in the resource's Infolist", b.entry.Name))
	}

	return e.finish(probe, b, schema.BuiltinComponent{ImageEntry: &image}, joinErrors(problems))
}
