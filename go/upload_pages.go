package halogen

import (
	"context"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

type headerActionUploads interface {
	// "" for the home dashboard.
	uploadPath() string
	actionUploadField(r *web.Request, p *panel, name, path string) (bind.Input, error)
}

func (pg *schemaPage) uploadPath() string { return pg.slug }

func (pg *schemaPage) actionUploadField(r *web.Request, p *panel, name, path string) (bind.Input, error) {
	if err := pg.allows(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, pg.boundHeader, name, path)
}

func (c *customPage) uploadPath() string { return c.slug }

func (c *customPage) actionUploadField(r *web.Request, p *panel, name, path string) (bind.Input, error) {
	if err := c.authorize(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, c.bound, name, path)
}

func (c *customPage) uploadInputs() []bind.Input { return modalInputs(c.bound) }

func (d *dashboard) uploadPath() string { return d.slug }

func (d *dashboard) actionUploadField(r *web.Request, p *panel, name, path string) (bind.Input, error) {
	if err := d.authorize(r); err != nil {
		return bind.Input{}, err
	}

	return headerActionUploadField(r, p, d.boundActions, name, path)
}

func (d *dashboard) uploadInputs() []bind.Input { return modalInputs(d.boundActions) }

func headerActionUploadField(r *web.Request, p *panel, items []bind.ActionItem, name, path string) (bind.Input, error) {
	action, ok := findAction(items, name)
	if !ok {
		return bind.Input{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if err := (&resourcePages{panel: p}).shows(r, action, nil); err != nil {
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

func (p *panel) headerActionPage(path string) headerActionUploads {
	for _, page := range p.pages {
		if page.uploadPath() == path {
			return page
		}
	}
	for _, page := range p.customPages {
		if page.uploadPath() == path {
			return page
		}
	}
	for _, dashboard := range p.dashboards {
		if dashboard.uploadPath() == path {
			return dashboard
		}
	}

	return nil
}

// The run settles the files: committed once it succeeds, and deleted when it fails.
func storeActionFiles(ctx context.Context, run actionRun, target files.Target) (any, *upload.Stored, error) {
	if !slices.ContainsFunc(run.action.Inputs, upload.TakesUploads) {
		return run.input, nil, nil
	}
	value := reflect.New(reflect.TypeOf(run.input))
	value.Elem().Set(reflect.ValueOf(run.input))
	names := func(column string) (bind.Input, bool) {
		return upload.InputAt(run.action.Inputs, column, schema.OperationCreate)
	}
	settled, _, err := upload.StoreForm(ctx, run.session, target, run.action.Inputs, names, value, nil, nil)
	if err != nil {
		return nil, nil, err
	}

	return value.Elem().Interface(), settled, nil
}

// Only the page that registers a tenant posts outside one.
func (p *panel) ownUploadTarget(r *web.Request, sent uploadRequest) (bind.Input, files.Target, error) {
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	registration := p.tenantOptions.registration
	path, ok := sent.Page.Get()
	if !ok || path == nil || registration == nil || *path != registration.path() || sent.Resource != "" || sent.Action != "" || sent.Field == "" {
		return bind.Input{}, "", notFound
	}
	field, err := registration.uploadField(r, sent.Field)

	return field, files.PageTarget(*path), err
}
