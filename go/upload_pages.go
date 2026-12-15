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

type headerActionUploads[U auth.Authenticatable] interface {
	// "" for the home dashboard.
	uploadPath() string
	actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error)
}

func (pg *Page[D, U]) uploadPath() string { return pg.slug }

func (pg *Page[D, U]) actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error) {
	if err := pg.allows(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, pg.boundHeader, name, path)
}

func (c *CustomPage[U]) uploadPath() string { return c.slug }

func (c *CustomPage[U]) actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error) {
	if err := c.authorize(r, auth.User[U](r)); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, c.bound, name, path)
}

func (c *CustomPage[U]) uploadInputs() []bind.Input { return modalInputs(c.bound) }

func (d *Dashboard[U, F]) uploadPath() string { return d.slug }

func (d *Dashboard[U, F]) actionUploadField(r *web.Request, p *Panel[U], name, path string) (bind.Input, error) {
	if err := d.authorize(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, d.boundActions, name, path)
}

func (d *Dashboard[U, F]) uploadInputs() []bind.Input { return modalInputs(d.boundActions) }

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

func modalInputs(items []bind.ActionItem) []bind.Input {
	var inputs []bind.Input
	for _, action := range bind.Actions(items) {
		inputs = append(inputs, action.Inputs...)
	}

	return inputs
}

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

// The run settles the files: committed once it succeeds, and deleted when it fails.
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

// Only the page that registers a tenant posts outside one.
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
