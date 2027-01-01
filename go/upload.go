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
	"go.laravel.com/config"
	"go.laravel.com/inertia"
	"go.laravel.com/rate"
	"go.laravel.com/routing"
	"go.laravel.com/task"
	"go.laravel.com/validation"
	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/turn"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/internal/wire"
	"halogenhq.dev/halogen/schema"
)

// A minute, for one user in one panel.
var uploadLimit = rate.PerMinute(60)

const quotaLock = 30 * time.Second

// FilesDisk keeps the panel's files on the disk named disk, rather than the
// default disk: the uploads that wait for a save, the files of the exports
// and imports whose FileDisk names no other, and those that actions make.
// The panel authorizes each download. An action's file then opens with the
// disk's temporary URL, for about half an hour, and the others through the
// panel alone, so the disk must be private: the panel fails to boot when the
// configuration has no such disk, or when anyone may download its files, as
// from the public disk, a LocalDisk that is Public or a CloudDisk with a
// URL, unless AllowPublicFilesDisk. An S3 bucket's policy, which the panel
// can't read, decides whether its files are public. A panel that keeps the
// files of actions, as action.Definition's Downloads tells, also fails to
// boot on a LocalDisk without a Mount, which has no temporary URLs.
func (p *Panel[U]) FilesDisk(disk string) *Panel[U] {
	p.engine.checks.sets("FilesDisk")
	p.engine.filesDisk = disk

	return p
}

// AllowPublicFilesDisk lets the panel's FilesDisk, and an export's or an
// import's FileDisk, be a public disk, whose files anyone with their URL
// downloads: the users' uploads, the exports of the records they may list,
// the rows their imports failed on and the files of their actions. Only for
// a disk whose public URLs nobody can guess or list. Only the host sets it:
// the panel fails to boot when a plugin does.
func (p *Panel[U]) AllowPublicFilesDisk() *Panel[U] {
	p.engine.checks.hostOnly("AllowPublicFilesDisk")
	p.engine.allowsPublicFilesDisk = true

	return p
}

func (p *panel) filesDiskProblems(filesystems config.Filesystems) []error {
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
			problems = append(problems, fmt.Errorf("halogen: the %s panel: %s is %s, a public disk, from which anyone with a file's URL would download the users' uploads, exports, failed import rows and actions' files: name a private disk, such as local, or allow it with AllowPublicFilesDisk", p.id, owner, name))
		}
	}
	if name := disks[0][1]; !p.withoutUI && !signsLinks(filesystems, name, 0) {
		if action := p.keptFileAction(); action != "" {
			problems = append(problems, fmt.Errorf("halogen: the %s panel: its files disk is %s, a local disk that the application doesn't serve, so no link opens the file of the %s action: give the disk a Mount, or name another with FilesDisk", p.id, name, action))
		}
	}

	return problems
}

// A local disk without a mount has no temporary URLs. A read-through disk writes to its primary.
func signsLinks(filesystems config.Filesystems, name string, depth int) bool {
	switch disk := filesystems.Disks[name].(type) {
	case config.LocalDisk:
		return disk.Mount != ""
	case config.ReadThroughDisk:
		return depth > len(filesystems.Disks) || signsLinks(filesystems, disk.Primary, depth+1)
	}

	return true
}

