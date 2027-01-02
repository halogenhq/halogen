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
	"strings"

	laravel "go.laravel.com"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/validation"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/richtext"
	"halogenhq.dev/halogen/schema"
)

// FieldAt returns the field at path among inputs, a form's or a
// modal's, that takes uploads, a file field or a related value's with its
// rules, such as cover, a repeater item's speakers.headshot or a builder
// block's sections.sponsor.logo, which the user on ctx may write on
// operation's page: a 404 when path names no such field, and a 403 when the
// user may not change it, or a list that holds it.
func FieldAt(ctx context.Context, inputs []bind.Input, path string, operation schema.Operation) (bind.Input, error) {
	owner, field, ok := bind.Find(inputs, path, writtenOn(operation))
	if _, takes := field.UploadRules(); !ok || !takes {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return bind.Input{}, err
	}
	if _, locked := access.At(path); locked || !owner.Writes(operation) || !field.Writes(operation) {
		return bind.Input{}, web.Errorf(http.StatusForbidden, "This action is unauthorized.")
	}

	return field, nil
}

// InputAt returns the field of inputs whose column is column, the one that
// operation writes when two share it.
func InputAt(inputs []bind.Input, column string, operation schema.Operation) (bind.Input, bool) {
	return bind.InputAt(inputs, column, writtenOn(operation))
}

func writtenOn(operation schema.Operation) func(bind.Input) bool {
	return func(input bind.Input) bool { return input.Writes(operation) }
}

