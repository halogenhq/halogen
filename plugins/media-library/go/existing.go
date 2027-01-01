package medialibrary

import (
	"context"
	"errors"
	"io/fs"
	"slices"
	"strings"

	"github.com/google/uuid"
	spatie "github.com/spatie/laravel-medialibrary-go"
	"go.laravel.com/lang"
	"go.laravel.com/model"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/schema"
)

// One more than the field's window shows, which then says that there are
// more.
const mostFound = 51

// Search returns the newest files that match search by their names, for a
// field with ExistingMedia: those that the collection takes, for a user who
// may choose them.
func (c *MediaCollection[M]) Search(ctx context.Context, search string) ([]schema.SelectOption, error) {
	return c.options(ctx, func(media *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
		if search == "" {
			return media
		}
		return media.WhereGroup(func(q *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
			return q.WhereContains("name", search).OrWhereGroup(func(q *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
				return q.WhereContains("file_name", search)
			})
		})
	})
}

// Labels returns the files whose media's UUIDs are keys, as Search does.
func (c *MediaCollection[M]) Labels(ctx context.Context, keys []string) ([]schema.SelectOption, error) {
	return c.options(ctx, func(media *model.Builder[spatie.Media]) *model.Builder[spatie.Media] {
		return media.WhereIn("uuid", uuidsOf(keys))
	})
}

func (c *MediaCollection[M]) options(ctx context.Context, narrow func(*model.Builder[spatie.Media]) *model.Builder[spatie.Media]) ([]schema.SelectOption, error) {
	options := []schema.SelectOption{}
	if may, err := c.mayChoose(ctx); err != nil || !may {
		return options, err
	}
	media := narrow(model.Query[spatie.Media]())
	if types := c.collection.AcceptsMIMETypes; len(types) > 0 {
		media = media.WhereIn("mime_type", types)
	}
	if c.maxSize != nil {
		media = media.Where("size", "<=", *c.maxSize*1024)
	}
	found, err := media.OrderByDesc("id").Limit(mostFound).Get(ctx)
	if err != nil {
		return nil, err
	}
	// Not the field's own visibility, since these are the files of other
	// collections.
	links := newLinks(ctx, "")
	texts, err := c.texts(ctx)
	if err != nil {
		return nil, err
	}
	for _, m := range found {
		preview, err := links.preview(ctx, m, c.preview)
		if err != nil {
			return nil, err
		}
		option := schema.SelectOption{Value: canonical(m.UUID), Label: m.Name, Description: &m.FileName, Image: preview}
		if !texts.isEmpty() {
			option.Props = textsValue(m, texts)
		}
		options = append(options, option)
	}

	return options, nil
}

// mayChoose reports whether the user on ctx may choose among the files of
// every record, as on the Media page.
func (c *MediaCollection[M]) mayChoose(ctx context.Context) (bool, error) {
	if !c.existing {
		return false, nil
	}
	plugin, err := settingsOf(ctx)
	if err != nil {
		return false, err
	}

	return plugin.opensMediaPage(ctx)
}

// sources returns the media that items copy, by their UUIDs, for a user who
// may choose them.
func (c *MediaCollection[M]) sources(ctx context.Context, items []MediaItem) (map[string]spatie.Media, error) {
	var chosen []string
	for _, item := range items {
		if item.Existing != "" {
			chosen = append(chosen, item.Existing)
		}
	}
	ids := uuidsOf(chosen)
	if len(ids) == 0 {
		return nil, nil
	}
	if may, err := c.mayChoose(ctx); err != nil || !may {
		return nil, err
	}
	found, err := model.Query[spatie.Media]().WhereIn("uuid", ids).Get(ctx)
	if err != nil {
		return nil, err
	}
	sources := make(map[string]spatie.Media, len(found))
	for _, m := range found {
		sources[canonical(m.UUID)] = m
	}

	return sources, nil
}

// refusal returns why the collection doesn't take source, or nothing. One
// that isn't found reads as one that the user may not choose.
func (c *MediaCollection[M]) refusal(ctx context.Context, source spatie.Media, found bool) string {
	types := c.collection.AcceptsMIMETypes
	switch {
	case !found:
		return lang.Get(ctx, "The file is gone, or isn't one that you may choose.")
	case len(types) > 0 && !slices.Contains(types, source.MIMEType):
		return lang.Get(ctx, "The collection doesn't take this type of file.")
	case c.maxSize != nil && source.Size > *c.maxSize*1024:
		return lang.Get(ctx, "The file is larger than the media library takes.")
	}

	return ""
}

// copy copies source's file to owner's collection with its custom properties
// and item's texts, and names one that can't be copied at at. Its conversions
// are the collection's, so Spatie makes them again.
func (c *MediaCollection[M]) copy(ctx context.Context, library *spatie.Library, owner spatie.Owner, source spatie.Media, found bool, item MediaItem, order int64, save *form.Save, at string) error {
	if problem := c.refusal(ctx, source, found); problem != "" {
		return refusedAt(at, problem)
	}
	manipulations := map[string][]spatie.Manipulation(source.Manipulations)
	if item.Crop != nil {
		manipulations = cropped(manipulations, item.Crop)
	}
	texts, err := c.texts(ctx)
	if err != nil {
		return err
	}
	custom := map[string]any(source.CustomProperties)
	if !texts.isEmpty() {
		custom = texts.apply(custom, source.MIMEType, item.sent())
	}
	// Not the library's own Copy, which reads the media again, and this save
	// may have deleted it.
	adder := library.AddMediaFromDisk(owner, source.OriginalPath, source.Disk).PreservingOriginal().
		UsingFileName(source.FileName).UsingName(strings.TrimSpace(item.Name)).SetOrder(order).
		WithCustomProperties(custom).WithManipulations(manipulations)
	err = c.store(ctx, adder, save, at)
	if errors.Is(err, fs.ErrNotExist) {
		return refusedAt(at, c.refusal(ctx, spatie.Media{}, false))
	}

	return err
}

func uuidsOf(texts []string) []string {
	ids := make([]string, 0, len(texts))
	for _, text := range texts {
		if id, err := uuid.Parse(text); err == nil {
			ids = append(ids, id.String())
		}
	}

	return ids
}
