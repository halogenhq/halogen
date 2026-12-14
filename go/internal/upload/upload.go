// Package upload settles the files of a form's fields that take uploads:
// where a field sits in a form, the URLs of the files that a record holds,
// and the save that copies each upload that a token stands for to its
// field's disk and deletes the files that the record no longer holds once
// the write commits.
package upload

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"net/http"
	"reflect"
	"slices"
	"strconv"
	"strings"

	"go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/richcontent"
	"halogenhq.dev/halogen/schema"
)

// FieldAt returns the field at path among inputs, a form's or a
// modal's, that takes uploads, such as cover, a repeater item's
// speakers.headshot or a builder block's sections.sponsor.logo, which the
// user on ctx may write on operation's page: a 404 when path names no such
// field, and a 403 when the user may not change it, or the list that holds
// it.
func FieldAt(ctx context.Context, inputs []bind.Input, path string, operation schema.Operation) (bind.Input, error) {
	owner, field, ok := locateField(inputs, path, operation)
	if !ok || field.Upload == nil {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return bind.Input{}, err
	}
	if access.IsLocked(owner.Field.Column) || !owner.Writes(operation) || !field.Writes(operation) {
		return bind.Input{}, web.Errorf(http.StatusForbidden, "This action is unauthorized.")
	}

	return field, nil
}

// locateField returns the field at path among inputs, through the items of
// their lists: a field of the form's own, or one of a repeater's items,
// list.field, or of a builder's blocks of one type, list.block.field, and
// the form's own field that holds it.
func locateField(inputs []bind.Input, path string, operation schema.Operation) (owner, field bind.Input, found bool) {
	head, rest, nested := strings.Cut(path, ".")
	owner, found = InputAt(inputs, head, operation)
	field = owner
	for found && nested {
		if field.Items == nil {
			return owner, field, false
		}
		block := ""
		if field.Items.Blocks {
			if block, rest, nested = strings.Cut(rest, "."); !nested {
				return owner, field, false
			}
		}
		kind, ok := field.Items.Kind(block)
		if !ok {
			return owner, field, false
		}
		head, rest, nested = strings.Cut(rest, ".")
		field, found = InputAt(kind.Inputs, head, operation)
	}

	return owner, field, found
}

// InputAt returns the field of inputs whose column is column, the one that
// operation writes when two share it.
func InputAt(inputs []bind.Input, column string, operation schema.Operation) (bind.Input, bool) {
	found, ok := bind.Input{}, false
	for _, input := range inputs {
		if input.Field.Column != column {
			continue
		}
		if input.Writes(operation) {
			return input, true
		}
		if !ok {
			found, ok = input, true
		}
	}

	return found, ok
}

// TakesUploads reports whether input takes uploads, or a field of its
// items does.
func TakesUploads(input bind.Input) bool {
	if input.Upload != nil {
		return true
	}
	if input.Items == nil {
		return false
	}
	for _, kind := range input.Items.Kinds {
		if slices.ContainsFunc(kind.Inputs, TakesUploads) {
			return true
		}
	}

	return false
}

// FileURLs returns the URLs of the files that attributes holds in the
// fields of inputs that take uploads, and in those of their lists' items,
// by the path of their field, such as cover, speakers.headshot or
// sections.sponsor.logo, and then by the file's path, which the edit and
// View pages preview them with. A private file has a URL only when canView
// says that the user may view the record: the edit page requires only that
// they may update it.
func FileURLs(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	values := map[string]any{}
	var lists []bind.Input
	held := map[string]*heldFiles{}
	for _, input := range inputs {
		raw, ok := attributes[input.Field.Column]
		if !ok || !TakesUploads(input) {
			continue
		}
		value := decoded(raw)
		if input.Upload == nil {
			values[input.Field.Column] = value
			lists = append(lists, input)
			continue
		}
		if err := hold(ctx, held, input, input.Field.Column, value, nil); err != nil {
			return nil, err
		}
	}
	if err := holdItems(ctx, held, lists, values, ""); err != nil {
		return nil, err
	}
	urls := schema.FileURLs{}
	for path, files := range held {
		if !canView && !files.upload.Storage.IsPublic() {
			continue
		}
		for _, stored := range files.paths {
			url, err := files.upload.Storage.URL(ctx, stored)
			if err != nil {
				return nil, err
			}
			if urls[path] == nil {
				urls[path] = map[string]string{}
			}
			urls[path][stored] = url
		}
	}

	return urls, nil
}

