package halogen

import (
	"context"
	"encoding/json/v2"
	"net/http"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// filePlaces are the places of the files that the API serves of the resource's records, as validation writes them, with
// * for the position in a list of items, as in speakers.*.headshot. A host's own representation has none, since its type
// says all that a program reads.
func (r *resource) filePlaces() []string {
	exposure := r.resolved.exposures[bind.InterfaceAPI]
	if !exposure.Reads || exposure.Represent != nil {
		return nil
	}
	var places []string
	if infolist := r.resolved.entries.infolist; infolist != nil {
		places = entryPlaces(infolist.Entries, "")
	} else {
		places = inputPlaces(r.resolved.inputs, "")
	}
	places = slices.DeleteFunc(places, func(place string) bool {
		field, _, _ := strings.Cut(place, ".")
		return exposure.KeptOut.Holds(field)
	})
	slices.Sort(places)

	return slices.Compact(places)
}

func entryPlaces(entries []bind.Entry, under string) []string {
	var places []string
	for _, entry := range entries {
		if entry.Files != nil {
			places = append(places, under+entry.Name)
			continue
		}
		places = append(places, entryPlaces(entry.Items, under+entry.Name+".*.")...)
	}

	return places
}

func inputPlaces(inputs []bind.Input, under string) []string {
	var places []string
	for _, input := range inputs {
		place := under + input.Field.Column
		if holdsFiles(input) {
			places = append(places, place)
			continue
		}
		if input.Items == nil {
			continue
		}
		if !input.Items.One {
			place += ".*"
		}
		for _, kind := range input.Items.Kinds {
			places = append(places, inputPlaces(kind.Inputs, place+".")...)
		}
	}

	return places
}

// An editor's attachments are part of its text.
func holdsFiles(input bind.Input) bool {
	return input.Upload != nil && input.Content == nil
}

// A heldFile is a file that a record holds, among the values beside it.
type heldFile struct {
	storage files.Storage
	path    string
	names   string
	beside  map[string]any
	// Whether an item or a related record holds it, rather than the record itself.
	nested bool
}

// apiFile downloads the file at place of the record of key, which the framework streams with its ranges, in a sandbox and
// never sniffed.
func (p *panel) apiFile(r *web.Request, place apiPlace, key, at string) *web.Response {
	if r.Method != http.MethodGet && r.Method != http.MethodHead {
		return methodNotAllowed("GET, HEAD")
	}
	call, refused := p.apiCallOf(r, place, bind.OperationRead, "")
	if refused != nil {
		return refused
	}
	file, name, err := call.file(r, key, at)
	if err != nil {
		return web.Fail(err)
	}
	disk := file.storage.Use(r)
	if missing, err := disk.Missing(r, file.path); missing || files.IsMissing(err) {
		return web.Abort(http.StatusNotFound)
	} else if err != nil {
		return web.Fail(err)
	}

	return web.DiskDownload(disk, file.path, name).WithHeader("Cache-Control", apiCacheControl)
}

// file is the file at place of the record of key, with the name that the record keeps of it or "", which the caller reads
// there as read answers it. Any other place is the same 404, whether the field is unknown, hidden or empty.
func (e exposed) file(r *web.Request, key, place string) (heldFile, string, error) {
	r = e.within(r)
	record, err := e.resource.find(r, key)
	if err != nil {
		return heldFile{}, "", err
	}
	if err := e.authorizeView(r, record); err != nil {
		return heldFile{}, "", err
	}
	view, err := e.pages().recordViewOf(r.WithContext(files.ReadingEveryPath(r.Context())), record)
	if err != nil {
		return heldFile{}, "", err
	}
	attributes, err := e.uncomputed(r, record, view.Record)
	if err != nil {
		return heldFile{}, "", err
	}
	values, err := decodedRecord(e.shaped(attributes))
	if err != nil {
		return heldFile{}, "", err
	}
	segments := strings.Split(place, ".")
	var file heldFile
	var ok bool
	if infolist := e.resource.resolved.entries.infolist; infolist != nil {
		// A program that is kept from some fields reads the items as the column holds them.
		file, ok = fileOfEntries(infolist.Entries, values, segments, e.exposure().KeptOut == nil)
	} else {
		file, ok = fileOfInputs(e.resource.resolved.inputs, values, segments)
	}
	if !ok {
		return heldFile{}, "", &web.Error{Status: http.StatusNotFound}
	}
	names, kept := file.beside[file.names]
	// The record keeps the names of its own files whether or not a field shows them.
	if !kept && file.names != "" && !file.nested {
		if names, err = e.fileNames(r, record, file.names); err != nil {
			return heldFile{}, "", err
		}
	}
	name, _ := names.(string)
	if byPath, ok := names.(map[string]any); ok {
		name, _ = byPath[file.path].(string)
	}

	return file, strings.TrimSpace(name), nil
}

func (e exposed) fileNames(ctx context.Context, record any, column string) (any, error) {
	whole, err := wire.Record(record)
	if err != nil {
		return nil, err
	}
	access, err := e.resource.accessOn(ctx, programReader, record)
	if err != nil {
		return nil, err
	}
	access.Hide(whole)
	values, err := decodedRecord(e.shaped(whole))

	return values[column], err
}

func decodedRecord(record schema.ResourceRecord) (map[string]any, error) {
	values := make(map[string]any, len(record))
	for name, value := range record {
		var decoded any
		if err := json.Unmarshal(value, &decoded); err != nil {
			return nil, err
		}
		values[name] = decoded
	}

	return values, nil
}

func fileOfEntries(entries []bind.Entry, values map[string]any, place []string, drawn bool) (heldFile, bool) {
	name, rest := place[0], place[1:]
	for _, entry := range entries {
		if entry.Name != name {
			continue
		}
		if entry.Files != nil {
			if path, ok := pathAt(values[name], rest); ok {
				return heldFile{storage: *entry.Files, path: path, names: entry.FileNames, beside: values}, true
			}
			continue
		}
		if len(rest) < 2 {
			continue
		}
		item, _ := elementAt(values[name], rest[0]).(map[string]any)
		itemDrawn := drawn || len(entry.Relations) > 0
		if itemDrawn {
			item, _ = item["values"].(map[string]any)
		}
		if file, ok := fileOfEntries(entry.Items, item, rest[1:], itemDrawn); ok {
			file.nested = true

			return file, true
		}
	}

	return heldFile{}, false
}

func fileOfInputs(inputs []bind.Input, values map[string]any, place []string) (heldFile, bool) {
	name, rest := place[0], place[1:]
	for _, input := range inputs {
		if input.Field.Column != name {
			continue
		}
		if holdsFiles(input) {
			if path, ok := pathAt(values[name], rest); ok {
				return heldFile{storage: input.Upload.Storage, path: path, names: input.Upload.Names, beside: values}, true
			}
			continue
		}
		if input.Items == nil {
			continue
		}
		item, inner := values[name], rest
		if !input.Items.One {
			if len(rest) == 0 {
				continue
			}
			item, inner = elementAt(item, rest[0]), rest[1:]
		}
		held, _ := item.(map[string]any)
		block := ""
		if input.Items.Blocks {
			block, _ = held["type"].(string)
			held, _ = held["data"].(map[string]any)
		}
		kind, ok := input.Items.Kind(block)
		if !ok || len(inner) == 0 {
			continue
		}
		if file, ok := fileOfInputs(kind.Inputs, held, inner); ok {
			file.nested = true

			return file, true
		}
	}

	return heldFile{}, false
}

func pathAt(value any, rest []string) (string, bool) {
	if _, ok := value.([]any); ok && len(rest) == 1 {
		value, rest = elementAt(value, rest[0]), nil
	}
	path, _ := value.(string)

	return path, path != "" && len(rest) == 0
}

func elementAt(value any, position string) any {
	list, _ := value.([]any)
	at, err := strconv.ParseUint(position, 10, 31)
	if err != nil || int(at) >= len(list) {
		return nil
	}

	return list[at]
}
