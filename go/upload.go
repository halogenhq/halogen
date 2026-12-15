package halogen

import (
	"cmp"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"net/http"
	"slices"
	"time"

	"go.laravel.com/auth"
	"go.laravel.com/cache"
	"go.laravel.com/config"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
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
		disks = append(disks, resource.transferDisks()...)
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
	uploadField(ctx context.Context, path string, operation schema.Operation) (bind.Input, error)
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
	if p.isOutsideTenant(r) {
		return p.ownUploadTarget(r, sent)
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
		if uploads, ok := owner.(uploadOwner); ok {
			for _, input := range uploads.uploadInputs() {
				largest = max(largest, largestUpload(input))
			}
		}
	}
	if limit := largest*1024 + 1<<20; limit > frameworkUploads {
		route.Limits(web.Limits{Uploads: limit})
	}
}

// uploadOwner is a resource or a page whose forms upload files.
type uploadOwner interface {
	uploadInputs() []bind.Input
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
func formUploadField(r *web.Request, resource anyResource, sent uploadRequest) (bind.Input, error) {
	uploads, ok := resource.(resourceUploads)
	if !ok {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	operation := schema.OperationCreate
	if sent.Record != "" {
		record, err := resource.find(r, sent.Record)
		if err != nil {
			return bind.Input{}, err
		}
		if err := resource.authorize(r, schema.RecordAbilityUpdate, record); err != nil {
			return bind.Input{}, err
		}
		operation = schema.OperationEdit
	} else if err := resource.authorizeCreate(r); err != nil {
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
func (p *Panel[U]) actionUploadField(r *web.Request, resource resourceFor[U], sent uploadRequest) (bind.Input, error) {
	pg := &resourcePages[U]{panel: p, resource: resource}
	var action *bind.Action
	var record any
	if sent.Record != "" {
		found, ok := pg.recordAction(sent.Action)
		if !ok || found.Kind == bind.ActionURL {
			return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
		}
		var err error
		if record, err = resource.find(r, sent.Record); err != nil {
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

	return upload.FieldAt(r, action.Inputs, sent.Field, schema.OperationCreate)
}

// resourceBySlug returns the panel's resource whose slug is slug, or nil.
func (p *Panel[U]) resourceBySlug(slug string) resourceFor[U] {
	for _, resource := range p.resources {
		if resource.Labels().Slug == slug {
			return resource
		}
	}

	return nil
}

func (r *Resource[M, U]) uploadField(ctx context.Context, path string, operation schema.Operation) (bind.Input, error) {
	return upload.FieldAt(ctx, r.inputs, path, operation)
}

func (r *Resource[M, U]) fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	return upload.FileURLs(ctx, r.inputs, attributes, canView)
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

// storeFiles stores the uploads that the request's file fields and editors
// submit, and those of its lists' items, and puts the stored paths in
// written's values in place of their tokens (see upload.StoreForm). record is the
// stored record on an edit, whose files may stay.
func (r *Resource[M, U]) storeFiles(req *web.Request, written *written, record *M) (*upload.Stored, error) {
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wireRecord(record); err != nil {
			return nil, err
		}
	}
	if attached, ok := upload.AttachedOf(req); ok && record != nil {
		key, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		attached.Key = fmt.Sprint(key)
	}
	names := func(column string) (bind.Input, bool) { return r.input(column, schema.OperationEdit) }
	settled, inputs, err := upload.StoreForm(req, files.ResourceTarget(r.labels.Slug), written.inputs, names, written.scratch, stored)
	written.inputs = inputs

	return settled, err
}

// storeModalFiles stores the uploads that the modal of action, one of the
// resource's, submits in input, the run's validated input, and returns the
// input with the stored paths in place of their tokens, and the files, which
// the run settles: committed once it succeeds, and deleted when it fails.
func (pg *resourcePages[U]) storeModalFiles(r *web.Request, action *bind.Action, input any) (any, *upload.Stored, error) {
	return storeActionFiles(r, files.ResourceActionTarget(pg.resource.Labels().Slug, action.Schema.Name), action, input)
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
	rows := recordRows(*records)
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
			paths, one, ok := upload.Paths(value)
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
			if one {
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