// decoded returns value, JSON, decoded, or nil when it is none.
func decoded(value jsontext.Value) any {
	var held any
	if len(value) > 0 {
		_ = json.Unmarshal(value, &held)
	}

	return held
}

// Paths returns the paths or tokens that value, a file field's JSON value,
// holds: none for null or an empty text, one for a text, and each of a
// list's, or false for any other value, with whether it holds one text.
func Paths(value jsontext.Value) (paths []string, one, ok bool) {
	held := decoded(value)
	_, one = held.(string)
	paths, ok = filePaths(held)

	return paths, one, ok
}

// filePaths returns the paths or tokens that value, a file field's decoded
// JSON value, holds: none for null or an empty text, one for a text, and
// each of a list's, or false for any other value.
func filePaths(value any) ([]string, bool) {
	switch value := value.(type) {
	case nil:
		return nil, true
	case string:
		if value == "" {
			return nil, true
		}
		return []string{value}, true
	case []any:
		paths := make([]string, 0, len(value))
		for _, item := range value {
			path, ok := item.(string)
			if !ok {
				return nil, false
			}
			paths = append(paths, path)
		}
		return paths, true
	}

	return nil, false
}

// fileIDs returns the paths and tokens of the files that value, the decoded
// JSON value of input, a field that takes uploads, holds: an editor's
// attachments, whose Markdown holds a stored image by its URL under base, or
// a file field's paths, or false when it holds something else.
func fileIDs(input bind.Input, value any, base string) ([]string, bool) {
	if input.Content != nil {
		return richcontent.Attachments(input.Content.Format, value, base), true
	}

	return filePaths(value)
}

// attachmentBase returns the URL of the root of a Markdown editor's
// attachments' disk, which the Markdown holds its stored images under, or
// "" for any other field.
func attachmentBase(ctx context.Context, input bind.Input) (string, error) {
	if input.Content == nil || input.Content.Format != richcontent.FormatMarkdown {
		return "", nil
	}
	url, err := input.Upload.Storage.URL(ctx, "_")
	if err != nil {
		return "", err
	}

	return strings.TrimSuffix(url, "_"), nil
}

// File is a file on a disk.
type File struct {
	Storage files.Storage
	Path    string
}

// Stored is the files that a save, or an action's run, stored: once it
// commits, it deletes the uploads it took, but those of a collaborative
// document, whose draft holds their tokens until settleAttachments settles
// it, and the files that the record no longer holds; when it fails before
// anything could hold the copies it made, it deletes them, and the uploads
// stay for the user to save again.
type Stored struct {
	uploads  []File
	stored   []File
	replaced []File
	// held is whether the database may hold the stored files whatever comes
	// after: a write reached it outside a transaction that the failure rolls
	// back.
	held bool
}

// Hold marks the stored files as ones that the database may hold from now
// on, unless the write on ctx runs in a transaction that Halogen opened for
// it, which its failure rolls back.
func (s *Stored) Hold(ctx context.Context) {
	if s != nil && !rollsBack(ctx) {
		s.held = true
	}
}

// Settle commits the files once the outermost transaction of ctx commits,
// when err, the save's outcome, is nil or comes after the database took
// them, or else deletes the copies, and returns err. A commit that never
// comes leaves the copies where they are, since nothing tells of a rollback.
func (s *Stored) Settle(ctx context.Context, err error) error {
	if s == nil {
		return err
	}
	if err != nil && !s.held {
		DeleteAll(ctx, s.stored)
		return err
	}
	committed := db.AfterCommit(ctx, func(ctx context.Context) error {
		DeleteAll(ctx, slices.Concat(s.uploads, s.replaced))
		return nil
	})
	if err != nil {
		return err
	}

	return committed
}

