package halogen

import (
	"cmp"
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
	"time"

	laravel "go.laravel.com"
	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/date"
	"go.laravel.com/db"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/richcontent"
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

// FilesDisk keeps the panel's files on the disk named disk, rather than the
// default disk: the uploads that wait for a save, and the files of the
// exports and imports whose FileDisk names no other. The panel serves them
// only through its own authorized downloads, so the disk must be private:
// the panel fails to boot when the configuration has no such disk, or when
// anyone may download its files, as from the public disk, a LocalDisk that
// is Public or a CloudDisk with a URL, unless AllowPublicFilesDisk. An S3
// bucket's policy, which the panel can't read, decides whether its files
// are public.
func (p *Panel[U]) FilesDisk(disk string) *Panel[U] {
	p.checks.sets("FilesDisk")
	p.filesDisk = disk

	return p
}

// AllowPublicFilesDisk lets the panel's FilesDisk, and an export's or an
// import's FileDisk, be a public disk, whose files anyone with their URL
// downloads: the users' uploads, the exports of the records they may list
// and the rows their imports failed on. Only for a disk whose public URLs
// nobody can guess or list.
func (p *Panel[U]) AllowPublicFilesDisk() *Panel[U] {
	p.allowsPublicFilesDisk = true

	return p
}

// filesDiskProblems returns the problems of the disks that keep the panel's
// files, its own and those that its resources' exports and imports name:
// one that filesystems doesn't configure, and one that is public while the
// panel doesn't AllowPublicFilesDisk.
func (p *Panel[U]) filesDiskProblems(filesystems config.Filesystems) []error {
	disks := [][2]string{{"the panel's files disk", cmp.Or(p.filesDisk, filesystems.Default)}}
	for _, resource := range p.resources {
		if transfers, ok := resource.(interface{ transferDisks() [][2]string }); ok {
			disks = append(disks, transfers.transferDisks()...)
		}
	}
	var problems []error
	for _, disk := range disks {
		owner, name := disk[0], disk[1]
		if _, ok := filesystems.Disks[name]; !ok {
			problems = append(problems, fmt.Errorf("halogen: the %s panel: %s is %s, which the configuration's Filesystems.Disks doesn't have: add the disk, or name another", p.id, owner, name))
		} else if !p.allowsPublicFilesDisk && isPublicDisk(filesystems, name, 0) {
			problems = append(problems, fmt.Errorf("halogen: the %s panel: %s is %s, a public disk, from which anyone with a file's URL would download the users' uploads, exports and failed import rows: name a private disk, such as local, or allow it with AllowPublicFilesDisk", p.id, owner, name))
		}
	}

	return problems
}

// transferDisks returns the disks that the resource's export and import,
// and its relation managers', name, each after what names it.
func (r *Resource[M, U]) transferDisks() [][2]string {
	var disks [][2]string
	if r.export != nil && r.export.Disk != "" {
		disks = append(disks, [2]string{"the " + r.Labels().Slug + " resource's export file disk", r.export.Disk})
	}
	if r.imports != nil && r.imports.Disk != "" {
		disks = append(disks, [2]string{"the " + r.Labels().Slug + " resource's import file disk", r.imports.Disk})
	}
	for _, entry := range r.managers {
		disks = append(disks, entry.manager.transferDisks()...)
	}

	return disks
}

// isPublicDisk reports whether anyone may download the files of the disk
// named name: a local disk that is public, a Laravel Cloud bucket with a
// public URL, or a read-through disk over either. An S3 bucket's policy
// decides for its own, out of the panel's sight.
func isPublicDisk(filesystems config.Filesystems, name string, depth int) bool {
	// A read-through disk that reads through itself, however far, would
	// never end.
	if depth > len(filesystems.Disks) {
		return false
	}
	switch disk := filesystems.Disks[name].(type) {
	case config.LocalDisk:
		return disk.Public
	case config.CloudDisk:
		return disk.URL != ""
	case config.ReadThroughDisk:
		return isPublicDisk(filesystems, disk.Primary, depth+1) || isPublicDisk(filesystems, disk.Fallback, depth+1)
	}

	return false
}

// MaxPendingUploadBytes caps the bytes of the uploads that each user keeps
// waiting for a save, within their day: an upload past it is a 422 until the
// user saves or the prune deletes the others.
func (p *Panel[U]) MaxPendingUploadBytes(bytes int64) *Panel[U] {
	p.checks.sets("MaxPendingUploadBytes")
	p.maxPendingUploadBytes = bytes

	return p
}

// files returns where the panel's uploads wait.
func (p *Panel[U]) files() files.Storage {
	return files.Storage{Disk: p.filesDisk}
}

// uploadRequest is the body of POST {panel}/uploads, as the contract's
// UploadRequest describes it, with the file.
type uploadRequest struct {
	Resource string `json:"resource"`
	// Page is the page's path under the panel, empty for the home dashboard.
	Page   validation.Sometimes[*string] `json:"page"`
	Action string                        `json:"action"`
	Field  string                        `json:"field"`
	Record string                        `json:"record"`
	File   *web.Upload                   `json:"file"`
}

// resourceUploads is a resource with file fields.
type resourceUploads interface {
	// uploadField returns the file field at path that the user on ctx may
	// write on operation's page, or a 404 when path names none, and a 403
	// when the user may not write it.
	uploadField(ctx context.Context, path string, operation Operation) (bind.Input, error)
	// fileURLs returns the URLs of the files that attributes, a record as
	// the user sees it, holds in its file fields and in those of its lists'
	// items: a private file's only when canView.
	fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error)
}