// TakesFiles reports whether input takes files through the upload route, for
// a save to store or for the host's own code to take, or a field of its items
// does.
func TakesFiles(input bind.Input) bool {
	for _, field := range bind.FieldsOf([]bind.Input{input}, "") {
		if _, takes := field.UploadRules(); takes {
			return true
		}
	}

	return false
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

// Viewer says whose private files a page shows. The zero Viewer shows them all.
type Viewer struct {
	// CanView reports whether the user may view the record.
	CanView func() (bool, error)
	// Related is the Viewer of the related record of children whose item
	// carries key, "" for the one record of a layout.
	Related func(children *bind.Children, key string) (Viewer, error)
}

// Shows reports whether the page shows the files of a field of the record.
func (v Viewer) Shows(upload *files.Upload) (bool, error) {
	if v.CanView == nil || upload.Storage.IsPublic() {
		return true, nil
	}

	return v.CanView()
}

// Of is the Viewer of item, of the related records of children, or v itself for one that the record holds.
func (v Viewer) Of(children *bind.Children, item map[string]any) (Viewer, error) {
	if children == nil || v.Related == nil {
		return v, nil
	}
	if children.One() {
		return v.Related(children, "")
	}

	return v.Related(children, children.KeyOf(item))
}

// FileURLs returns the URLs of the files that attributes holds in the
// fields of inputs that take uploads, and in those of their lists' items,
// by the path of their field, such as cover, speakers.headshot or
// sections.sponsor.logo, and then by the file's path, which the edit and
// View pages preview them with. A private file has a URL only when viewer
// says that the user may view the record that holds it: the edit page requires
// only that they may update it.
func FileURLs(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, viewer Viewer) (schema.FileURLs, error) {
	held, err := recordFiles(ctx, inputs, attributes, viewer)
	if err != nil {
		return nil, err
	}
	urls := schema.FileURLs{}
	for path, files := range held {
		urls[path] = map[string]string{}
		for _, stored := range files.paths {
			if urls[path][stored], err = files.upload.Storage.URL(ctx, stored); err != nil {
				return nil, err
			}
		}
	}

	return urls, nil
}

// DownloadURLs returns the signed URLs that download the files that
// attributes holds in the file fields of inputs that are Downloadable, by the
// field's path and the file's, under the names that StoreFileNamesIn keeps.
// A private file has one only when viewer shows it, as in [FileURLs].
func DownloadURLs(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, viewer Viewer) (schema.FileURLs, error) {
	held, err := recordFiles(ctx, inputs, attributes, viewer)
	if err != nil {
		return nil, err
	}
	urls := schema.FileURLs{}
	for path, files := range held {
		if !files.upload.Downloadable {
			continue
		}
		urls[path] = map[string]string{}
		for _, stored := range files.paths {
			if urls[path][stored], err = files.upload.Storage.DownloadURL(ctx, stored, files.names[stored]); err != nil {
				return nil, err
			}
		}
	}

	return urls, nil
}

// OpensFiles reports whether input is an Openable file field, or a field of
// its items is.
func OpensFiles(input bind.Input) bool {
	if input.Upload != nil && input.Upload.Openable {
		return true
	}
	if input.Items == nil {
		return false
	}
	for _, kind := range input.Items.Kinds {
		if slices.ContainsFunc(kind.Inputs, OpensFiles) {
			return true
		}
	}

	return false
}

// FileDetails returns what the browser may open of the files that attributes
// holds in the file fields of inputs that are Openable, by the field's path
// and the file's, under the names that StoreFileNamesIn keeps, or nil without
// such a field. A private file has them only when viewer shows it, as in
// [FileURLs].
func FileDetails(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, viewer Viewer) (schema.FileDetailsByPath, error) {
	if !slices.ContainsFunc(inputs, OpensFiles) {
		return nil, nil
	}
	held, err := recordFiles(ctx, inputs, attributes, viewer)
	if err != nil {
		return nil, err
	}
	details := schema.FileDetailsByPath{}
	for path, field := range held {
		if !field.upload.Openable {
			continue
		}
		named := make([]files.Named, len(field.paths))
		for i, stored := range field.paths {
			named[i] = files.Named{Path: stored, Name: field.names[stored]}
		}
		read, err := field.upload.Storage.AllDetails(ctx, named)
		if err != nil {
			return nil, err
		}
		details[path] = map[string]schema.FileDetails{}
		for i, stored := range field.paths {
			details[path][stored] = read[i]
		}
	}

	return details, nil
}

func recordFiles(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, viewer Viewer) (map[string]*heldFiles, error) {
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
		if shown, err := viewer.Shows(input.Upload); err != nil {
			return nil, err
		} else if !shown {
			continue
		}
		if err := hold(ctx, held, input, input.Field.Column, value, decoded(attributes[input.Upload.Names])); err != nil {
			return nil, err
		}
	}
	if err := holdItems(ctx, held, lists, values, "", viewer); err != nil {
		return nil, err
	}
	maps.DeleteFunc(held, func(_ string, files *heldFiles) bool {
		return len(files.paths) == 0
	})

	return held, nil
}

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

// An editor's Markdown holds a stored image by its URL under base.
func fileIDs(input bind.Input, value any, base string) ([]string, bool) {
	if input.Content != nil {
		return richtext.Attachments(input.Content.Format, value, base), true
	}

	return filePaths(value)
}