// writeTransaction is the key of the context of a transaction that Halogen
// opened around a write, which the write's failure rolls back.
type writeTransaction struct{}

// InWriteTransaction runs write in a transaction whose failure rolls back
// what write did, with the context that says so.
func InWriteTransaction(ctx context.Context, write func(ctx context.Context) error) error {
	return db.Transaction(ctx, func(ctx context.Context) error {
		return write(context.WithValue(ctx, writeTransaction{}, true))
	})
}

// rollsBack reports whether ctx is inside a transaction that Halogen opened
// around a write, which the write's failure rolls back.
func rollsBack(ctx context.Context) bool {
	inside, _ := ctx.Value(writeTransaction{}).(bool)

	return inside
}

// DeleteAll deletes each file, and reports a file that it can't delete, as
// the save that settles them already happened.
func DeleteAll(ctx context.Context, all []File) {
	for _, file := range all {
		if err := file.Storage.Use(ctx).Delete(ctx, file.Path); err != nil {
			laravel.Report(ctx, err)
		}
	}
}

// StoreForm stores the uploads that written, the fields that a save or a
// run writes, submit in the struct that scratch points to, the record's or
// the input's, and those of their lists' items, for target, and puts the
// stored paths in place of their tokens. stored holds the record being
// edited by column, nil on a create.
//
// A field's value is null, the paths that the record holds for it already,
// which stay, and the tokens of the uploads that this session made for the
// field within their day; an editor's attachments are the images of its
// content. Anything else, such as another record's path, is a 422 under the
// field's path, an item's as speakers.1.headshot, before anything is stored.
// The upload that a token stands for must still wait, and pass the field's
// rules, in case they changed. The save copies each upload to the field's
// disk and directory, under a name of its own, and the files that the
// record no longer holds go once it commits. A token binds to the field's
// path, so an item's field takes only the uploads made for that field of
// that list, as speakers.headshot, and a builder's for its type of block, as
// sections.sponsor.logo. With StoreFileNamesIn, the names column, a field
// that names finds, holds the names that the files had on the user's
// computer, from the record and the uploads, never from the input, and
// written then holds it.
func StoreForm(req *web.Request, target files.Target, written []bind.Input, names func(column string) (bind.Input, bool), scratch reflect.Value, stored schema.ResourceRecord) (*Stored, []bind.Input, error) {
	if !slices.ContainsFunc(written, TakesUploads) {
		return nil, written, nil
	}
	s := newSettling(req, target)
	values := map[string]any{}
	var lists []bind.Input
	for _, input := range written {
		if !TakesUploads(input) {
			continue
		}
		column := input.Field.Column
		value, err := plain(scratch.Elem().FieldByIndex(input.Field.Index).Interface())
		if err != nil {
			return nil, written, err
		}
		values[column] = value
		if input.Upload == nil {
			lists = append(lists, input)
			continue
		}
		base, err := attachmentBase(req, input)
		if err != nil {
			return nil, written, err
		}
		held, _ := fileIDs(input, decoded(stored[column]), base)
		held = slices.Compact(slices.Sorted(slices.Values(held)))
		kept := map[string]bool{}
		settled, uploaded, err := s.field(input, column, column, value, held, kept)
		if err != nil {
			return nil, written, err
		}
		values[column] = settled
		s.replace(input.Upload, held, kept)
		if namesColumn := input.Upload.Names; namesColumn != "" {
			retained := slices.DeleteFunc(slices.Clone(held), func(path string) bool { return !kept[path] })
			values[namesColumn] = fileNames(settled, uploaded, storedNames(decoded(stored[namesColumn]), retained))
		}
	}
	held := map[string]*heldFiles{}
	if stored != nil {
		storedValues := map[string]any{}
		for _, list := range lists {
			storedValues[list.Field.Column] = decoded(stored[list.Field.Column])
		}
		if err := holdItems(req, held, lists, storedValues, ""); err != nil {
			return nil, written, err
		}
	}
	kept := map[string]map[string]bool{}
	if err := s.items(lists, values, "", "", held, kept); err != nil {
		return nil, written, err
	}
	for path, files := range held {
		s.replace(files.upload, files.paths, kept[path])
	}
	if len(s.invalid) > 0 {
		return nil, written, &web.InputError{Fields: s.invalid}
	}
	settled, err := s.copy()
	if err != nil {
		return nil, written, err
	}
	for column, value := range values {
		input, ok := InputAt(written, column, schema.OperationCreate)
		if !ok {
			if input, ok = names(column); !ok {
				DeleteAll(req, settled.stored)
				return nil, written, fmt.Errorf("halogen: the file names column %s has no field in its form", column)
			}
			written = append(written, input)
		}
		if err := setPlain(scratch.Elem().FieldByIndex(input.Field.Index), value); err != nil {
			DeleteAll(req, settled.stored)
			return nil, written, err
		}
	}

	return settled, written, nil
}

