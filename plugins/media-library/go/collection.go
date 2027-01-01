package medialibrary

import (
	"context"
	"fmt"
	"slices"
	"strings"

	spatie "github.com/spatie/laravel-medialibrary-go"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// MediaCollection is one collection of the media of records of the model M,
// as Spatie's Collection defines it, which a [NewMediaUpload] field writes
// and an image column and entry show. Its MIME types and its OnlyKeepLatest limit come
// from the definition, so those rules live in one place. Register the same
// definition in Spatie's profile of the model too, which its conversions and
// its own checks of a file read.
type MediaCollection[M any] struct {
	collection  spatie.Collection
	preview     string
	maxFiles    *int
	maxSize     *int64
	visibility  schema.FileVisibility
	reorderable bool
	imageEditor bool
	existing    bool
	properties  []*MediaProperty
}

// NewMediaCollection returns the collection that collection defines.
func NewMediaCollection[M any](collection spatie.Collection) *MediaCollection[M] {
	return &MediaCollection[M]{collection: collection}
}

// Preview previews each media with its conversion once the conversion
// exists, and with the original before then for an image that the browser
// draws.
func (c *MediaCollection[M]) Preview(conversion string) *MediaCollection[M] {
	c.preview = conversion

	return c
}

// MaxFiles holds at most count media, kept and new together, below the
// definition's own limit.
func (c *MediaCollection[M]) MaxFiles(count int) *MediaCollection[M] {
	c.maxFiles = &count

	return c
}

// MaxSize takes files of at most kilobytes kilobytes of 1,024 bytes, which
// the panel's upload route checks before Spatie's own limit.
func (c *MediaCollection[M]) MaxSize(kilobytes int64) *MediaCollection[M] {
	c.maxSize = &kilobytes

	return c
}

// Visibility serves the media at a URL that anyone may open, or only at a
// link that expires. Without it, a collection on the disk named public is
// public, and one on any other disk is private, as a FileUpload's files are.
func (c *MediaCollection[M]) Visibility(visibility schema.FileVisibility) *MediaCollection[M] {
	c.visibility = visibility

	return c
}

// Reorderable lets the user reorder the media.
func (c *MediaCollection[M]) Reorderable() *MediaCollection[M] {
	c.reorderable = true

	return c
}

// ImageEditor lets the user crop an image, which the media keeps as its own
// manipulation of every conversion, so that the original stays whole.
func (c *MediaCollection[M]) ImageEditor() *MediaCollection[M] {
	c.imageEditor = true

	return c
}

// ExistingMedia lets the user choose among the files of every record, and
// copies the chosen ones to this one. Only the users who may open the Media
// page may, as [MediaUser] answers.
func (c *MediaCollection[M]) ExistingMedia() *MediaCollection[M] {
	c.existing = true

	return c
}

// Properties are the texts that the user gives each media, such as its
// alternative text and its credit.
func (c *MediaCollection[M]) Properties(properties ...*MediaProperty) *MediaCollection[M] {
	c.properties = properties
	declare(properties)

	return c
}

// texts returns the texts with the languages of the panel on ctx.
func (c *MediaCollection[M]) texts(ctx context.Context) (mediaTexts, error) {
	if len(c.properties) == 0 {
		return mediaTexts{}, nil
	}
	plugin, err := settingsOf(ctx)
	if err != nil {
		return mediaTexts{}, err
	}

	return mediaTexts{c.properties, plugin.contentLocales()}, nil
}

// Problems returns what keeps the collection's field from booting.
func (c *MediaCollection[M]) Problems() []string {
	var problems []string
	if c.collection.Name == "" {
		problems = append(problems, "its collection has no name: give Spatie's Collection a Name, such as photos")
	}
	if c.maxFiles != nil && *c.maxFiles < 1 {
		problems = append(problems, fmt.Sprintf("MaxFiles is %d: give it a count of at least 1", *c.maxFiles))
	}
	if c.maxSize != nil && *c.maxSize < 1 {
		problems = append(problems, fmt.Sprintf("MaxSize is %d: give it a size of at least 1 kilobyte", *c.maxSize))
	}

	return append(problems, problemsOf(c.properties)...)
}

func (c *MediaCollection[M]) name() string {
	return c.collection.Name
}

// limit is how many media the collection holds at most, the definition's
// limit or the field's, whichever is lower, and 0 for no limit.
func (c *MediaCollection[M]) limit() int {
	limit := c.collection.OnlyKeepLatest
	if c.maxFiles != nil && (limit == 0 || *c.maxFiles < limit) {
		limit = *c.maxFiles
	}

	return limit
}

// A collection that names types but none of an image's never draws a
// preview.
func (c *MediaCollection[M]) takesImages() bool {
	types := c.collection.AcceptsMIMETypes

	return len(types) == 0 || slices.ContainsFunc(types, isImageType)
}

func (c *MediaCollection[M]) props(texts mediaTexts) MediaUploadProps {
	limit, image := c.limit(), c.takesImages()
	props := MediaUploadProps{
		Collection:        c.collection.Name,
		AcceptedFileTypes: append([]string{}, c.collection.AcceptsMIMETypes...),
		MaxSize:           c.maxSize,
		Image:             image,
		Reorderable:       c.reorderable,
		Editable:          c.imageEditor && image,
		Properties:        texts.props(),
		Languages:         texts.languages(),
		Labels:            mediaUploadLabels(limit == 1),
	}
	if limit > 0 {
		props.MaxFiles = &limit
	}
	if c.preview != "" {
		props.Preview = &c.preview
	}

	return props
}

func (c *MediaCollection[M]) rules() *form.FileRules {
	rules := form.NewFileRules()
	if types := c.collection.AcceptsMIMETypes; len(types) > 0 {
		rules.AcceptedFileTypes(types...)
		if !slices.ContainsFunc(types, func(kind string) bool { return !isImageType(kind) }) {
			rules.Image()
		}
	}
	if c.maxSize != nil {
		rules.MaxSize(*c.maxSize)
	}

	return rules
}

func isImageType(mimeType string) bool {
	return strings.HasPrefix(mimeType, "image/")
}

// mediaOf returns the media of each of records in collection, in their
// order, which one query reads for them all, as Spatie's default store keeps
// them.
func mediaOf[M any](ctx context.Context, records []*M, collection string) ([][]spatie.Media, error) {
	found := make([][]spatie.Media, len(records))
	if len(records) == 0 {
		return found, nil
	}
	owners := make([]string, len(records))
	var kind string
	for at, record := range records {
		owner, err := spatie.OwnerOf(record)
		if err != nil {
			return nil, err
		}
		owners[at], kind = owner.ID, owner.Type
	}
	media, err := model.Query[spatie.Media]().
		WhereEq("owner_type", kind).
		WhereIn("owner_id", owners).
		WhereEq("collection_name", collection).
		OrderBy("order_column").
		OrderBy("id").
		Get(ctx)
	if err != nil {
		return nil, err
	}
	places := make(map[string][]int, len(owners))
	for at, owner := range owners {
		places[owner] = append(places[owner], at)
	}
	for _, m := range media {
		for _, at := range places[m.OwnerID] {
			found[at] = append(found[at], m)
		}
	}

	return found, nil
}
