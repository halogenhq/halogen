package entries

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"

	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/schema"
)

// ImageEntry shows the image at its value's URL, or the images of a list of
// URLs. Each image has Alt as its text alternative, or is Decorative, and
// the panel refuses to boot with neither. An infolist's entry alone, it
// shows on the View page.
type ImageEntry struct {
	entry[*ImageEntry]

	image       schema.ImageEntry
	storage     *files.Storage
	checksFiles bool
	named       func(state entryState) entryState
	problems    []error
}

type entryState = func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error)

// NewImageEntry returns an entry of the column of field, a pointer to a
// field of the probe that holds a URL or a list of them:
//
//	entries.NewImageEntry(&p.Cover).Alt("The post's cover")
func NewImageEntry[V any](field *V) *ImageEntry {
	e := &ImageEntry{}
	e.of(e, e.bindEntry, field)

	return e
}

// NewRelatedImageEntry returns an entry of the images that a plugin's field
// over the record's field keeps in rows of its own, such as the media of a
// collection, which the View page loads through the form's field, for a user
// who sees it. Each image's own name is its text alternative, and a file
// without a picture shows as an icon:
//
//	entries.NewRelatedImageEntry(&m.Photos).Size(40).Square().Wrap()
func NewRelatedImageEntry[I schema.Pictured](field *[]I) *ImageEntry {
	e := &ImageEntry{named: namedImages[I]}
	e.ofRelated(e, e.bindEntry, field)

	return e
}

func namedImages[I schema.Pictured](state entryState) entryState {
	return func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		value, err := state(ctx, record, attributes)
		if err != nil || value == nil {
			return nil, err
		}
		encoded, err := json.Marshal(value)
		if err != nil {
			return nil, err
		}
		var items []I
		if err = json.Unmarshal(encoded, &items); err != nil {
			return nil, err
		}

		return files.NamedImages(ctx, items), nil
	}
}

// Alt sets the text alternative of each image.
func (e *ImageEntry) Alt[T i18n.Words](alt T) *ImageEntry {
	words, key := messages.WordsOf(alt)
	e.image.Alt = &words
	e.setText("alt", key)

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

// Disk reads the images from the disk named disk: the values are paths,
// whose URLs the View page sends. The files of the disk named public have
// public URLs, and any other disk's are signed URLs that expire, unless
// Visibility says otherwise.
func (e *ImageEntry) Disk(disk string) *ImageEntry {
	e.storageOf().Disk = disk

	return e
}

// Visibility sets whether the images have public URLs, or signed URLs that
// last 30 minutes.
func (e *ImageEntry) Visibility(visibility schema.FileVisibility) *ImageEntry {
	e.storageOf().Visibility = visibility

	return e
}

// Openable opens each image over the page, where the user zooms, walks
// through a list's images and downloads them. The server reads the first
// bytes of each file, and one that is no PNG, JPEG, GIF, WebP or AVIF, such
// as an SVG, shows without opening. The panel fails to boot without a Disk or
// a Visibility to read the files from.
func (e *ImageEntry) Openable() *ImageEntry {
	e.image.Openable = new(true)

	return e
}

// CheckFileExistence checks that each image's file is on the entry's disk
// before the View page shows it: a missing file shows as no image, which
// the DefaultURL or the placeholder stands in for, rather than as a broken
// one. Each check is a request to the disk, so the panel fails to boot
// without a Disk or a Visibility to read the files from.
func (e *ImageEntry) CheckFileExistence() *ImageEntry {
	e.checksFiles = true

	return e
}

func (e *ImageEntry) storageOf() *files.Storage {
	if e.storage == nil {
		e.storage = &files.Storage{}
	}

	return e.storage
}

func (e *ImageEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	opens := e.image.Openable != nil
	b.entry.OpensFiles, b.entry.File, b.entry.Files, b.entry.ChecksFiles = opens, true, e.storage, e.checksFiles
	if e.named != nil && b.entry.State != nil {
		b.entry.State = e.named(b.entry.State)
	}
	if e.storage != nil && b.entry.State != nil {
		b.entry.State = urls(*e.storage, e.checksFiles, opens, b.entry.State)
	}
	image := e.image
	image.EntryBase = b.base
	problems := append([]error{err}, e.problems...)
	if image.Alt == nil && image.Decorative == nil && e.named == nil {
		problems = append(problems, fmt.Errorf("the %s entry's images have no text alternative: describe them with Alt, or mark them Decorative", b.entry.Name))
	}
	if !place.Infolist {
		problems = append(problems, fmt.Errorf("the %s entry shows images on the View page: put it in the resource's Infolist", b.entry.Name))
	}
	switch readsFiles := opens || e.checksFiles; {
	case e.named != nil && (readsFiles || e.storage != nil):
		problems = append(problems, fmt.Errorf("the %s entry's images come with their own URLs, which it reads from no disk: leave out Disk, Visibility, Openable and CheckFileExistence", b.entry.Name))
	case e.checksFiles && e.storage == nil:
		problems = append(problems, fmt.Errorf("the %s entry checks its images' files, which it reads from no disk: call Disk", b.entry.Name))
	case opens && e.storage == nil:
		problems = append(problems, fmt.Errorf("the %s entry opens its images' files, which it reads from no disk: call Disk", b.entry.Name))
	}
	if opens {
		problems = append(problems, e.linkProblem(b.entry.Name))
	}

	return e.finish(probe, b, schema.BuiltinComponent{ImageEntry: &image}, joinErrors(problems))
}

// A missing file's path is left out when the entry checks its files.
func urls(storage files.Storage, checks, opens bool, state entryState) entryState {
	missing := func(ctx context.Context, path string) (bool, error) {
		if !checks {
			return false, nil
		}
		return storage.Use(ctx).Missing(ctx, path)
	}
	return func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		if shown, err := storage.IsShown(ctx); !shown || err != nil {
			return nil, err
		}
		value, err := state(ctx, record, attributes)
		if err != nil {
			return nil, err
		}
		if storage.IsPath(ctx) {
			return value, nil
		}
		if value, err = decoded(value); err != nil {
			return nil, err
		}
		if opens {
			return openable(ctx, storage, value, checks)
		}
		switch value := value.(type) {
		case string:
			if value == "" {
				return nil, nil
			}
			if gone, err := missing(ctx, value); gone || err != nil {
				return nil, err
			}
			return storage.URL(ctx, value)
		case []any:
			shown := make([]any, 0, len(value))
			for _, path := range value {
				if path, ok := path.(string); ok && path != "" {
					gone, err := missing(ctx, path)
					if err != nil {
						return nil, err
					}
					if gone {
						continue
					}
					url, err := storage.URL(ctx, path)
					if err != nil {
						return nil, err
					}
					shown = append(shown, url)
				}
			}
			return shown, nil
		}

		return value, nil
	}
}

func decoded(value any) (any, error) {
	encoded, ok := value.(jsontext.Value)
	if !ok {
		return value, nil
	}
	var held any
	err := json.Unmarshal(encoded, &held)

	return held, err
}

func openable(ctx context.Context, storage files.Storage, value any, checks bool) (any, error) {
	images, err := storage.OpenableImages(ctx, pathsOf(value), checks)
	if _, isList := value.([]any); err != nil || isList {
		return images, err
	}
	if len(images) == 0 {
		return nil, nil
	}

	return images[0], nil
}

func pathsOf(value any) []string {
	list, isList := value.([]any)
	if !isList {
		list = []any{value}
	}
	var paths []string
	for _, path := range list {
		if path, ok := path.(string); ok && path != "" {
			paths = append(paths, path)
		}
	}

	return paths
}