// plain returns value as its JSON decodes, which the settling of its files
// reads and changes.
func plain(value any) (any, error) {
	encoded, err := json.Marshal(value)
	if err != nil {
		return nil, err
	}

	return decoded(encoded), nil
}

// setPlain sets field to value, a decoded JSON value, as field's type reads
// its JSON.
func setPlain(field reflect.Value, value any) error {
	encoded, err := json.Marshal(value)
	if err != nil {
		return err
	}
	read := reflect.New(field.Type())
	if err := json.Unmarshal(encoded, read.Interface()); err != nil {
		return err
	}
	field.Set(read.Elem())

	return nil
}

// settling is what the file fields of one save, or of one run of an
// action's modal, settle: the uploads that it copies, the files that the
// record no longer holds, and the errors of the values that it refuses.
type settling struct {
	req      *web.Request
	target   files.Target
	session  string
	now      int64
	invalid  validation.Errors
	pending  []pendingCopy
	replaced []File
	attached *Attached
}

// pendingCopy is an upload that a save copies: its token, as the form sent
// it and read, where it waits, and where the save stores it.
type pendingCopy struct {
	storage     files.Storage
	id          string
	token       files.Token
	destination string
}

// newSettling returns the settling of a save of req for target, whose
// uploads are those of req's session, by its CSRF token: none outside a
// session.
func newSettling(req *web.Request, target files.Target) *settling {
	session := ""
	if req.HasSession() {
		session = req.Session().Token()
	}

	attached, _ := AttachedOf(req)

	return &settling{req: req, target: target, session: session, now: date.Now(req).Unix(), attached: attached}
}

// field settles value, the decoded value of input, a field that takes
// uploads, at path within the form, such as cover or speakers.headshot,
// whose errors go under key. stored holds the paths that the record being
// edited holds for the field, and kept gathers those that the save keeps.
// It returns the value with the stored paths in place of their tokens, and
// for a public editor, the files' URLs, with the names that the uploads had
// on the user's computer, by stored path.
func (s *settling) field(input bind.Input, path, key string, value any, stored []string, kept map[string]bool) (any, map[string]string, error) {
	upload := input.Upload
	attribute := input.AttributeIn(s.req)
	base, err := attachmentBase(s.req, input)
	if err != nil {
		return nil, nil, err
	}
	ids, ok := fileIDs(input, value, base)
	if !ok {
		s.invalid.Add(key, fmt.Sprintf("The selected %s is invalid.", attribute))
		return value, nil, nil
	}
	binding := s.target.Binding(path)
	settled := map[string]string{}
	uploaded := map[string]string{}
	for _, id := range ids {
		if slices.Contains(stored, id) {
			kept[id] = true
			settled[id] = id
			continue
		}
		destination, problem, err := s.take(upload, binding, id, attribute, uploaded)
		if err != nil {
			return nil, nil, err
		}
		if problem != "" {
			s.invalid.Add(key, problem)
			return value, nil, nil
		}
		settled[id] = destination
		s.attach(upload, path, id, destination)
	}
	if input.Content != nil {
		// Rich content holds its public files by their URLs, as Filament
		// stores them.
		urls := map[string]string{}
		if upload.Storage.IsPublic() {
			for _, path := range settled {
				url, err := upload.Storage.URL(s.req, path)
				if err != nil {
					return nil, nil, err
				}
				urls[path] = url
			}
		}
		attached := richcontent.Attach(input.Content.Format, value, input.Content.Rules, base, func(id string) (string, string, bool) {
			path, ok := settled[id]
			return path, urls[path], ok
		})
		return attached, uploaded, nil
	}
	switch held := value.(type) {
	case string:
		if held != "" {
			return settled[held], uploaded, nil
		}
	case []any:
		paths := make([]any, len(held))
		for i, id := range held {
			paths[i] = settled[id.(string)]
		}
		return paths, uploaded, nil
	}

	return nil, uploaded, nil
}

