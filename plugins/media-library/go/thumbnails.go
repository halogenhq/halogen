package medialibrary

import (
	"context"

	"halogenhq.dev/halogen/entries"
	"halogenhq.dev/halogen/table"
)

const mediaThumbnailsComponent = "MediaThumbnails"

// MediaThumbnailsProps is what the MediaThumbnails element receives as props,
// which resources/js/halogen/media-thumbnails.schema.json describes: nothing
// of its own.
type MediaThumbnailsProps struct{}

// NewMediaThumbnailsEntry returns a View page's entry of the media that the
// form's NewMediaUpload field over field keeps, a custom element of the
// plugin's module, which the page loads through the field, for a user who
// sees the field:
//
//	medialibrary.NewMediaThumbnailsEntry(&m.Photos)
func NewMediaThumbnailsEntry(field *[]MediaItem) *entries.CustomEntry {
	return entries.NewRelatedCustomEntry(field, mediaThumbnailsComponent).Props(MediaThumbnailsProps{})
}

// Thumbnail is a thumbnail of a list's column.
type Thumbnail struct {
	// URL is the collection's preview conversion once it exists, else the
	// original for an image that the browser draws, else nil, for a file's
	// icon.
	URL *string `json:"url"`
	// Name is the media's name, the thumbnail's alternative text.
	Name string `json:"name"`
}

// Thumbnails are the thumbnails of a record's media of one collection, which
// a list's column reads for a page's records with one query.
type Thumbnails[M any] struct {
	collection *MediaCollection[M]
	limit      *int
}

// NewThumbnails returns the thumbnails of collection's media, with its
// preview conversion.
func NewThumbnails[M any](collection *MediaCollection[M]) *Thumbnails[M] {
	return &Thumbnails[M]{collection: collection}
}

// Limit shows a record's first count media alone.
func (t *Thumbnails[M]) Limit(count int) *Thumbnails[M] {
	t.limit = &count

	return t
}

// Load returns the thumbnails of each of records, in their order.
func (t *Thumbnails[M]) Load(ctx context.Context, records []*M) ([][]Thumbnail, error) {
	found, err := mediaOf(ctx, records, t.collection.name())
	if err != nil {
		return nil, err
	}
	links := newLinks(ctx, t.collection.visibility)
	values := make([][]Thumbnail, len(found))
	for at, media := range found {
		if t.limit != nil {
			media = media[:min(len(media), max(*t.limit, 0))]
		}
		thumbnails := make([]Thumbnail, 0, len(media))
		for _, m := range media {
			url, err := links.preview(ctx, m, t.collection.preview)
			if err != nil {
				return nil, err
			}
			thumbnails = append(thumbnails, Thumbnail{URL: url, Name: m.Name})
		}
		values[at] = thumbnails
	}

	return values, nil
}

// NewMediaThumbnailsColumn returns a list's column of thumbnails under name,
// which also gives its default label, a custom element of the plugin's
// module. It reads a page's records with one query and is lazy, as
// Halogen's related columns are, so give it the field's VisibleFor:
//
//	medialibrary.NewMediaThumbnailsColumn("photos", medialibrary.NewThumbnails(photos).Limit(3))
func NewMediaThumbnailsColumn[M any](name string, thumbnails *Thumbnails[M]) *table.CustomColumn {
	return table.NewRelatedCustomColumn[M, []Thumbnail](name, mediaThumbnailsComponent, thumbnails).Props(MediaThumbnailsProps{})
}