func (r *resource) transferDisks() [][2]string {
	var disks [][2]string
	if r.resolved.export != nil && r.resolved.export.Disk != "" {
		disks = append(disks, [2]string{"the " + r.Labels().Slug + " resource's export file disk", r.resolved.export.Disk})
	}
	if r.resolved.imports != nil && r.resolved.imports.Disk != "" {
		disks = append(disks, [2]string{"the " + r.Labels().Slug + " resource's import file disk", r.resolved.imports.Disk})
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
	p.engine.checks.sets("MaxPendingUploadBytes")
	p.engine.maxPendingUploadBytes = bytes

	return p
}

func (p *panel) files() files.Storage {
	return files.Storage{Disk: p.filesDisk}
}

// What the upload is for, in the query string, which the panel authorizes
// before it reads the file.
type uploadRequest struct {
	Resource string `json:"resource"`
	// Page is the page's path under the panel, empty for the home dashboard.
	Page   validation.Sometimes[*string] `json:"page"`
	Action string                        `json:"action"`
	Field  string                        `json:"field"`
	Record string                        `json:"record"`
}

type uploadBody struct {
	File *web.Upload `json:"file"`
}

type uploadKey struct{}

// authorizedUpload is an upload that the user may send.
type authorizedUpload struct {
	sent     uploadRequest
	field    bind.Input
	target   files.Target
	document string
}

// A middleware, since the router reads the whole body before it calls a handler.
func (p *panel) authorizeUpload(r *web.Request, next web.Next) *web.Response {
	if _, err := rate.Attempt(r, "halogen.uploads:"+files.Owner(auth.ID(r)), uploadLimit); err != nil {
		return web.Fail(err)
	}
	sent, err := r.Query[uploadRequest]()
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

	return next(r.WithContext(context.WithValue(r.Context(), uploadKey{}, authorizedUpload{sent, field, target, document})))
}

// A file waits a day for a save in this session, checked by the field's rules, and only where the user may change it.
func (p *panel) upload(r *web.Request) *web.Response {
	owner, authorized := files.Owner(auth.ID(r)), r.Context().Value(uploadKey{}).(authorizedUpload)
	field := authorized.field
	var form uploadBody
	fileRules, _ := field.UploadRules()
	rules := append([]validation.Rule{rule.Required, rule.File}, fileRules.Validation()...)
	if err := r.ValidateInto(&form, validate.Field{Ptr: &form.File, Rules: validate.WithMessages(rules, nil), Label: field.AttributeIn(r)}); err != nil {
		return web.Fail(err)
	}
	binding := authorized.target.Binding(authorized.sent.Field)
	var token string
	var err error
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
		token, err = files.Keep(ctx, p.files(), owner, binding, r.Session().Token(), authorized.document, form.File)
		return err
	}
	if p.maxPendingUploadBytes > 0 {
		err = turn.Run(r, names.CacheKey("halogen.uploads.quota", auth.ID(r)), quotaLock, quotaLock, keep)
	} else {
		err = keep(r)
	}
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(map[string]string{"token": token})
}

