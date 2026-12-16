package halogen

import (
	"context"
	"reflect"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages[U]) guestForm(r *web.Request, record any, page *pages.ResourcesView) error {
	shown, err := pg.resource.declaredFor(r)
	if err != nil {
		return err
	}
	if shown.Form, err = pg.resource.guestForm(r); err != nil {
		return err
	}
	if page.Resource, err = pg.panel.onceSchema(shown); err != nil {
		return err
	}
	attributes, err := pg.resource.attributes(r, record)
	if err != nil {
		return err
	}
	page.FileURLs = inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
		return upload.FileURLs(ctx, pg.resource.formInputs(), attributes, true)
	})
	page.DownloadURLs = inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
		return upload.DownloadURLs(ctx, pg.resource.formInputs(), attributes, true)
	})
	page.OptionLabels = inertia.Lazy(func(context.Context) (schema.OptionLabels, error) {
		return pg.resource.guestOptionLabels(r, record, func(model reflect.Type) (bool, error) {
			related, ok := pg.panel.resourceOf(model)
			if !ok {
				return false, nil
			}
			return isAllowed(related.authorizeViewAny(r))
		})
	})

	return nil
}

func (r *Resource[M, U]) guestForm(ctx context.Context) (schema.Form, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return schema.Form{}, err
	}

	return r.formFor(ctx, access)
}