func attachmentBase(ctx context.Context, input bind.Input) (string, error) {
	if input.Content == nil || input.Content.Format != richtext.FormatMarkdown {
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

// Stored is the files that a save, or an action's run, stored, which end as
// the write that names them does. Once it commits, the uploads it took go, but
// those of a collaborative document, whose draft holds their tokens until
// settleAttachments settles it, and so do the files that the record no longer
// holds. Once it rolls back, the copies it made go, and the uploads stay for
// the user to save again.
type Stored struct {
	uploads  []File
	stored   []File
	replaced []RecordFile
	// Those of the replaced files that no record holds, or nil to take them all.
	unheld func(context.Context, []RecordFile) ([]RecordFile, error)
	// A write may have named the copies in the database, in transaction, or outside one when that is nil.
	held        bool
	transaction *db.TransactionObserver
	settled     bool
}

// Take adds file, an upload that an action's own code took, to those that go
// once the write commits.
func (s *Stored) Take(file File) {
	if !slices.Contains(s.uploads, file) {
		s.uploads = append(s.uploads, file)
	}
}

// Hold says that the write on ctx may name the stored files in the database
// from now on. The transaction that it runs in, if any, then tells what
// becomes of them.
func (s *Stored) Hold(ctx context.Context) {
	if s != nil {
		s.held = true
		s.transaction, _ = db.ObserveTransaction(ctx)
	}
}

// KeepHeld keeps the replaced files that unheld leaves out, which another
// record holds, once the write commits.
func (s *Stored) KeepHeld(unheld func(context.Context, []RecordFile) ([]RecordFile, error)) {
	if s != nil {
		s.unheld = unheld
	}
}

// Settle ends the files as the write ended, whose outcome is err, once: when
// ctx's unit of work finishes, if the write ran in a transaction, since one
// around it may still roll it back. Outside a transaction, a write that fails
// may have named the files before it did, so all of them stay.
func (s *Stored) Settle(ctx context.Context, err error) {
	if s == nil || s.settled {
		return
	}
	s.settled = true
	switch {
	case s.transaction != nil:
		laravel.OnFinish(ctx, func(ctx context.Context) error {
			if outcome, ended := s.transaction.Outcome(); ended {
				s.end(ctx, outcome)
			}
			return nil
		})
	case err == nil:
		s.end(ctx, db.TransactionCommitted)
	case !s.held:
		s.end(ctx, db.TransactionRolledBack)
	}
}

// A commit whose reply was lost may have saved the record, so every file stays.
func (s *Stored) end(ctx context.Context, outcome db.TransactionOutcome) {
	switch outcome {
	case db.TransactionCommitted:
		DeleteAll(ctx, s.uploads)
		s.deleteReplaced(ctx)
	case db.TransactionRolledBack:
		DeleteAll(ctx, s.stored)
	}
}

func (s *Stored) deleteReplaced(ctx context.Context) {
	replaced := s.replaced
	if s.unheld != nil && len(replaced) > 0 {
		var err error
		// Without an answer from the database, another record may hold them.
		if replaced, err = s.unheld(ctx, replaced); err != nil {
			laravel.Report(ctx, err)
			return
		}
	}
	DeleteRecordFiles(ctx, replaced)
}

// DeleteAll deletes the files, and reports and returns those that it can't
// delete, as the save that settles them already happened.
func DeleteAll(ctx context.Context, all []File) (kept []File) {
	disks := map[files.Storage][]string{}
	for _, file := range all {
		disks[file.Storage] = append(disks[file.Storage], file.Path)
	}
	for disk, paths := range disks {
		for _, left := range disk.Delete(ctx, paths) {
			laravel.Report(ctx, left.Err)
			kept = append(kept, File{Storage: disk, Path: left.Path})
		}
	}

	return kept
}

// DeleteRecordFiles deletes all as [DeleteAll] does, and returns those that it
// can't delete.
func DeleteRecordFiles(ctx context.Context, all []RecordFile) []RecordFile {
	named := make([]File, len(all))
	for i, file := range all {
		named[i] = file.File
	}
	kept := DeleteAll(ctx, named)

	return slices.DeleteFunc(slices.Clone(all), func(file RecordFile) bool { return !slices.Contains(kept, file.File) })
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
// written then holds it. items are the validated items of the lists of
// related records by column: a save writes each record in part, so the files
// of what it leaves as it is stay.
func StoreForm(ctx context.Context, session string, target files.Target, written []bind.Input, names func(column string) (bind.Input, bool), scratch reflect.Value, stored schema.ResourceRecord, items map[string][]any) (*Stored, []bind.Input, error) {
	if !slices.ContainsFunc(written, TakesUploads) {
		return nil, written, nil
	}
	s := newSettling(ctx, session, target)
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
		base, err := attachmentBase(ctx, input)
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
	held, kept := map[string]*heldFiles{}, map[string]map[string]bool{}
	if stored != nil {
		storedValues := map[string]any{}
		for _, list := range lists {
			storedValues[list.Field.Column] = decoded(stored[list.Field.Column])
		}
		if err := holdItems(ctx, held, lists, storedValues, "", Viewer{}); err != nil {
			return nil, written, err
		}
		if err := keepUnwritten(ctx, kept, lists, storedValues, items, ""); err != nil {
			return nil, written, err
		}
	}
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
				DeleteAll(ctx, settled.stored)
				return nil, written, fmt.Errorf("halogen: the file names column %s has no field in its form", column)
			}
			written = append(written, input)
		}
		field := scratch.Elem().FieldByIndex(input.Field.Index)
		submitted := reflect.ValueOf(field.Interface())
		if err := SetPlain(field, value); err != nil {
			DeleteAll(ctx, settled.stored)
			return nil, written, err
		}
		if input.Children != nil {
			keepValues(input.Children, submitted, field)
		}
	}

	return settled, written, nil
}

