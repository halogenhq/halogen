package halogen

import (
	"context"
	"reflect"

	"go.laravel.com/inertia"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/pages"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages) guestForm(r *web.Request, record any, page *pages.ResourcesView) error {
	page.Resource = schemaProp(r, &pg.panel.broadcasting, pg.resource, func() (schemaChanges, error) {
		form, err := answerForm(r, pg.resource)
		if err != nil {
			return schemaChanges{}, err
		}
		form.Access, err = pg.resource.onRecord(r, form.Access, record)
		return schemaChanges{Form: &form}, err
	})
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
