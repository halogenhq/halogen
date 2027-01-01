package entries

import (
	"context"
	"encoding/json/jsontext"
	"errors"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

// FileEntry lists the files whose paths a column holds, each with its name,
// type and size, as a form.FileUpload stores them. An image, a PDF, audio and
// video open over the page, and any other file downloads. The server tells
// them apart by each file's first bytes, never by its name, so each file
// costs a read of its disk.
//
//	entries.NewFileEntry(&p.Slides).Disk("local").FileNames(&p.SlideNames)
//
// It shows on the View page, whose policy the user has passed.
type FileEntry struct {
	entry[*FileEntry]

	storage  *files.Storage
	names    any
	isLoaded bool
}

// EntryFile is a file that the load of a [NewLoadedFileEntry] answers with:
// its Path on the entry's disk, and the Name that it shows and downloads under,
// or "" for the path's last segment.
type EntryFile struct {
	Path string
	Name string
}

// NewFileEntry returns an entry that lists the files of the column of field,
// a pointer to a field of the probe that holds a file's path or a list of
// them.
func NewFileEntry[V any](field *V) *FileEntry {
	e := &FileEntry{}
	e.of(e, e.bindEntry, field)

	return e
}

// NewLoadedFileEntry returns an entry that lists the files that load reads for
// the record, under name, which also gives the default label: files that rows
// of their own keep, such as an invoice's documents, newest first. load takes
// the key that key gives the record and answers a map from it to its files, as
// [NewLoadedTextEntry]'s does. A record whose key the map lacks shows none:
//
//	entries.NewLoadedFileEntry("documents", func(o *models.Order) int64 { return o.ID }, documents.OfOrders).Disk("local")
func NewLoadedFileEntry[M any, K comparable](name string, key func(record *M) K, load func(ctx context.Context, keys []K) (map[K][]EntryFile, error)) *FileEntry {
	e := &FileEntry{isLoaded: true}
	ofLoaded(&e.entry, e, e.bindEntry, name, key, load)

	return e
}

// Disk reads the files from the disk named disk. The files of the disk named
// public have public URLs, and any other disk's are signed URLs that last 30
// minutes, unless Visibility says otherwise.
func (e *FileEntry) Disk(disk string) *FileEntry {
	e.storageOf().Disk = disk

	return e
}

// Visibility sets whether the files are public or private. An entry with a
// Visibility and no Disk reads the files from the default disk.
func (e *FileEntry) Visibility(visibility schema.FileVisibility) *FileEntry {
	e.storageOf().Visibility = visibility

	return e
}

// FileNames shows and downloads the files under the names they had on the
// user's computer, which form.FileUpload's StoreFileNamesIn keeps in field, a
// pointer to a field of the probe: one file's name, or a list's names by path.
// Without them, a file shows under the last segment of its path.
func (e *FileEntry) FileNames[V any](field *V) *FileEntry {
	e.names = field

	return e
}

func (e *FileEntry) storageOf() *files.Storage {
	if e.storage == nil {
		e.storage = &files.Storage{}
	}

	return e.storage
}

func (e *FileEntry) bindEntry(probe *bind.Probe, place bind.EntryPlace) (schema.Component, func(ctx context.Context) (map[string]any, error), error) {
	b, err := e.bind(probe, place)
	if err != nil && b.entry.Name == "" {
		return schema.Component{}, nil, err
	}
	problems := []error{err}
	column := ""
	if e.isLoaded && e.names != nil {
		problems = append(problems, fmt.Errorf("the %s entry names its files in its load: drop its FileNames", b.entry.Name))
	} else if e.names != nil {
		names, err := probe.Resolve(e.names)
		switch {
		case err != nil:
			problems = append(problems, fmt.Errorf("the %s entry's FileNames: %w", b.entry.Name, err))
		case bind.IsList(b.field) && !bind.IsNames(names.Type), !bind.IsList(b.field) && bind.ValueType(names.Type).Kind() != reflect.String:
			problems = append(problems, fmt.Errorf("the %s entry's FileNames reads the %s column, a %s: a list of files keeps its names in a map by path, and one file in a text", b.entry.Name, names.Column, names.Type))
		default:
			column = names.Column
		}
	}
	if e.storage == nil {
		problems = append(problems, fmt.Errorf("the %s entry lists files that it reads from no disk: call Disk", b.entry.Name))
	} else if b.entry.State != nil && e.isLoaded {
		b.entry.State = loadedDetails(*e.storage, b.entry.State)
	} else if b.entry.State != nil {
		b.entry.State = fileDetails(*e.storage, column, b.entry.State)
	}
	if !place.Infolist {
		problems = append(problems, fmt.Errorf("the %s entry shows files on the View page: put it in the resource's Infolist", b.entry.Name))
	}
	b.entry.OpensFiles, b.entry.File, b.entry.ListsDetails = true, true, true
	b.entry.Files, b.entry.FileNames = e.storage, column
	problems = append(problems, e.linkProblem(b.entry.Name))

	return e.finish(probe, b, schema.BuiltinComponent{FileEntry: &schema.FileEntry{EntryBase: b.base}}, errors.Join(problems...))
}

func loadedDetails(storage files.Storage, state func(context.Context, any, schema.ResourceRecord) (any, error)) func(context.Context, any, schema.ResourceRecord) (any, error) {
	return func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		if shown, err := storage.IsShown(ctx); !shown || err != nil {
			return []schema.FileDetails{}, err
		}
		value, err := state(ctx, record, attributes)
		if err != nil {
			return nil, err
		}
		loaded, _ := value.([]EntryFile)
		paths, named := make([]any, len(loaded)), make([]files.Named, len(loaded))
		for i, file := range loaded {
			paths[i], named[i] = file.Path, files.Named{Path: file.Path, Name: file.Name}
		}
		if storage.IsPath(ctx) {
			return paths, nil
		}

		return storage.AllDetails(ctx, named)
	}
}

func fileDetails(storage files.Storage, names string, state func(context.Context, any, schema.ResourceRecord) (any, error)) func(context.Context, any, schema.ResourceRecord) (any, error) {
	return func(ctx context.Context, record any, attributes schema.ResourceRecord) (any, error) {
		if shown, err := storage.IsShown(ctx); !shown || err != nil {
			return []schema.FileDetails{}, err
		}
		value, err := state(ctx, record, attributes)
		if err != nil || storage.IsPath(ctx) {
			return value, err
		}
		if value, err = decoded(value); err != nil {
			return nil, err
		}
		var kept any
		if raw := attributes[names]; len(raw) > 0 {
			if kept, err = decoded(jsontext.Value(raw)); err != nil {
				return nil, err
			}
		}
		paths := pathsOf(value)
		named := make([]files.Named, len(paths))
		for i, path := range paths {
			named[i].Path = path
			switch kept := kept.(type) {
			case string:
				named[i].Name = kept
			case map[string]any:
				named[i].Name, _ = kept[path].(string)
			}
		}

		return storage.AllDetails(ctx, named)
	}
}
