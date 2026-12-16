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
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// A minute, for one user in one panel.
var uploadLimit = rate.PerMinute(60)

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

// An S3 bucket's policy decides for its own, out of the panel's sight.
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

func (p *Panel[U]) files() files.Storage {
	return files.Storage{Disk: p.filesDisk}
}

type uploadRequest struct {
	Resource string `json:"resource"`
	// Page is the page's path under the panel, empty for the home dashboard.
	Page   validation.Sometimes[*string] `json:"page"`
	Action string                        `json:"action"`
	Field  string                        `json:"field"`
	Record string                        `json:"record"`
	File   *web.Upload                   `json:"file"`
}

type resourceUploads interface {
	uploadField(ctx context.Context, path string, operation schema.Operation) (bind.Input, error)
	// A private file has a URL only when canView.
	fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error)
}

// A file waits a day for a save in this session, checked by the field's rules, and only where the user may change it.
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

// A mebibyte more than the largest MaxSize, for the request's other fields, when that is over the framework's limit.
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

type uploadOwner interface {
	uploadInputs() []bind.Input
}

// web/kernel.go's limit of a request with files, 16 MiB, which a field without a MaxSize keeps.
const frameworkUploads = 16 << 20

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

func (pg *resourcePages[U]) fileURLs(ctx context.Context, attributes schema.ResourceRecord, canView bool) (schema.FileURLs, error) {
	uploads, ok := pg.resource.(resourceUploads)
	if !ok {
		return schema.FileURLs{}, nil
	}

	return uploads.fileURLs(ctx, attributes, canView)
}

func (r *Resource[M, U]) storeFiles(req *web.Request, written *written, record *M) (*upload.Stored, error) {
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wire.Record(record); err != nil {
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

// The run settles the files: committed once it succeeds, and deleted when it fails.
func (pg *resourcePages[U]) storeModalFiles(r *web.Request, action *bind.Action, input any) (any, *upload.Stored, error) {
	return storeActionFiles(r, files.ResourceActionTarget(pg.resource.Labels().Slug, action.Schema.Name), action, input)
}

type resourceImages interface {
	// A private image has a signed URL only for a record whose abilities in can, by its route key, hold view.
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

func (pg *resourcePages[U]) imageURLs(ctx context.Context, records *schema.Records, can schema.RecordAbilities) error {
	images, ok := pg.resource.(resourceImages)
	if !ok {
		return nil
	}

	return images.imageURLs(ctx, records, can)
}
