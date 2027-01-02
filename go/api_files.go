package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"net/url"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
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
	for _, list := range r.everyList() {
		for _, image := range list.resolved.list.Images {
			if _, own := ownImage(list, list.resolved.list.Images, image.Name); own {
				places = append(places, image.Name)
			}
		}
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

// Whether the field is a custom one of an action's modal, whose value names the files that it uploaded.
func handsFiles(input bind.Input) bool {
	return input.RelatedUploads != nil && input.RelatedValue == nil
}

// A fileField is a field or an entry that holds files, among the values of a record or of an item.
type fileField struct {
	// at is where the field is in the record, as in speakers.0.headshot, and field whatever the item.
	at, field string
	storage   files.Storage
	// The path that it holds, or the list of them.
	value  any
	names  string
	beside map[string]jsontext.Value
	// Whether an item or a related record holds it, rather than the record itself.
	nested bool
	// Whether an item without a key of its own holds it, as a column's does.
	keyless bool
	// Whether the policy of the related record that holds it keeps it from the user.
	hidden bool
	// The entry that shows it, nil for a form's field.
	entry *bind.Entry
}

// pathAt is the path that place names in the field, "" for none, and whether the place is the field's.
func (f fileField) pathAt(place string) (path string, ok bool) {
	rest, ok := strings.CutPrefix(place, f.at)
	if !ok || rest != "" && (len(rest) == 1 || rest[0] != '.') {
		return "", false
	}
	value := f.value
	if _, isList := value.([]any); isList {
		value = elementAt(value, strings.TrimPrefix(rest, "."))
	} else if rest != "" {
		return "", true
	}
	path, _ = value.(string)

	return path, true
}

// A fileVisitor takes each field that holds files and answers what stands in its place, or nil to leave it.
type fileVisitor func(file fileField) (jsontext.Value, error)

// left has the member of an item go, as one that a write leaves out.
var left = jsontext.Value{}

type filePlace struct {
	at, field       string
	nested, keyless bool
}

func (p filePlace) of(name string) filePlace {
	return filePlace{p.at + name, p.field + name, p.nested, p.keyless}
}

func (p filePlace) item(position int, block string, keyed bool) filePlace {
	at, field := p.at+".", p.field+"."
	if position >= 0 {
		at += strconv.Itoa(position) + "."
	}
	if block != "" {
		field += block + "."
	}

	return filePlace{at, field, true, !keyed}
}

func (visit fileVisitor) file(file fileField, place filePlace, name string, values map[string]jsontext.Value) (bool, error) {
	value, ok := values[name]
	if !ok {
		return false, nil
	}
	if err := json.Unmarshal(value, &file.value); err != nil {
		return false, err
	}
	file.at, file.field, file.nested, file.keyless, file.beside = place.at, place.field, place.nested, place.keyless, values
	shown, err := visit(file)
	if shown == nil || err != nil {
		return false, err
	}
	if len(shown) == 0 {
		delete(values, name)
	} else {
		values[name] = shown
	}

	return true, nil
}

// entries visits the files that values, what entries show, holds. Drawn items have their values in a member of their own.
func (visit fileVisitor) entries(entries []bind.Entry, values map[string]jsontext.Value, under filePlace, drawn bool) (bool, error) {
	changed := false
	for _, entry := range entries {
		place := under.of(entry.Name)
		// What an entry shows of a relationship is always the page's own value.
		drawn := drawn || len(entry.Relations) > 0
		if entry.Files != nil {
			replaced, err := visit.file(fileField{storage: *entry.Files, names: entry.FileNames, entry: &entry}, place, entry.Name, values)
			if err != nil {
				return false, err
			}
			changed = changed || replaced
			continue
		}
		if len(entryPlaces(entry.Items, "")) == 0 {
			continue
		}
		keyed := len(entry.Relations) > 0
		replaced, err := visitItems(values, entry.Name, func(at int, item map[string]jsontext.Value) (bool, error) {
			if !drawn {
				return visit.entries(entry.Items, item, place.item(at, "", keyed), false)
			}
			return visitObject(item, "values", func(shown map[string]jsontext.Value) (bool, error) {
				return visit.entries(entry.Items, shown, place.item(at, "", keyed), true)
			})
		})
		if err != nil {
			return false, err
		}
		changed = changed || replaced
	}

	return changed, nil
}

// inputs visits the files that values, those of a form's fields, holds.
func (visit fileVisitor) inputs(inputs []bind.Input, values map[string]jsontext.Value, under filePlace, viewer upload.Viewer) (bool, error) {
	changed := false
	for _, input := range inputs {
		place := under.of(input.Field.Column)
		if holdsFiles(input) {
			shown, err := viewer.Shows(input.Upload)
			if err != nil {
				return false, err
			}
			replaced, err := visit.file(fileField{storage: input.Upload.Storage, names: input.Upload.Names, hidden: !shown}, place, input.Field.Column, values)
			if err != nil {
				return false, err
			}
			changed = changed || replaced
			continue
		}
		if input.Items == nil || len(inputPlaces([]bind.Input{input}, "")) == 0 {
			continue
		}
		keyed := input.Children != nil
		item := func(at int, item map[string]jsontext.Value) (bool, error) {
			carried := map[string]any{}
			if input.Children != nil && !input.Items.One {
				var key any
				if err := json.Unmarshal([]byte(cmp.Or(string(item[input.Children.Key.Column]), "null")), &key); err != nil {
					return false, err
				}
				carried[input.Children.Key.Column] = key
			}
			ofItem, err := viewer.Of(input.Children, carried)
			if err != nil {
				return false, err
			}
			if !input.Items.Blocks {
				kind, ok := input.Items.Kind("")
				if !ok {
					return false, nil
				}
				return visit.inputs(kind.Inputs, item, place.item(at, "", keyed), ofItem)
			}
			var block string
			if json.Unmarshal(item["type"], &block) != nil {
				return false, nil
			}
			kind, ok := input.Items.Kind(block)
			if !ok {
				return false, nil
			}
			return visitObject(item, "data", func(data map[string]jsontext.Value) (bool, error) {
				return visit.inputs(kind.Inputs, data, place.item(at, block, keyed), ofItem)
			})
		}
		var replaced bool
		var err error
		if input.Items.One {
			replaced, err = visitObject(values, input.Field.Column, func(one map[string]jsontext.Value) (bool, error) { return item(-1, one) })
		} else {
			replaced, err = visitItems(values, input.Field.Column, item)
		}
		if err != nil {
			return false, err
		}
		changed = changed || replaced
	}

	return changed, nil
}

// visitItems visits each object that the list at name holds. What isn't one stays for the write's own checks.
func visitItems(values map[string]jsontext.Value, name string, visit func(at int, item map[string]jsontext.Value) (bool, error)) (bool, error) {
	var items []jsontext.Value
	if values[name].Kind() != '[' || json.Unmarshal(values[name], &items) != nil {
		return false, nil
	}
	changed := false
	for at := range items {
		one := map[string]jsontext.Value{"": items[at]}
		replaced, err := visitObject(one, "", func(item map[string]jsontext.Value) (bool, error) { return visit(at, item) })
		if err != nil {
			return false, err
		}
		items[at], changed = one[""], changed || replaced
	}

	return changed, encodeInto(values, name, items, changed)
}

func visitObject(values map[string]jsontext.Value, name string, visit func(object map[string]jsontext.Value) (bool, error)) (bool, error) {
	var object map[string]jsontext.Value
	if values[name].Kind() != '{' || json.Unmarshal(values[name], &object) != nil {
		return false, nil
	}
	changed, err := visit(object)
	if err != nil {
		return false, err
	}

	return changed, encodeInto(values, name, object, changed)
}

func encodeInto(values map[string]jsontext.Value, name string, value any, changed bool) (err error) {
	if changed {
		values[name], err = json.Marshal(value, json.Deterministic(true))
	}

	return err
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
	file, err := call.file(r, key, at)
	if err != nil {
		return web.Fail(err)
	}
	disk := file.storage.Use(r)
	if missing, err := disk.Missing(r, file.path); missing || files.IsMissing(err) {
		return web.Abort(http.StatusNotFound)
	} else if err != nil {
		return web.Fail(err)
	}

	return web.DiskDownload(disk, file.path, file.name).WithHeader("Cache-Control", apiCacheControl)
}

// A heldFile is a file that a record holds, with the name that the record keeps of it or "".
type heldFile struct {
	storage    files.Storage
	path, name string
}

// file is the file at place of the record of key, which the caller reads there as read answers it, or in a column of the
// list. Any other place is the same 404, whether the field is unknown, hidden or empty.
func (e exposed) file(r *web.Request, key, place string) (heldFile, error) {
	r = e.within(r)
	record, err := e.resource.find(r, key)
	if err != nil {
		return heldFile{}, err
	}
	if err := e.authorizeView(r, record); err != nil {
		return heldFile{}, err
	}
	viewer := e.resource.filesFor(r, record, nil)
	values, err := e.viewed(r.WithContext(files.ReadingEveryPath(r.Context())), record, viewer)
	if err != nil {
		return heldFile{}, err
	}
	var found *heldFile
	declared := false
	_, err = e.visitFiles(values, viewer, func(file fileField) (jsontext.Value, error) {
		path, ok := file.pathAt(place)
		declared = declared || ok
		if found != nil || file.hidden || path == "" {
			return nil, nil
		}
		names, err := e.namesOf(r, record, file)
		found = &heldFile{file.storage, path, names.of(path)}

		return nil, err
	})
	if err == nil && !declared {
		found, err = e.listedFile(r, record, place)
	}
	if err != nil {
		return heldFile{}, err
	}
	if found == nil {
		return heldFile{}, &web.Error{Status: http.StatusNotFound}
	}

	return *found, nil
}

// viewed is what a program reads of record, which the user may view, as the View page shows it.
func (e exposed) viewed(r *web.Request, record any, viewer upload.Viewer) (schema.ResourceRecord, error) {
	view, err := e.pages().recordViewOf(r, record, viewer)
	if err != nil {
		return nil, err
	}
	attributes, err := e.uncomputed(r, record, view.Record)
	if err != nil {
		return nil, err
	}

	return e.shaped(attributes), nil
}

func (e exposed) visitFiles(values schema.ResourceRecord, viewer upload.Viewer, visit fileVisitor) (bool, error) {
	if infolist := e.resource.resolved.entries.infolist; infolist != nil {
		// A program that is kept from some fields reads the items as the column holds them.
		return visit.entries(infolist.Entries, values, filePlace{}, e.exposure().KeptOut == nil)
	}

	return visit.inputs(e.resource.resolved.inputs, values, filePlace{}, viewer)
}

// fileNames are the names that a record keeps of its files: one, or each by its path.
type fileNames struct{ value any }

func (n fileNames) of(path string) string {
	name, _ := n.value.(string)
	if byPath, ok := n.value.(map[string]any); ok {
		name, _ = byPath[path].(string)
	}

	return strings.TrimSpace(name)
}

func (e exposed) namesOf(ctx context.Context, record any, file fileField) (fileNames, error) {
	if file.names == "" {
		return fileNames{}, nil
	}
	encoded, kept := file.beside[file.names]
	// The record keeps the names of its own files whether or not a field shows them.
	if !kept && !file.nested {
		whole, err := wire.Record(record)
		if err != nil {
			return fileNames{}, err
		}
		access, err := e.resource.accessOn(ctx, programReader, record)
		if err != nil {
			return fileNames{}, err
		}
		access.Hide(whole)
		encoded = e.shaped(whole)[file.names]
	}
	if len(encoded) == 0 {
		return fileNames{}, nil
	}
	var names fileNames
	err := json.Unmarshal(encoded, &names.value)

	return names, err
}

// listedFile is the file at place in an image column of one of the lists, which shows the record's own column.
func (e exposed) listedFile(ctx context.Context, record any, place string) (*heldFile, error) {
	name, _, _ := strings.Cut(place, ".")
	for _, list := range e.resource.everyList() {
		image, ok := ownImage(list, list.resolved.list.Images, name)
		if !ok {
			continue
		}
		if list.lens != nil {
			if allowed, err := list.lens.visibleFor.Allows(ctx); err != nil {
				return nil, err
			} else if !allowed {
				continue
			}
		}
		seen, err := list.tableFor(ctx)
		if err != nil {
			return nil, err
		}
		if _, ok := ownImage(list, seen.list.Images, name); !ok || e.exposure().KeptOut.Holds(name) {
			continue
		}
		whole, err := wire.Record(record)
		if err != nil {
			return nil, err
		}
		column := fileField{at: name}
		if err := json.Unmarshal(whole[name], &column.value); err != nil {
			return nil, err
		}
		if path, _ := column.pathAt(place); path != "" {
			return &heldFile{storage: image.Storage, path: path}, nil
		}
	}

	return nil, nil
}

// ownImage is the image column of that name whose paths a column of the record holds, rather than a related record or a
// function.
func ownImage(list *resource, images []bind.ImageColumn, name string) (bind.ImageColumn, bool) {
	at := slices.IndexFunc(images, func(image bind.ImageColumn) bool { return image.Name == name })
	if _, own := bind.ColumnField(list.modelType(), name); at < 0 || !own {
		return bind.ImageColumn{}, false
	}

	return images[at], true
}

// linkFiles puts in place of each path that attributes holds the file's address: its public URL, or for a private one,
// where the API serves it, under base.
func (e exposed) linkFiles(r *web.Request, record any, attributes schema.ResourceRecord, viewer upload.Viewer, base string) error {
	// Two entries may show the same files.
	linked := map[string]bool{}
	_, err := e.visitFiles(attributes, viewer, func(file fileField) (jsontext.Value, error) {
		if linked[file.at] {
			return nil, nil
		}
		linked[file.at] = true
		if file.hidden {
			return jsontext.Value("null"), nil
		}
		shown, err := e.linked(r, record, file, base)
		if err != nil {
			return nil, err
		}
		return json.Marshal(shown)
	})

	return err
}

// fileAddress is the address of the file at a position of paths, those that the field holds.
func fileAddress(ctx context.Context, file fileField, paths []string, at int, base string) (string, error) {
	if file.storage.IsPublic() {
		return file.storage.URL(ctx, paths[at])
	}
	place := file.at
	if _, isList := file.value.([]any); isList {
		place += "." + strconv.Itoa(at)
	}

	return base + "/" + apiFiles + "/" + url.PathEscape(place), nil
}

func (e exposed) linked(r *web.Request, record any, file fileField, base string) (any, error) {
	paths, one, ok := pathsIn(file.value)
	lists := file.entry != nil && file.entry.ListsDetails
	if !ok && !lists {
		return file.value, nil
	}
	shown := []any{}
	if lists {
		names, err := e.namesOf(r, record, file)
		if err != nil {
			return nil, err
		}
		var named []files.Named
		var positions []int
		for i, path := range paths {
			if path != "" {
				named, positions = append(named, files.Named{Path: path, Name: names.of(path)}), append(positions, i)
			}
		}
		details, err := file.storage.AllDetails(r, named)
		if err != nil {
			return nil, err
		}
		for i, held := range details {
			if held.DownloadURL != nil && !file.storage.IsPublic() {
				link, err := fileAddress(r, file, paths, positions[i], base)
				if err != nil {
					return nil, err
				}
				held.DownloadURL, held.ExpiresAt = &link, nil
				if held.URL != nil {
					held.URL = &link
				}
			}
			shown = append(shown, held)
		}
		return shown, nil
	}
	for i, path := range paths {
		if path == "" {
			continue
		}
		if file.entry != nil && file.entry.ChecksFiles {
			if gone, err := file.storage.Use(r).Missing(r, path); err != nil {
				return nil, err
			} else if gone {
				continue
			}
		}
		link, err := fileAddress(r, file, paths, i, base)
		if err != nil {
			return nil, err
		}
		shown = append(shown, link)
	}
	switch {
	case !one:
		return shown, nil
	case len(shown) == 0:
		return nil, nil
	}

	return shown[0], nil
}

// pathsIn are the paths of a field's value, and whether it holds one rather than a list.
func pathsIn(value any) (paths []string, one, ok bool) {
	switch value := value.(type) {
	case string:
		return []string{value}, true, true
	case []any:
		paths = make([]string, len(value))
		for i, held := range value {
			paths[i], _ = held.(string)
		}
		return paths, false, true
	}

	return nil, false, false
}

// takeLinks puts the path back in place of each address that linkFiles gave of the record of key, in the lists of
// values, which a program sends. It compares whole texts within a field and reads no address, so any other text stays
// for the write to refuse. A file that the user may not view is null in the answer, so its null leaves it as it is.
func (e exposed) takeLinks(r *web.Request, key string, values map[string]jsontext.Value, base string) error {
	inputs := e.resource.resolved.inputs
	if !e.reads() || e.exposure().Represent != nil || !slices.ContainsFunc(inputs, func(input bind.Input) bool {
		_, sent := values[input.Field.Column]
		return sent && !holdsFiles(input) && len(inputPlaces([]bind.Input{input}, "")) > 0
	}) {
		return nil
	}
	// The write reads its own copy, and this one loads what the View page shows.
	record, err := e.resource.find(r, key)
	if err != nil {
		return err
	}
	if allowed, err := isAllowed(e.authorizeView(r, record)); err != nil || !allowed {
		return err
	}
	viewer := e.resource.filesFor(r, record, nil)
	held, err := e.viewed(r.WithContext(files.ReadingEveryPath(r.Context())), record, viewer)
	if err != nil {
		return err
	}
	given, withheld := map[string]map[string]string{}, map[string]bool{}
	if _, err := e.visitFiles(held, viewer, func(file fileField) (jsontext.Value, error) {
		paths, _, _ := pathsIn(file.value)
		for i, path := range paths {
			if path == "" {
				continue
			}
			if file.hidden {
				withheld[file.field] = true
				continue
			}
			link, err := fileAddress(r, file, paths, i, base)
			if err != nil {
				return nil, err
			}
			if given[file.field] == nil {
				given[file.field] = map[string]string{}
			}
			given[file.field][link] = path
		}
		return nil, nil
	}); err != nil {
		return err
	}
	var invalid validation.Errors
	if _, err := fileVisitor(func(file fileField) (jsontext.Value, error) {
		if !file.nested {
			return nil, nil
		}
		switch value := file.value.(type) {
		case nil:
			switch {
			case !file.hidden:
			case !file.keyless:
				return left, nil
			case withheld[file.field]:
				invalid.Add(file.at, "A file that you may not view reads as `null`, so this write can't tell whether the item keeps its file. Leave the list out, or change it in the panel.")
			}
		case string:
			if path, ok := given[file.field][value]; ok {
				return json.Marshal(path)
			}
		case []any:
			for i, sent := range value {
				if link, ok := sent.(string); ok {
					value[i] = cmp.Or(given[file.field][link], link)
				}
			}
			return json.Marshal(value)
		}
		return nil, nil
	}).inputs(inputs, values, filePlace{}, viewer); err != nil {
		return err
	}
	if len(invalid) > 0 {
		return &web.InputError{Fields: invalid}
	}

	return nil
}

func elementAt(value any, position string) any {
	list, _ := value.([]any)
	at, err := strconv.ParseUint(position, 10, 31)
	if err != nil || int(at) >= len(list) {
		return nil
	}

	return list[at]
}