// take returns where the save stores the upload that id, a token, stands
// for, once it is one that this session uploaded for binding within its day,
// that still waits and still passes upload's rules, or else why it refuses
// id, as a message that names the field attribute. A token that the save
// takes twice is stored once. uploaded gathers the name that each stored
// upload had on the user's computer.
func (s *settling) take(upload *files.Upload, binding, id, attribute string, uploaded map[string]string) (string, string, error) {
	rejected := fmt.Sprintf("The selected %s is invalid.", attribute)
	token, ok := files.Read(s.req, id)
	if !ok || token.Binding != binding || !s.holds(token) || token.Expires < s.now {
		return "", rejected, nil
	}
	for _, other := range s.pending {
		if other.token.Disk == token.Disk && other.token.Path == token.Path {
			return other.destination, "", nil
		}
	}
	waiting := files.Storage{Disk: token.Disk}
	exists, err := waiting.Use(s.req).Exists(s.req, token.Path)
	if err != nil || !exists {
		return "", rejected, err
	}
	problem, err := upload.Rules.Problem(s.req, waiting.Use(s.req), token.Path, attribute)
	if err != nil || problem != "" {
		return "", problem, err
	}
	destination := upload.Destination(token.Name, token.Path)
	uploaded[destination] = token.Name
	s.pending = append(s.pending, pendingCopy{storage: upload.Storage, id: id, token: token, destination: destination})

	return destination, "", nil
}

// replace adds the files of held, which upload stored, that the save
// doesn't keep to those that it replaces.
func (s *settling) replace(upload *files.Upload, held []string, kept map[string]bool) {
	for _, path := range held {
		if !kept[path] {
			s.replaced = append(s.replaced, File{Storage: upload.Storage, Path: path})
		}
	}
}

// items settles the fields that take uploads of the items of lists, whose
// values values holds by column, whose paths within the form start with
// path and whose errors' keys start with key, and of the lists within those
// items. held holds what the record's items held, and kept gathers what the
// save keeps, both by the path of their field, such as speakers.headshot.
func (s *settling) items(lists []bind.Input, values map[string]any, path, key string, held map[string]*heldFiles, kept map[string]map[string]bool) error {
	for _, list := range lists {
		entries, _ := values[list.Field.Column].([]any)
		for index, entry := range entries {
			kind, item, kindPath, itemKey, ok := itemOf(list, entry, path, key, index)
			if !ok {
				continue
			}
			var nested []bind.Input
			for _, input := range kind.Inputs {
				if input.Items != nil && TakesUploads(input) {
					nested = append(nested, input)
				}
				if input.Upload == nil {
					continue
				}
				column := input.Field.Column
				fieldPath := kindPath + column
				var stored []string
				previous := map[string]string{}
				if files := held[fieldPath]; files != nil {
					stored, previous = files.paths, files.names
				}
				if kept[fieldPath] == nil {
					kept[fieldPath] = map[string]bool{}
				}
				settled, uploaded, err := s.field(input, fieldPath, itemKey+"."+column, item[column], stored, kept[fieldPath])
				if err != nil {
					return err
				}
				item[column] = settled
				if names := input.Upload.Names; names != "" {
					item[names] = fileNames(settled, uploaded, previous)
				}
			}
			if err := s.items(nested, item, kindPath, itemKey+".", held, kept); err != nil {
				return err
			}
		}
	}

	return nil
}