// upload answers POST {panel}/uploads with the token of the file that the
// request uploads for a field, {"token"}: of a resource's form, on a create,
// which the user must be allowed, or with record, on an edit of a record in
// their reach, which they must be allowed to update; or with action, of the
// modal of one of the resource's actions, which the record offers the user,
// or without record, one that runs on no record and that they may run, as
// its run asks. The field is a file field or an editor, of the form or of a
// list's items, as speakers.headshot or sections.sponsor.logo, and the user
// must be allowed to change it. The file passes the field's rules, labelled
// with the field's label, and waits on the panel's files disk for a day,
// for a save of the form, or a run of the action, in this session. A user
// uploads 60 files a minute, and with MaxPendingUploadBytes, keeps no more
// bytes waiting. A schema page's form, with the page's slug in place of a
// resource's, takes uploads for a user who may open and submit it; a page's
// header action takes none, and is a 404.
func (p *Panel[U]) upload(r *web.Request) *web.Response {
	owner := files.Owner(auth.ID(r))
	if _, err := rate.Attempt(r, "halogen.uploads:"+owner, uploadLimit); err != nil {
		return web.Fail(err)
	}
	sent, err := r.Bind[uploadRequest]()
	if err != nil {
		return web.Fail(err)
	}
	field, target, err := p.uploadTarget(r, sent)
	if err != nil {
		return web.Fail(err)
	}
	document, err := p.uploadDocument(r, sent, field)
	if err != nil {
		return web.Fail(err)
	}
	var form uploadRequest
	rules := append([]validation.Rule{rule.Required, rule.File}, field.Upload.Rules.Validation()...)
	if err := r.ValidateInto(&form, validate.Field{Ptr: &form.File, Rules: rules, Label: field.AttributeIn(r)}); err != nil {
		return web.Fail(err)
	}
	binding := target.Binding(sent.Field)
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
		token, err = files.Keep(ctx, p.files(), owner, binding, r.Session().Token(), document, form.File)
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

// uploadTarget returns the file field that sent names, of a resource's form
// or action's modal, of a schema page's form, or of the modal of a schema
// page's, a custom page's or a dashboard's header action, and where its
// uploads go.
func (p *Panel[U]) uploadTarget(r *web.Request, sent uploadRequest) (bind.Input, files.Target, error) {
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	if sent.Field == "" {
		return bind.Input{}, "", notFound
	}
	if sentPath, ok := sent.Page.Get(); ok {
		path := ""
		if sentPath != nil {
			path = *sentPath
		}
		if sent.Resource != "" {
			return bind.Input{}, "", notFound
		}
		if sent.Action != "" {
			page := p.headerActionPage(path)
			if page == nil {
				return bind.Input{}, "", notFound
			}
			field, err := page.actionUploadField(r, p, sent.Action, sent.Field)

			return field, files.PageActionTarget(path, sent.Action), err
		}
		page := p.pageBySlug(path)
		if page == nil {
			return p.recordUpload(r, path, sent.Field)
		}
		field, err := page.uploadField(r, sent.Field)

		return field, files.PageTarget(path), err
	}
	resource := p.resourceBySlug(sent.Resource)
	if resource == nil {
		return bind.Input{}, "", notFound
	}
	slug := resource.Labels().Slug
	if sent.Action != "" {
		field, err := p.actionUploadField(r, resource, sent)
		return field, files.ResourceActionTarget(slug, sent.Action), err
	}
	field, err := formUploadField(r, resource, sent)

	return field, files.ResourceTarget(slug), err
}

// uploadRoute lets the uploads route take the largest file that a file
// field of the panel's resources, of their actions' modals, of its pages'
// forms or of its pages' header actions' modals allows, with a mebibyte for
// the request's other fields, when that is more than Laravel for Go's 16 MiB
// for a request with files (web/kernel.go), which a field without a MaxSize
// keeps.
func (p *Panel[U]) uploadRoute(route *routing.Route) {
	var largest int64
	owners := make([]any, 0, len(p.resources)+len(p.pages)+len(p.customPages)+len(p.dashboards))
	for _, resource := range p.resources {
		owners = append(owners, resource)
	}
	for _, page := range p.pages {
		owners = append(owners, page)
	}
	for _, page := range p.customPages {
		owners = append(owners, page)
	}
	for _, dashboard := range p.dashboards {
		owners = append(owners, dashboard)
	}
	for _, owner := range owners {
		if uploads, ok := owner.(interface{ uploadInputs() []bind.Input }); ok {
			for _, input := range uploads.uploadInputs() {
				largest = max(largest, largestUpload(input))
			}
		}
	}
	if limit := largest*1024 + 1<<20; limit > frameworkUploads {
		route.Limits(web.Limits{Uploads: limit})
	}
}

// frameworkUploads is Laravel for Go's limit of a request with files.
const frameworkUploads = 16 << 20

// largestUpload returns the largest MaxSize, in kilobytes, of input and of
// its items' file fields.
func largestUpload(input bind.Input) int64 {
	var largest int64
	if input.Upload != nil {
		largest = input.Upload.Rules.MaxSize
	}
	if input.Items != nil {
		for _, kind := range input.Items.Kinds {
			for _, item := range kind.Inputs {
				largest = max(largest, largestUpload(item))
			}
		}
	}

	return largest
}

func (r *Resource[M, U]) uploadInputs() []bind.Input {
	inputs := slices.Clone(r.inputs)
	for _, page := range r.recordPages() {
		inputs = append(inputs, page.recordForm().uploadInputs()...)
	}
	for _, items := range r.actions.bound {
		for _, action := range bind.Actions(items) {
			inputs = append(inputs, action.Inputs...)
		}
	}

	return inputs
}

// formUploadField returns the file field at sent's field of resource's
// form: a create's, which the user must be allowed, or with sent's record,
// an edit's of that record, in the user's reach, which they must be allowed
// to update.
func formUploadField(r *web.Request, resource AnyResource, sent uploadRequest) (bind.Input, error) {
	uploads, ok := resource.(resourceUploads)
	if !ok {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	operation := OperationCreate
	if sent.Record != "" {
		record, err := resource.Find(r, sent.Record)
		if err != nil {
			return bind.Input{}, err
		}
		if err := resource.Authorize(r, schema.RecordAbilityUpdate, record); err != nil {
			return bind.Input{}, err
		}
		operation = OperationEdit
	} else if err := resource.AuthorizeCreate(r); err != nil {
		return bind.Input{}, err
	}

	return uploads.uploadField(r, sent.Field, operation)
}

// actionUploadField returns the file field at sent's field of the modal of
// resource's action that sent names: with sent's record, an action that the
// record, in the user's reach, offers them, or else one that runs on no
// record and that they may run, as its run asks. The modal's fields upload
// as a create's form does. An action that the resource offers nowhere, or
// whose modal has no file field at the path, is a 404.
func (p *Panel[U]) actionUploadField(r *web.Request, resource AnyResource, sent uploadRequest) (bind.Input, error) {
	pg := &resourcePages[U]{panel: p, resource: resource}
	var action *bind.Action
	var record any
	if sent.Record != "" {
		found, ok := pg.recordAction(sent.Action)
		if !ok || found.Kind == bind.ActionURL {
			return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		var err error
		if record, err = resource.Find(r, sent.Record); err != nil {
			return bind.Input{}, err
		}
		action = found
	} else {
		found, ok := pg.recordLessAction(sent.Action)
		if !ok {
			return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		action = found
	}
	if err := pg.offers(r, action, record); err != nil {
		return bind.Input{}, err
	}

	return uploadFieldAt(r, action.Inputs, sent.Field, OperationCreate)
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
	return uploadFieldAt(ctx, r.inputs, path, operation)
}

// uploadFieldAt returns the field at path among inputs, a form's or a
// modal's, that takes uploads, such as cover, a repeater item's
// speakers.headshot or a builder block's sections.sponsor.logo, which the
// user on ctx may write on operation's page: a 404 when path names no such
// field, and a 403 when the user may not change it, or the list that holds
// it.
func uploadFieldAt(ctx context.Context, inputs []bind.Input, path string, operation Operation) (bind.Input, error) {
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
func locateField(inputs []bind.Input, path string, operation Operation) (owner, field bind.Input, found bool) {
	head, rest, nested := strings.Cut(path, ".")
	owner, found = inputAt(inputs, head, operation)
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
		field, found = inputAt(kind.Inputs, head, operation)
	}

	return owner, field, found
}

// inputAt returns the field of inputs whose column is column, the one that
// operation writes when two share it.
func inputAt(inputs []bind.Input, column string, operation Operation) (bind.Input, bool) {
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

// takesUploads reports whether input takes uploads, or a field of its
// items does.
func takesUploads(input bind.Input) bool {
	if input.Upload != nil {
		return true
	}
	if input.Items == nil {
		return false
	}
	for _, kind := range input.Items.Kinds {
		if slices.ContainsFunc(kind.Inputs, takesUploads) {
			return true
		}
	}

	return false
}

func (r *Resource[M, U]) fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	return fileURLsOf(ctx, r.inputs, attributes, canView)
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

// fileURLsOf returns the URLs of the files that attributes holds in the
// fields of inputs that take uploads, and in those of their lists' items,
// by the path of their field, such as cover, speakers.headshot or
// sections.sponsor.logo, and then by the file's path, which the edit and
// View pages preview them with. A private file has a URL only when canView
// says that the user may view the record: the edit page requires only that
// they may update it.
func fileURLsOf(ctx context.Context, inputs []bind.Input, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	values := map[string]any{}
	var lists []bind.Input
	held := map[string]*heldFiles{}
	for _, input := range inputs {
		raw, ok := attributes[input.Field.Column]
		if !ok || !takesUploads(input) {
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

// pathsOf returns the paths or tokens that a file field's JSON value holds:
// none for null, one for a string, and each of a list's, or false for any
// other value.
func pathsOf(value jsontext.Value) ([]string, bool) {
	return filePaths(decoded(value))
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

// storedFile is a file on a disk.
type storedFile struct {
	storage files.Storage
	path    string
}

// storedFiles is the files that a save, or an action's run, stored: once it
// commits, it deletes the uploads it took, but those of a collaborative
// document, whose draft holds their tokens until settleAttachments settles
// it, and the files that the record no longer holds; when it fails before
// anything could hold the copies it made, it deletes them, and the uploads
// stay for the user to save again.
type storedFiles struct {
	uploads  []storedFile
	stored   []storedFile
	replaced []storedFile
	// held is whether the database may hold the stored files whatever comes
	// after: a write reached it outside a transaction that the failure rolls
	// back.
	held bool
}

// hold marks the stored files as ones that the database may hold from now
// on, unless the write on ctx runs in a transaction that Halogen opened for
// it, which its failure rolls back.
func (s *storedFiles) hold(ctx context.Context) {
	if s != nil && !rollsBack(ctx) {
		s.held = true
	}
}

// settle commits the files once the outermost transaction of ctx commits,
// when err, the save's outcome, is nil or comes after the database took
// them, or else deletes the copies, and returns err. A commit that never
// comes leaves the copies where they are, since nothing tells of a rollback.
func (s *storedFiles) settle(ctx context.Context, err error) error {
	if s == nil {
		return err
	}
	if err != nil && !s.held {
		deleteAll(ctx, s.stored)
		return err
	}
	committed := db.AfterCommit(ctx, func(ctx context.Context) error {
		deleteAll(ctx, slices.Concat(s.uploads, s.replaced))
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

// inWriteTransaction runs write in a transaction whose failure rolls back
// what write did, with the context that says so.
func inWriteTransaction(ctx context.Context, write func(ctx context.Context) error) error {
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

// deleteAll deletes each file, and reports a file that it can't delete, as
// the save that settles them already happened.
func deleteAll(ctx context.Context, all []storedFile) {
	for _, file := range all {
		if err := file.storage.Use(ctx).Delete(ctx, file.path); err != nil {
			laravel.Report(ctx, err)
		}
	}
}

// storeFiles stores the uploads that the request's file fields and editors
// submit, and those of its lists' items, and puts the stored paths in
// written's values in place of their tokens (see storeForm). record is the
// stored record on an edit, whose files may stay.
func (r *Resource[M, U]) storeFiles(req *web.Request, written *written, record *M) (*storedFiles, error) {
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wireRecord(record); err != nil {
			return nil, err
		}
	}
	if attached, ok := req.Context().Value(attachedKey{}).(*attachedDocuments); ok && record != nil {
		key, err := r.RecordKey(record)
		if err != nil {
			return nil, err
		}
		attached.key = fmt.Sprint(key)
	}
	names := func(column string) (bind.Input, bool) { return r.input(column, OperationEdit) }
	settled, inputs, err := storeForm(req, files.ResourceTarget(r.labels.Slug), written.inputs, names, written.scratch, stored)
	written.inputs = inputs

	return settled, err
}

// storeModalFiles stores the uploads that the modal of action, one of the
// resource's, submits in input, the run's validated input, and returns the
// input with the stored paths in place of their tokens, and the files, which
// the run settles: committed once it succeeds, and deleted when it fails.
func (pg *resourcePages[U]) storeModalFiles(r *web.Request, action *bind.Action, input any) (any, *storedFiles, error) {
	return storeActionFiles(r, files.ResourceActionTarget(pg.resource.Labels().Slug, action.Schema.Name), action, input)
}

// storeForm stores the uploads that written, the fields that a save or a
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
func storeForm(req *web.Request, target files.Target, written []bind.Input, names func(column string) (bind.Input, bool), scratch reflect.Value, stored schema.ResourceRecord) (*storedFiles, []bind.Input, error) {
	if !slices.ContainsFunc(written, takesUploads) {
		return nil, written, nil
	}
	s := newSettling(req, target)
	values := map[string]any{}
	var lists []bind.Input
	for _, input := range written {
		if !takesUploads(input) {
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
		input, ok := inputAt(written, column, OperationCreate)
		if !ok {
			if input, ok = names(column); !ok {
				deleteAll(req, settled.stored)
				return nil, written, fmt.Errorf("halogen: the file names column %s has no field in its form", column)
			}
			written = append(written, input)
		}
		if err := setPlain(scratch.Elem().FieldByIndex(input.Field.Index), value); err != nil {
			deleteAll(req, settled.stored)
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
	replaced []storedFile
	attached *attachedDocuments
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

	attached, _ := req.Context().Value(attachedKey{}).(*attachedDocuments)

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
			s.replaced = append(s.replaced, storedFile{storage: upload.Storage, path: path})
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
				if input.Items != nil && takesUploads(input) {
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
func (s *settling) copy() (*storedFiles, error) {
	settled := &storedFiles{replaced: s.replaced}
	for _, pending := range s.pending {
		waiting := files.Storage{Disk: pending.token.Disk}
		if err := waiting.Use(s.req).CopyToDisk(s.req, pending.token.Path, pending.storage.Use(s.req), pending.destination); err != nil {
			deleteAll(s.req, settled.stored)
			return nil, err
		}
		upload := storedFile{storage: waiting, path: pending.token.Path}
		if document := pending.token.Document; document != "" && s.attached != nil && document == s.attached.key {
			if s.attached.waiting == nil {
				s.attached.waiting = map[string]storedFile{}
			}
			s.attached.waiting[pending.id] = upload
		} else {
			settled.uploads = append(settled.uploads, upload)
		}
		settled.stored = append(settled.stored, storedFile{storage: pending.storage, path: pending.destination})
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
			// A missing image stays as it is stored, null, "" or [], which
			// the column shows as its default image or its placeholder.
			paths, ok := pathsOf(value)
			if !ok || len(paths) == 0 {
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
			if _, one := decoded(value).(string); one {
				resolved = urls[0]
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
