package halogen

import (
	"context"
	"reflect"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/schema"
)

// guestForm gives page, a guest's View page of record, the resource's form
// in place of an infolist, which the page shows read-only, with no action,
// the labels of the records that its relationship selects hold of the
// related resources whose policies let a guest list them, and its files'
// URLs.
func (pg *resourcePages[U]) guestForm(r *web.Request, record any, page *pages.ResourcesView) error {
	shown, err := pg.resource.Declared(r)
	if err != nil {
		return err
	}
	if formed, ok := pg.resource.(interface {
		guestForm(ctx context.Context) (schema.Form, error)
	}); ok {
		if shown.Form, err = formed.guestForm(r); err != nil {
			return err
		}
	}
	if page.Resource, err = pg.panel.onceSchema(shown); err != nil {
		return err
	}
	attributes, err := pg.resource.Attributes(r, record)
	if err != nil {
		return err
	}
	page.FileURLs = inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) { return pg.fileURLs(ctx, attributes, true) })
	page.OptionLabels = inertia.Lazy(func(context.Context) (schema.OptionLabels, error) {
		guarded, ok := pg.resource.(interface {
			guestOptionLabels(ctx context.Context, record any, lists func(model reflect.Type) (bool, error)) (schema.OptionLabels, error)
		})
		if !ok {
			return schema.OptionLabels{}, nil
		}
		return guarded.guestOptionLabels(r, record, func(model reflect.Type) (bool, error) {
			related, ok := pg.panel.resourceOf(model)
			if !ok {
				return false, nil
			}
			return isAllowed(related.AuthorizeViewAny(r))
		})
	})

	return nil
}

// guestForm returns the resource's form as the guest on ctx sees it, which
// a guest's View page shows read-only in place of an infolist: the fields
// that their access lets them see.
func (r *Resource[M, U]) guestForm(ctx context.Context) (schema.Form, error) {
	access, err := bind.ResolveAccess(ctx, r.inputs)
	if err != nil {
		return schema.Form{}, err
	}

	return r.formFor(ctx, access)
}