// copy copies each upload that the save takes to its field's disk, and
// returns the files that it stored, or deletes them all when one copy
// fails. An upload of the collaborative document of the record that the
// save writes waits for its draft to hold its stored path, which
// settleAttachments deletes it after.
func (s *settling) copy() (*Stored, error) {
	settled := &Stored{replaced: s.replaced}
	for _, pending := range s.pending {
		waiting := files.Storage{Disk: pending.token.Disk}
		if err := waiting.Use(s.req).CopyToDisk(s.req, pending.token.Path, pending.storage.Use(s.req), pending.destination); err != nil {
			DeleteAll(s.req, settled.stored)
			return nil, err
		}
		upload := File{Storage: waiting, Path: pending.token.Path}
		if document := pending.token.Document; document != "" && s.attached != nil && document == s.attached.Key {
			if s.attached.Waiting == nil {
				s.attached.Waiting = map[string]File{}
			}
			s.attached.Waiting[pending.id] = upload
		} else {
			settled.uploads = append(settled.uploads, upload)
		}
		settled.stored = append(settled.stored, File{Storage: pending.storage, Path: pending.destination})
	}

	return settled, nil
}

// itemOf returns the kind of entry, the item at index of list, whose values
// it holds, the path within the form of its kind's fields, as speakers. or
// sections.sponsor., and the key of its errors, as speakers.1 or
// sections.2.data: false for an item that isn't an object, or a block of no
// type that the list declares.
func itemOf(list bind.Input, entry any, path, key string, index int) (*bind.ItemKind, map[string]any, string, string, bool) {
	values, ok := entry.(map[string]any)
	if !ok {
		return nil, nil, "", "", false
	}
	itemKey := key + list.Field.Column + "." + strconv.Itoa(index)
	kindPath := path + list.Field.Column + "."
	block := ""
	if list.Items.Blocks {
		block, _ = values["type"].(string)
		if values, ok = values["data"].(map[string]any); !ok {
			return nil, nil, "", "", false
		}
		itemKey += ".data"
		kindPath += block + "."
	}
	kind, ok := list.Items.Kind(block)

	return kind, values, kindPath, itemKey, ok
}

// heldFiles is what a record holds for one field that takes uploads, of
// the form's own or of its lists' items: the field's upload, every path that
// it holds, and the name of each, from the field's names column.
type heldFiles struct {
	upload *files.Upload
	paths  []string
	names  map[string]string
}

// hold adds the files that value, the decoded value of input, a field that
// takes uploads, holds at path, and names, its names column's value, to held.
func hold(ctx context.Context, held map[string]*heldFiles, input bind.Input, path string, value, names any) error {
	base, err := attachmentBase(ctx, input)
	if err != nil {
		return err
	}
	ids, _ := fileIDs(input, value, base)
	files := held[path]
	if files == nil {
		files = &heldFiles{upload: input.Upload, names: map[string]string{}}
		held[path] = files
	}
	for _, id := range ids {
		if !slices.Contains(files.paths, id) {
			files.paths = append(files.paths, id)
		}
	}
	maps.Copy(files.names, storedNames(names, ids))

	return nil
}

// holdItems adds the files that the items of lists hold, as values, a
// stored record's by column, holds them, to held, by the path of their
// field, which starts with path.
func holdItems(ctx context.Context, held map[string]*heldFiles, lists []bind.Input, values map[string]any, path string) error {
	for _, list := range lists {
		entries, _ := values[list.Field.Column].([]any)
		for index, entry := range entries {
			kind, item, kindPath, _, ok := itemOf(list, entry, path, "", index)
			if !ok {
				continue
			}
			var nested []bind.Input
			for _, input := range kind.Inputs {
				if input.Items != nil {
					nested = append(nested, input)
				}
				if input.Upload == nil {
					continue
				}
				var names any
				if input.Upload.Names != "" {
					names = item[input.Upload.Names]
				}
				if err := hold(ctx, held, input, kindPath+input.Field.Column, item[input.Field.Column], names); err != nil {
					return err
				}
			}
			if err := holdItems(ctx, held, nested, item, kindPath); err != nil {
				return err
			}
		}
	}

	return nil
}

