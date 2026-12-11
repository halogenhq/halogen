package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/rate"
	"go.laravel.com/schedule"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// FileVisibility is who may download a stored file: anyone with its URL, or
// only the holders of a signed URL that expires.
type FileVisibility string

// The visibilities of a file.
const (
	// FileVisibilityPublic is a file at a URL that anyone may open.
	FileVisibilityPublic FileVisibility = files.Public
	// FileVisibilityPrivate is a file at a signed URL that lasts 30 minutes.
	FileVisibilityPrivate FileVisibility = files.Private
)

// uploadLimit is how many files a user may upload a minute in a panel.
var uploadLimit = rate.PerMinute(60)

// quotaLock is how long the check of a user's pending uploads holds its
// lock, and waits for it.
const quotaLock = 30 * time.Second

// FilesDisk keeps the uploads that wait for a save on the disk named disk,
// rather than the default disk.
func (p *Panel[U]) FilesDisk(disk string) *Panel[U] {
	p.filesDisk = disk

	return p
}

// MaxPendingUploadBytes caps the bytes of the uploads that each user keeps
// waiting for a save, within their day: an upload past it is a 422 until the
// user saves or the prune deletes the others.
func (p *Panel[U]) MaxPendingUploadBytes(bytes int64) *Panel[U] {
	p.maxPendingUploadBytes = bytes

	return p
}

// files returns where the panel's uploads wait.
func (p *Panel[U]) files() files.Storage {
	return files.Storage{Disk: p.filesDisk}
}

// pruneUploads schedules the hourly prune of the uploads that no save took
// within their day.
func (p *Panel[U]) pruneUploads(app *laravel.Registrar) {
	app.Schedule(func(_ context.Context, s *schedule.Schedule) {
		s.Call("halogen:"+p.id+":prune-uploads", func(ctx context.Context) error {
			_, err := files.Prune(ctx, p.files())
			return err
		}).Hourly().WithoutOverlapping()
	})
}

// uploadRequest is the body of POST {panel}/uploads, as the contract's
// UploadRequest describes it, with the file.
type uploadRequest struct {
	Resource string      `json:"resource"`
	Page     string      `json:"page"`
	Action   string      `json:"action"`
	Field    string      `json:"field"`
	Record   string      `json:"record"`
	File     *web.Upload `json:"file"`
}

// resourceUploads is a resource with file fields.
type resourceUploads interface {
	// uploadField returns the file field at path that the user on ctx may
	// write on operation's page, or a 404 when path names none, and a 403
	// when the user may not write it.
	uploadField(ctx context.Context, path string, operation Operation) (bind.Input, error)
	// fileURLs returns the URLs of the files that attributes, a record as
	// the user sees it, holds in its file fields: a private file's only when
	// canView.
	fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error)
}

// upload answers POST {panel}/uploads with the token of the file that the
// request uploads for a field of a resource's form, {"token"}: a create's,
// which the user must be allowed to create, or with record, an edit's of a
// record in their reach, which they must be allowed to update. The file
// passes the field's rules, labelled with the field's label, and waits on
// the panel's files disk for a day. A user uploads 60 files a minute, and
// with MaxPendingUploadBytes, keeps no more bytes waiting. A page's form and
// an action's modal take no uploads yet, and are a 404.
func (p *Panel[U]) upload(r *web.Request) *web.Response {
	owner := files.Owner(auth.ID(r))
	if _, err := rate.Attempt(r, "halogen.uploads:"+owner, uploadLimit); err != nil {
		return web.Fail(err)
	}
	sent, err := r.Bind[uploadRequest]()
	if err != nil {
		return web.Fail(err)
	}
	resource := p.resourceBySlug(sent.Resource)
	if resource == nil || sent.Page != "" || sent.Action != "" || sent.Field == "" {
		return web.Abort(http.StatusNotFound)
	}
	uploads, ok := resource.(resourceUploads)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	operation := OperationCreate
	if sent.Record != "" {
		record, err := resource.Find(r, sent.Record)
		if err != nil {
			return web.Fail(err)
		}
		if err := resource.Authorize(r, schema.RecordAbilityUpdate, record); err != nil {
			return web.Fail(err)
		}
		operation = OperationEdit
	} else if err := resource.AuthorizeCreate(r); err != nil {
		return web.Fail(err)
	}
	field, err := uploads.uploadField(r, sent.Field, operation)
	if err != nil {
		return web.Fail(err)
	}
	var form uploadRequest
	rules := append([]validation.Rule{rule.Required, rule.File}, field.Upload.Rules.Validation()...)
	if err := r.ValidateInto(&form, validate.Field{Ptr: &form.File, Rules: rules, Label: field.AttributeIn(r)}); err != nil {
		return web.Fail(err)
	}
	binding := files.ResourceTarget(resource.Labels().Slug).Binding(field.Field.Column)
	var token string
	keep := func(ctx context.Context) error {
		if p.maxPendingUploadBytes > 0 {
			pending, err := files.PendingBytes(ctx, p.files(), owner)
			if err != nil {
				return err
			}
			if pending+form.File.Size > p.maxPendingUploadBytes {
				var quota validation.Errors
				quota.Add("file", p.trans(ctx, "uploads.quota", nil))
				return &web.InputError{Fields: quota}
			}
		}
		token, err = files.Keep(ctx, p.files(), owner, binding, r.Session().Token(), form.File)
		return err
	}
	if p.maxPendingUploadBytes > 0 {
		err = cache.Lock("halogen.uploads.quota:"+owner, quotaLock).BlockRun(r, quotaLock, keep)
	} else {
		err = keep(r)
	}
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(map[string]string{"token": token})
}