// Detach empties the fields of inputs that take uploads in the struct that
// record points to, and those of their lists' items: no file, and an editor's
// content without its attached images.
func Detach(ctx context.Context, inputs []bind.Input, record reflect.Value) error {
	for _, input := range inputs {
		if !TakesUploads(input) {
			continue
		}
		field := record.Elem().FieldByIndex(input.Field.Index)
		value, err := plain(field.Interface())
		if err != nil {
			return err
		}
		if value, err = detached(ctx, input, value); err != nil {
			return err
		}
		if err := SetPlain(field, value); err != nil {
			return err
		}
	}

	return nil
}

func detached(ctx context.Context, input bind.Input, value any) (any, error) {
	if input.Upload == nil {
		for at, entry := range input.Items.In(input.Field.Column, value) {
			kind, item, _, _, ok := itemOf(input, entry, "", at)
			if !ok {
				continue
			}
			for _, nested := range kind.Inputs {
				held, ok := item[nested.Field.Column]
				if !ok || !TakesUploads(nested) {
					continue
				}
				left, err := detached(ctx, nested, held)
				if err != nil {
					return nil, err
				}
				item[nested.Field.Column] = left
			}
		}
		return value, nil
	}
	if input.Content != nil {
		base, err := attachmentBase(ctx, input)
		return richtext.Detach(input.Content.Format, value, base), err
	}
	if _, list := value.([]any); list {
		return []any{}, nil
	}

	return nil, nil
}

// A model's JSON leaves out the columns that it hides, such as a password, so only the files come from it.
func keepValues(children *bind.Children, submitted, stored reflect.Value) {
	if children.One() {
		keepRecord(children, submitted.Elem(), stored.Elem())
		return
	}
	for i := range submitted.Len() {
		keepRecord(children, submitted.Index(i), stored.Index(i))
	}
}

func keepRecord(children *bind.Children, submitted, stored reflect.Value) {
	for _, input := range children.Inputs {
		from, into := submitted.FieldByIndex(input.Field.Index), stored.FieldByIndex(input.Field.Index)
		switch {
		case input.Children != nil:
			keepValues(input.Children, from, into)
		case !TakesUploads(input):
			into.Set(from)
		}
	}
}

func plain(value any) (any, error) {
	encoded, err := json.Marshal(value)
	if err != nil {
		return nil, err
	}

	return decoded(encoded), nil
}