// storedNames returns the names that a names column's decoded value holds,
// by path: a list's object, or one file's name, which belongs to the one
// path of retained, the stored paths that the save keeps.
func storedNames(value any, retained []string) map[string]string {
	names := map[string]string{}
	switch value := value.(type) {
	case map[string]any:
		for path, name := range value {
			if name, ok := name.(string); ok {
				names[path] = name
			}
		}
	case string:
		if len(retained) == 1 {
			names[retained[0]] = value
		}
	}

	return names
}

// fileNames returns what the names column holds once a save settles value,
// the field's paths: the name of each path that uploaded names or previous
// held, as an object for a list, or one file's name.
func fileNames(value any, uploaded, previous map[string]string) any {
	name := func(path string) (string, bool) {
		if name, ok := uploaded[path]; ok {
			return name, true
		}
		name, ok := previous[path]
		return name, ok
	}
	switch value := value.(type) {
	case []any:
		names := map[string]any{}
		for _, path := range value {
			if path, ok := path.(string); ok {
				if name, ok := name(path); ok {
					names[path] = name
				}
			}
		}
		return names
	case string:
		if name, ok := name(value); ok {
			return name
		}
	}

	return nil
}

// Attachment is an attachment of a collaborative document that a save
// stored: its path, and the URL that shows it, the file's public URL or, on
// a private disk, a signed URL that expires, empty without one.
type Attachment struct {
	Path string
	URL  string
}

// Attached is what a save of a record settles in its collaborative
// documents' drafts: the record's primary key, whose documents hold their
// uploads, the attachments that the save stored, by field and then by
// token, and the uploads that they were, by token, which wait until the
// drafts hold their stored paths.
type Attached struct {
	Key       string
	Documents map[string]map[string]Attachment
	Waiting   map[string]File
}

// attachedKey is the context key of the attachments that a save settles.
type attachedKey struct{}

// WithAttached returns ctx with the attachments that the save on it
// settles, which the save's settling fills.
func WithAttached(ctx context.Context) (context.Context, *Attached) {
	attached := &Attached{}

	return context.WithValue(ctx, attachedKey{}, attached), attached
}

// AttachedOf returns the attachments that the save on ctx settles, or false
// outside a save that settles them.
func AttachedOf(ctx context.Context) (*Attached, bool) {
	attached, ok := ctx.Value(attachedKey{}).(*Attached)

	return attached, ok
}

// holds reports whether the save may take token: one that the
// collaborative document of the record that it saves holds, or else one
// that its session uploaded.
func (s *settling) holds(token files.Token) bool {
	if token.Document != "" {
		return s.attached != nil && s.attached.Key != "" && token.Document == s.attached.Key
	}

	return s.session != "" && token.Session == s.session
}

// attach records the upload that id stood for, which the save stored at
// destination, when the collaborative document of the field at path holds
// it, with the URL that shows it.
func (s *settling) attach(upload *files.Upload, path, id, destination string) {
	token, ok := files.Read(s.req, id)
	if !ok || token.Document == "" || s.attached == nil || token.Document != s.attached.Key {
		return
	}
	stored := Attachment{Path: destination}
	if url, err := upload.Storage.URL(s.req, destination); err == nil {
		stored.URL = url
	}
	if s.attached.Documents == nil {
		s.attached.Documents = map[string]map[string]Attachment{}
	}
	if s.attached.Documents[path] == nil {
		s.attached.Documents[path] = map[string]Attachment{}
	}
	s.attached.Documents[path][id] = stored
}
