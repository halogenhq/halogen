package halogen

import (
	"context"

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
		form.Access, err = pg.resource.accessOn(r, pageReader, record)
		return schemaChanges{Form: &form}, err
	})
	attributes, err := pg.resource.attributes(r, pageReader, record)
	if err != nil {
		return err
	}
	page.FileURLs = inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
		return upload.FileURLs(ctx, pg.resource.formInputs(), attributes, true)
	})
	page.DownloadURLs = inertia.Lazy(func(ctx context.Context) (schema.FileURLs, error) {
		return upload.DownloadURLs(ctx, pg.resource.formInputs(), attributes, true)
	})
	page.FileDetails = pg.fileDetailsProp(attributes, func() (bool, error) { return true, nil })
	page.OptionLabels = inertia.Lazy(func(context.Context) (schema.OptionLabels, error) {
		return pg.resource.optionLabels(r, schema.OperationView, record)
	})

	return nil
}
