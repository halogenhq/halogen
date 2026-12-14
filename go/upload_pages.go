package halogen

import (
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/auth"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// headerActionUploads is a page whose header actions' modals take uploads:
// a schema page, a custom page or a dashboard.
type headerActionUploads[U auth.Authenticatable] interface {
	// uploadPath returns the page's path under the panel, which the
	// renderer names the page of an upload by: "" for the home dashboard.
	uploadPath() string
	// actionUploadField returns the file field at path of the modal of the
	// header action that name names, which the page and the action must let
	// the user on r run, as the action's run asks.
	actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error)
}

func (pg *Page[D, U]) uploadPath() string { return pg.slug }

func (pg *Page[D, U]) actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error) {
	if err := pg.allows(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, pg.boundHeader, name, path)
}

func (c *RegisteredPage[U]) uploadPath() string { return c.slug }

func (c *RegisteredPage[U]) actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error) {
	if err := c.authorize(r, auth.User[U](r)); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, c.bound, name, path)
}

func (c *RegisteredPage[U]) uploadInputs() []bind.Input { return modalInputs(c.bound) }

func (d *Dashboard[U, F]) uploadPath() string { return d.slug }

func (d *Dashboard[U, F]) actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error) {
	if err := d.authorize(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, d.boundActions, name, path)
}

func (d *Dashboard[U, F]) uploadInputs() []bind.Input { return modalInputs(d.boundActions) }

// headerActionUploadField returns the file field at path of the modal of
// the action of items that name names, which the user on r may run: a 404
// when the page has no such action or its modal no such field.
func headerActionUploadField[U auth.Authenticatable](r *web.Request, p *Panel[U], items []bind.ActionItem, name, path string) (bind.Input, error) {
	action, ok := findAction(items, name)
	if !ok {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := (&resourcePages[U]{panel: p}).offers(r, action, nil); err != nil {
		return bind.Input{}, err
	}

	return upload.FieldAt(r, action.Inputs, path, schema.OperationCreate)
}

// modalInputs returns the fields of the modals of the actions of items.
func modalInputs(items []bind.ActionItem) []bind.Input {
	var inputs []bind.Input
	for _, action := range bind.Actions(items) {
		inputs = append(inputs, action.Inputs...)
	}

	return inputs
}

// headerActionPage returns the schema page, the custom page or the
// dashboard at path under the panel, or nil.
func (p *Panel[U]) headerActionPage(path string) headerActionUploads[U] {
	for _, page := range p.pages {
		if page, ok := page.(headerActionUploads[U]); ok && page.uploadPath() == path {
			return page
		}
	}
	for _, page := range p.customPages {
		if page.uploadPath() == path {
			return page
		}
	}
	for _, dashboard := range p.dashboards {
		if page, ok := dashboard.(headerActionUploads[U]); ok && page.uploadPath() == path {
			return page
		}
	}

	return nil
}

// storeActionFiles stores the uploads that the modal of action submits in
// input, the run's validated input, for target, and returns the input with
// the stored paths in place of their tokens, and the files, which the run
// settles: committed once it succeeds, and deleted when it fails.
func storeActionFiles(r *web.Request, target files.Target, action *bind.Action, input any) (any, *upload.Stored, error) {
	if !slices.ContainsFunc(action.Inputs, upload.TakesUploads) {
		return input, nil, nil
	}
	value := reflect.New(reflect.TypeOf(input))
	value.Elem().Set(reflect.ValueOf(input))
	names := func(column string) (bind.Input, bool) {
		return upload.InputAt(action.Inputs, column, schema.OperationCreate)
	}
	settled, _, err := upload.StoreForm(r, target, action.Inputs, names, value, nil)
	if err != nil {
		return nil, nil, err
	}

	return value.Elem().Interface(), settled, nil
}

// ownUploadTarget returns uploadTarget's file field for an upload to the
// panel's own path in a panel with tenants, which only the pages outside
// any tenant post to: the page that registers a tenant. Every other target
// lives under a tenant, and is a 404 here.
func (p *Panel[U]) ownUploadTarget(r *web.Request, sent uploadRequest) (bind.Input, files.Target, error) {
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	registration := p.tenantOptions.registration
	path, ok := sent.Page.Get()
	if !ok || path == nil || registration == nil || *path != registration.pageSlug() || sent.Resource != "" || sent.Action != "" || sent.Field == "" {
		return bind.Input{}, "", notFound
	}
	field, err := registration.uploadField(r, sent.Field)

	return field, files.PageTarget(*path), err
}