func (p *panel) uploadTarget(r *web.Request, sent uploadRequest) (bind.Input, files.Target, error) {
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
	if owner, relation, ok := cutManagerPath(sent.Resource); ok {
		return p.managerUpload(r, owner, relation, sent)
	}
	resource, err := p.resourceAt(r, sent.Resource)
	if err != nil {
		return bind.Input{}, "", err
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
func (p *panel) uploadRoute(route *routing.Route) {
	route.Middleware(web.MiddlewareFunc(p.authorizeUpload))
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
	if rules, ok := input.UploadRules(); ok {
		largest = rules.MaxSize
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

func (r *resource) uploadInputs() []bind.Input {
	inputs := slices.Clone(r.resolved.inputs)
	for _, page := range r.recordPages() {
		inputs = append(inputs, page.uploadInputs()...)
	}
	for _, items := range r.resolved.actions.bound {
		for _, action := range bind.Actions(items) {
			inputs = append(inputs, action.Inputs...)
		}
	}
	for _, entry := range r.relationManagers() {
		for _, bound := range entry.manager.bound {
			inputs = append(inputs, bound.resolved.inputs...)
		}
	}

	return inputs
}

func formUploadField(r *web.Request, resource *resource, sent uploadRequest) (bind.Input, error) {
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

	return resource.uploadField(r, sent.Field, operation)
}

func (p *panel) actionUploadField(r *web.Request, resource *resource, sent uploadRequest) (bind.Input, error) {
	pg := &resourcePages{panel: p, resource: resource}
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
	if err := pg.shows(r, action, record); err != nil {
		return bind.Input{}, err
	}

	return upload.FieldAt(r, action.Inputs, sent.Field, schema.OperationCreate)
}

func (p *panel) resourceBySlug(slug string) *resource {
	for _, resource := range p.resources {
		if resource.Labels().Slug == slug {
			return resource
		}
	}

	return nil
}

func (r *resource) uploadField(ctx context.Context, path string, operation schema.Operation) (bind.Input, error) {
	return upload.FieldAt(ctx, r.resolved.inputs, path, operation)
}

func (r *resource) storeFiles(ctx context.Context, w write, written *written, record any) (*upload.Stored, error) {
	var stored schema.ResourceRecord
	if record != nil {
		var err error
		if stored, err = wire.Record(record); err != nil {
			return nil, err
		}
	}
	if attached, ok := upload.AttachedOf(ctx); ok && record != nil {
		key, err := r.recordKeyOf(record)
		if err != nil {
			return nil, err
		}
		attached.Key = fmt.Sprint(key)
	}
	names := func(column string) (bind.Input, bool) { return r.input(column, schema.OperationEdit) }
	inputs, items := slices.Clone(written.inputs), map[string][]any{}
	for _, list := range written.lists() {
		inputs = append(inputs, list.input)
		items[list.input.Field.Column] = list.items
	}
	settled, inputs, err := upload.StoreForm(ctx, w.session, files.ResourceTarget(r.labels.Slug), inputs, names, written.scratch, stored, items)
	written.inputs = slices.DeleteFunc(inputs, func(input bind.Input) bool { return input.Children != nil })
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		panel.keepHeld(settled, r)
	}

	return settled, err
}

// The files of the form's Openable fields, or nil without one.
func (pg *resourcePages) fileDetailsProp(attributes schema.ResourceRecord, viewer upload.Viewer) *inertia.Prop {
	inputs := pg.resource.formInputs()
	if !slices.ContainsFunc(inputs, upload.OpensFiles) {
		return nil
	}

	return inertia.Lazy(func(ctx context.Context) (schema.FileDetailsByPath, error) {
		return upload.FileDetails(ctx, inputs, attributes, viewer)
	})
}

// forViewer is the context of what shows record to a user whom the policy may not let view it: the list, an action's modal
// and the edit page, whose entries show a private file to whom View allows.
func (pg *resourcePages) forViewer(r *web.Request, record any) context.Context {
	return files.ForViewer(r, func() (bool, error) {
		return isAllowed(pg.authorize(r, schema.RecordAbilityView, record))
	})
}

// A private image has a URL for a user who may read its record. The pages keep what the policy said of each of rows.
func (pg *resourcePages) imageURLs(r *web.Request, rows []any, records *schema.Records) error {
	if len(pg.resource.resolved.list.Images) == 0 {
		return nil
	}
	readable := map[string]bool{}
	for _, row := range rows {
		key, err := pg.resource.routeKeyOf(row)
		if err != nil {
			return err
		}
		if readable[key], err = isAllowed(pg.authorize(r, schema.RecordAbilityView, row)); err != nil {
			return err
		}
	}

	return pg.resource.imageURLs(r, records, readable)
}

func (r *resource) imageURLs(ctx context.Context, records *schema.Records, readable map[string]bool) error {
	return imageURLs(ctx, r.resolved.list.Images, r.resolved.routeKey, records, readable)
}

// imageURLs puts the URL of each image in place of its path. A private image shows in the rows that readable holds, by
// their key under the column key.
func imageURLs(ctx context.Context, images []bind.ImageColumn, key string, records *schema.Records, readable map[string]bool) error {
	// An openable image costs a read of its disk.
	return task.Each(ctx, recordRows(*records), concurrentRows, func(ctx context.Context, row schema.ResourceRecord) error {
		return rowImageURLs(ctx, images, row, readable[keyOf(row[key])])
	})
}

const concurrentRows = 8

func rowImageURLs(ctx context.Context, images []bind.ImageColumn, row schema.ResourceRecord, mayRead bool) error {
	for _, image := range images {
		value, ok := row[image.Name]
		if !ok {
			continue
		}
		if !image.Storage.IsPublic() && !mayRead {
			row[image.Name] = jsontext.Value("null")
			continue
		}
		// A missing image stays as it is stored, null, "" or [], which
		// the column shows as its default image or its placeholder.
		paths, one, ok := upload.Paths(value)
		if !ok || len(paths) == 0 {
			continue
		}
		if image.Openable {
			images, err := image.Storage.OpenableImages(ctx, paths, false)
			if err != nil {
				return err
			}
			var resolved any = images
			if one {
				resolved = images[0]
			}
			if row[image.Name], err = json.Marshal(resolved); err != nil {
				return err
			}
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

	return nil
}