// resourceBySlug returns the panel's resource whose slug is slug, or nil.
func (p *Panel[U]) resourceBySlug(slug string) AnyResource {
	for _, resource := range p.resources {
		if resource.Labels().Slug == slug {
			return resource
		}
	}

	return nil
}

func (r *Resource[M, U]) uploadField(ctx context.Context, path string, operation Operation) (bind.Input, error) {
	field, ok := r.input(path, operation)
	if !ok || field.Upload == nil {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return bind.Input{}, err
	}
	if access.IsLocked(path) || !field.Writes(operation) {
		return bind.Input{}, web.Errorf(http.StatusForbidden, "This action is unauthorized.")
	}

	return field, nil
}

func (r *Resource[M, U]) fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	urls := schema.FileURLs{}
	for _, field := range r.inputs {
		upload := field.Upload
		if upload == nil || !upload.Storage.IsPublic() && !canView {
			continue
		}
		value, ok := attributes[field.Field.Column]
		if !ok {
			continue
		}
		paths, _ := pathsOf(value)
		for _, path := range paths {
			url, err := upload.Storage.URL(ctx, path)
			if err != nil {
				return nil, err
			}
			if urls[field.Field.Column] == nil {
				urls[field.Field.Column] = map[string]string{}
			}
			urls[field.Field.Column][path] = url
		}
	}

	return urls, nil
}

// fileURLs returns the URLs of the files that record's file fields hold, as
// the user sees its attributes, for a resource with file fields.
func (pg *resourcePages[U]) fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	uploads, ok := pg.resource.(resourceUploads)
	if !ok {
		return schema.FileURLs{}, nil
	}

	return uploads.fileURLs(ctx, attributes, canView)
}