// SetPlain writes value to field through its JSON.
func SetPlain(field reflect.Value, value any) error {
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

type settling struct {
	ctx      context.Context
	target   files.Target
	session  string
	now      int64
	invalid  validation.Errors
	pending  []pendingCopy
	replaced []RecordFile
	attached *Attached
}

type pendingCopy struct {
	storage     files.Storage
	id          string
	token       files.Token
	destination string
}

// SessionOf returns what names the uploads of the request's session, its
// CSRF token, or nothing outside a session.
func SessionOf(r *web.Request) string {
	if !r.HasSession() {
		return ""
	}

	return r.Session().Token()
}

func newSettling(ctx context.Context, session string, target files.Target) *settling {
	attached, _ := AttachedOf(ctx)

	return &settling{ctx: ctx, target: target, session: session, now: date.Now(ctx).Unix(), attached: attached}
}

func (s *settling) field(input bind.Input, path, key string, value any, stored []string, kept map[string]bool) (any, map[string]string, error) {
	upload := input.Upload
	attribute := input.AttributeIn(s.ctx)
	base, err := attachmentBase(s.ctx, input)
	if err != nil {
		return nil, nil, err
	}
	ids, ok := fileIDs(input, value, base)
	if !ok {
		s.invalid.Add(key, rejected(s.ctx, attribute))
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
				url, err := upload.Storage.URL(s.ctx, path)
				if err != nil {
					return nil, nil, err
				}
				urls[path] = url
			}
		}
		attached := richtext.Attach(input.Content.Format, value, input.Content.Rules, base, func(id string) (string, string, bool) {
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

// A token that the save takes twice is stored once.
func (s *settling) take(upload *files.Upload, binding, id, attribute string, uploaded map[string]string) (string, string, error) {
	token, ok := s.token(id, binding)
	if !ok {
		return "", rejected(s.ctx, attribute), nil
	}
	for _, other := range s.pending {
		if other.token.Disk == token.Disk && other.token.Path == token.Path {
			return other.destination, "", nil
		}
	}
	problem, err := waits(s.ctx, token, upload.Rules, attribute)
	if err != nil || problem != "" {
		return "", problem, err
	}
	destination := upload.Destination(token.Name, token.Path)
	uploaded[destination] = token.Name
	s.pending = append(s.pending, pendingCopy{storage: upload.Storage, id: id, token: token, destination: destination})

	return destination, "", nil
}

// Waiting returns the upload that id, a token, names for the field at path
// of target's form, when a save in session may take it as it takes a file
// field's: the session uploaded it for that field within its day, and it
// waits still and passes rules. Otherwise it returns the message that
// refuses it, which names the field attribute.
func Waiting(ctx context.Context, session string, target files.Target, path, id string, rules files.Rules, attribute string) (files.Token, string, error) {
	token, ok := newSettling(ctx, session, target).token(id, target.Binding(path))
	if !ok {
		return files.Token{}, rejected(ctx, attribute), nil
	}
	problem, err := waits(ctx, token, rules, attribute)
	if err != nil || problem != "" {
		return files.Token{}, problem, err
	}

	return token, "", nil
}

func (s *settling) token(id, binding string) (files.Token, bool) {
	token, ok := files.Read(s.ctx, id)

	return token, ok && token.Binding == binding && s.holds(token) && token.Expires >= s.now
}

// The rules may have changed since the upload.
func waits(ctx context.Context, token files.Token, rules files.Rules, attribute string) (string, error) {
	disk := files.Storage{Disk: token.Disk}.Use(ctx)
	exists, err := disk.Exists(ctx, token.Path)
	if err != nil {
		return "", err
	}
	if !exists {
		return rejected(ctx, attribute), nil
	}

	return rules.Problem(ctx, disk, token.Path, attribute)
}

func rejected(ctx context.Context, attribute string) string {
	return messages.Attribute(messages.Message(ctx, "validation.in"), attribute)
}

func (s *settling) replace(upload *files.Upload, held []string, kept map[string]bool) {
	for _, path := range held {
		// A file that no save stored may belong to another part of the application.
		if name, ok := upload.StoredName(path); ok && !kept[path] {
			s.replaced = append(s.replaced, RecordFile{File: File{Storage: upload.Storage, Path: path}, Directory: upload.Directory, Name: name})
		}
	}
}

func (s *settling) items(lists []bind.Input, values map[string]any, path, key string, held map[string]*heldFiles, kept map[string]map[string]bool) error {
	for _, list := range lists {
		for at, entry := range list.Items.In(list.Field.Column, values[list.Field.Column]) {
			kind, item, kindPath, itemKey, ok := itemOf(list, entry, path, key+at)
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

// An upload of a collaborative document waits for the draft to hold its path, and settleAttachments deletes it.
func (s *settling) copy() (*Stored, error) {
	settled := &Stored{replaced: s.replaced}
	for _, pending := range s.pending {
		waiting := files.Storage{Disk: pending.token.Disk}
		if err := waiting.Use(s.ctx).CopyToDisk(s.ctx, pending.token.Path, pending.storage.Use(s.ctx), pending.destination); err != nil {
			DeleteAll(s.ctx, settled.stored)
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

func itemOf(list bind.Input, entry any, path, itemKey string) (*bind.ItemKind, map[string]any, string, string, bool) {
	values, ok := entry.(map[string]any)
	if !ok {
		return nil, nil, "", "", false
	}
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

type heldFiles struct {
	upload *files.Upload
	paths  []string
	names  map[string]string
}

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

func holdItems(ctx context.Context, held map[string]*heldFiles, lists []bind.Input, values map[string]any, path string, viewer Viewer) error {
	for _, list := range lists {
		for at, entry := range list.Items.In(list.Field.Column, values[list.Field.Column]) {
			kind, item, kindPath, _, ok := itemOf(list, entry, path, at)
			if !ok {
				continue
			}
			ofItem, err := viewer.Of(list.Children, item)
			if err != nil {
				return err
			}
			var nested []bind.Input
			for _, input := range kind.Inputs {
				if input.Items != nil {
					nested = append(nested, input)
				}
				if input.Upload == nil {
					continue
				}
				if shown, err := ofItem.Shows(input.Upload); err != nil {
					return err
				} else if !shown {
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
			if err := holdItems(ctx, held, nested, item, kindPath, ofItem); err != nil {
				return err
			}
		}
	}

	return nil
}

// A related record that no item carries goes, unless the repeater keeps it. A layout's values are its one record's.
func keepUnwritten(ctx context.Context, kept map[string]map[string]bool, lists []bind.Input, stored map[string]any, items map[string][]any, path string) error {
	for _, list := range lists {
		column, children := list.Field.Column, list.Children
		if children == nil {
			continue
		}
		for _, entry := range list.Items.In(column, stored[column]) {
			record, ok := entry.(map[string]any)
			if !ok {
				continue
			}
			key := children.KeyOf(record)
			at := slices.IndexFunc(items[column], func(item any) bool {
				return list.Items.One || key != "" && item.(bind.Item).Key == key
			})
			if at < 0 && !children.Keeps {
				continue
			}
			unwritten := maps.Clone(record)
			if at >= 0 {
				item := items[column][at].(bind.Item)
				var nested []bind.Input
				nestedItems := map[string][]any{}
				for _, i := range item.Written {
					input := item.Kind.Inputs[i]
					delete(unwritten, input.Field.Column)
					if input.Children != nil {
						nested = append(nested, input)
						nestedItems[input.Field.Column], _ = item.Wire.Elem().Field(i).Interface().([]any)
					}
				}
				if err := keepUnwritten(ctx, kept, nested, record, nestedItems, path+column+"."); err != nil {
					return err
				}
			}
			held := map[string]*heldFiles{}
			var left any = []any{unwritten}
			if list.Items.One {
				left = unwritten
			}
			if err := holdItems(ctx, held, []bind.Input{list}, map[string]any{column: left}, path, Viewer{}); err != nil {
				return err
			}
			for fieldPath, files := range held {
				if kept[fieldPath] == nil {
					kept[fieldPath] = map[string]bool{}
				}
				for _, file := range files.paths {
					kept[fieldPath][file] = true
				}
			}
		}
	}

	return nil
}

// One file's name belongs to the one path of retained.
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

// A token is the session's own, or one that the record's collaborative document holds.
func (s *settling) holds(token files.Token) bool {
	if token.Document != "" {
		return s.attached != nil && s.attached.Key != "" && token.Document == s.attached.Key
	}

	return s.session != "" && token.Session == s.session
}

func (s *settling) attach(upload *files.Upload, path, id, destination string) {
	token, ok := files.Read(s.ctx, id)
	if !ok || token.Document == "" || s.attached == nil || token.Document != s.attached.Key {
		return
	}
	stored := Attachment{Path: destination}
	if url, err := upload.Storage.URL(s.ctx, destination); err == nil {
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