// pathsOf returns the paths or tokens that a file field's JSON value holds:
// none for null, one for a string, and each of a list's, or false for any
// other value.
func pathsOf(value jsontext.Value) ([]string, bool) {
	var held any
	if err := json.Unmarshal(value, &held); err != nil {
		return nil, false
	}
	switch held := held.(type) {
	case nil:
		return nil, true
	case string:
		if held == "" {
			return nil, true
		}
		return []string{held}, true
	case []any:
		paths := make([]string, 0, len(held))
		for _, item := range held {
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

// storedFile is a file on a disk.
type storedFile struct {
	storage files.Storage
	path    string
}

// storedFiles is the files that a save stored: once the save commits, it
// deletes the uploads it took and the files that the record no longer
// holds; when the save fails, it deletes the copies it made, and the
// uploads stay for the user to save again.
type storedFiles struct {
	uploads  []storedFile
	stored   []storedFile
	replaced []storedFile
}

// settle commits the files once the outermost transaction of ctx commits,
// when err, the save's outcome, is nil, or else discards them, and returns
// err.
func (s *storedFiles) settle(ctx context.Context, err error) error {
	if s == nil {
		return err
	}
	if err != nil {
		deleteAll(ctx, s.stored)
		return err
	}

	return db.AfterCommit(ctx, func(ctx context.Context) error {
		deleteAll(ctx, slices.Concat(s.uploads, s.replaced))
		return nil
	})
}

// deleteAll deletes each file, and reports a file that it can't delete, as
// the save that settles them already happened.
func deleteAll(ctx context.Context, all []storedFile) {
	for _, file := range all {
		if err := file.storage.Use(ctx).Delete(ctx, file.path); err != nil {
			laravel.Report(ctx, err)
		}
	}
}

// storeFiles stores the uploads that the request's file fields submit, and
// puts the stored paths in written's values in place of their tokens. A
// field's value is null, the paths that record, the stored record on an
// edit, holds already, which stay, and the tokens of the uploads that this
// session made for the field of the form within their day; anything else,
// such as another record's path, is a 422. The upload that a token stands
// for must still wait, and pass the field's rules, in case they changed. A
// save copies each upload to the field's disk and directory, under a name
// of its own. With StoreFileNamesIn, the names column holds the names that
// the files had on the user's computer.
func (r *Resource[M, U]) storeFiles(req *web.Request, written *written, record *M) (*storedFiles, error) {
	if !slices.ContainsFunc(written.inputs, func(input bind.Input) bool { return input.Upload != nil }) {
		return nil, nil
	}
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wireRecord(record); err != nil {
			return nil, err
		}
	}
	target := files.ResourceTarget(r.labels.Slug)
	session := ""
	if req.HasSession() {
		session = req.Session().Token()
	}
	now := date.Now(req).Unix()
	settled := &storedFiles{}
	var invalid validation.Errors
	for _, input := range written.inputs {
		upload := input.Upload
		if upload == nil {
			continue
		}
		column := input.Field.Column
		value := written.scratch.Elem().FieldByIndex(input.Field.Index)
		encoded, err := json.Marshal(value.Interface())
		if err != nil {
			return nil, err
		}
		items, ok := pathsOf(encoded)
		held, _ := pathsOf(stored[column])
		names := storedNames(stored[upload.Names])
		rejected := fmt.Sprintf("The selected %s is invalid.", input.AttributeIn(req))
		if !ok {
			invalid.Add(column, rejected)
			continue
		}
		paths := make([]string, len(items))
		kept := map[string]string{}
		for i, item := range items {
			if slices.Contains(held, item) {
				paths[i] = item
				kept[item] = names[item]
				continue
			}
			token, ok := files.Read(req, item)
			if !ok || token.Binding != target.Binding(column) || token.Session != session || session == "" || token.Expires < now {
				invalid.Add(column, rejected)
				break
			}
			waiting := files.Storage{Disk: token.Disk}
			exists, err := waiting.Use(req).Exists(req, token.Path)
			if err != nil {
				return nil, err
			}
			if !exists {
				invalid.Add(column, rejected)
				break
			}
			problem, err := upload.Rules.Problem(req, waiting.Use(req), token.Path, input.AttributeIn(req))
			if err != nil {
				return nil, err
			}
			if problem != "" {
				invalid.Add(column, problem)
				break
			}
			destination := upload.Destination(token.Name, token.Path)
			if err := waiting.Use(req).CopyToDisk(req, token.Path, upload.Storage.Use(req), destination); err != nil {
				deleteAll(req, settled.stored)
				return nil, err
			}
			settled.uploads = append(settled.uploads, storedFile{storage: waiting, path: token.Path})
			settled.stored = append(settled.stored, storedFile{storage: upload.Storage, path: destination})
			paths[i] = destination
			kept[destination] = token.Name
		}
		if len(invalid.Messages(column)) > 0 {
			continue
		}
		for _, path := range held {
			if !slices.Contains(paths, path) {
				settled.replaced = append(settled.replaced, storedFile{storage: upload.Storage, path: path})
			}
		}
		if err := setFiles(value.Addr().Interface(), paths, upload.Multiple); err != nil {
			return nil, err
		}
		if upload.Names != "" {
			if err := r.setFileNames(written, upload.Names, paths, kept, upload.Multiple); err != nil {
				return nil, err
			}
		}
	}
	if len(invalid) > 0 {
		deleteAll(req, settled.stored)
		return nil, &web.InputError{Fields: invalid}
	}

	return settled, nil
}

// setFiles sets the column at field to paths: a list's, or one file's path,
// or null for none.
func setFiles(field any, paths []string, multiple bool) error {
	var value any = paths
	if !multiple {
		value = nil
		if len(paths) > 0 {
			value = paths[0]
		}
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return err
	}

	return json.Unmarshal(encoded, field)
}

// storedNames returns the names that a names column's JSON value holds, by
// path: a list's object, or for one file, its name under "".
func storedNames(value jsontext.Value) map[string]string {
	names := map[string]string{}
	if len(value) == 0 {
		return names
	}
	var name string
	if json.Unmarshal(value, &name) == nil {
		names[""] = name
		return names
	}
	_ = json.Unmarshal(value, &names)

	return names
}

// setFileNames writes the names of the files at paths to the names column,
// which the save then writes with the form's other fields.
func (r *Resource[M, U]) setFileNames(written *written, column string, paths []string, names map[string]string, multiple bool) error {
	input, ok := r.input(column, OperationEdit)
	if !ok {
		return fmt.Errorf("halogen: the %s resource's file names column %s has no field", r.labels.Slug, column)
	}
	var value any
	if !multiple {
		value = nil
		if len(paths) > 0 {
			value = names[paths[0]]
			if value == "" {
				value = names[""]
			}
		}
	} else {
		byPath := map[string]string{}
		for _, path := range paths {
			byPath[path] = names[path]
		}
		value = byPath
	}
	encoded, err := json.Marshal(value)
	if err != nil {
		return err
	}
	field := written.scratch.Elem().FieldByIndex(input.Field.Index)
	if err := json.Unmarshal(encoded, field.Addr().Interface()); err != nil {
		return err
	}
	if !slices.ContainsFunc(written.inputs, func(written bind.Input) bool { return written.Field.Column == column }) {
		written.inputs = append(written.inputs, input)
	}

	return nil
}

// resourceImages is a resource whose table has image columns that read
// their images from a disk.
type resourceImages interface {
	// imageURLs puts the URLs of the images in place of their paths in the
	// page's records: a private image's signed URL only for a record whose
	// abilities in can, by its route key, hold view, and none for any other.
	imageURLs(ctx context.Context, records *schema.Records, can schema.RecordAbilities) error
}

func (r *Resource[M, U]) imageURLs(ctx context.Context, records *schema.Records, can schema.RecordAbilities) error {
	if len(r.list.Images) == 0 {
		return nil
	}
	var rows []schema.ResourceRecord
	switch {
	case records.Paginator != nil:
		rows = records.Paginator.Data
	case records.Simple != nil:
		rows = records.Simple.Data
	case records.Cursor != nil:
		rows = records.Cursor.Data
	}
	for _, row := range rows {
		var key any
		_ = json.Unmarshal(row[r.routeKey], &key)
		mayView := slices.Contains(can[fmt.Sprint(key)], schema.RecordAbilityView)
		for _, image := range r.list.Images {
			value, ok := row[image.Name]
			if !ok {
				continue
			}
			if !image.Storage.IsPublic() && !mayView {
				row[image.Name] = jsontext.Value("null")
				continue
			}
			paths, ok := pathsOf(value)
			if !ok {
				continue
			}
			urls := make([]string, len(paths))
			for i, path := range paths {
				url, err := image.Storage.URL(ctx, path)
				if err != nil {
					return err
				}
				urls[i] = url
			}
			var resolved any = urls
			var held any
			if json.Unmarshal(value, &held) == nil {
				if _, one := held.(string); one {
					resolved = urls[0]
				} else if held == nil {
					continue
				}
			}
			encoded, err := json.Marshal(resolved)
			if err != nil {
				return err
			}
			row[image.Name] = encoded
		}
	}

	return nil
}

// imageURLs puts the URLs of the images of the table's image columns in
// place of their paths in records, for a resource that has any.
func (pg *resourcePages[U]) imageURLs(ctx context.Context, records *schema.Records, can schema.RecordAbilities) error {
	images, ok := pg.resource.(resourceImages)
	if !ok {
		return nil
	}

	return images.imageURLs(ctx, records, can)
}
