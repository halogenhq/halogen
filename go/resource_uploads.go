package halogen

import (
	"context"
	"net/http"
	"strings"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/files"
	"halogenhq.dev/halogen/schema"
)

func pagePath(ctx context.Context, fallback string) string {
	if frame, ok := ctx.Value(recordFrameKey{}).(recordFrame); ok {
		return frame.path
	}
	return fallback
}

type recordForm interface {
	submitter(context.Context) (schema.Operation, error)
	reach(context.Context, schema.Operation) (reach, error)
	uploadField(context.Context, string) (bind.Input, error)
	uploadInputs() []bind.Input
}

func (rp *RecordPage[D, M, U]) recordForm() recordForm { return rp.page }

func (p *Panel[U]) recordUpload(r *web.Request, path, field string) (bind.Input, files.Target, error) {
	denied := web.Errorf(http.StatusNotFound, "Not Found")
	parts := strings.Split(path, "/")
	n := len(parts)
	if n < 3 {
		return bind.Input{}, "", denied
	}
	resource := p.resourceBySlug(strings.Join(parts[:n-2], "/"))
	if resource == nil && n >= 5 {
		parent := p.resourceBySlug(strings.Join(parts[:n-4], "/"))
		if parent != nil {
			resource = p.nestedChild(parent, parts[n-3])
			r.SetPathValue("parent", parts[n-4])
		}
	}
	if resource == nil || parentOf(resource) != nil && r.PathValue("parent") == "" {
		return bind.Input{}, "", denied
	}
	pg := resourcePages[U]{panel: p, resource: resource}
	page, req, err := pg.formOnRecord(r, parts[n-2], parts[n-1])
	if err != nil {
		return bind.Input{}, "", err
	}
	input, err := page.uploadField(req, field)
	return input, files.PageTarget(path), err
}

func (pg *resourcePages[U]) formOnRecord(r *web.Request, key, slug string) (recordForm, *web.Request, error) {
	bound, err := pg.resolve(r)
	if err != nil {
		return nil, nil, err
	}
	page := bound.recordPageAt(slug)
	if page == nil {
		return nil, nil, web.Errorf(http.StatusNotFound, "Not Found")
	}
	record, err := bound.resource.Find(r, key)
	if err != nil {
		return nil, nil, err
	}
	if err := bound.resource.Authorize(r, schema.RecordAbilityView, record); err != nil {
		return nil, nil, err
	}
	frame := recordFrame{resource: bound.resource}
	r = r.WithContext(context.WithValue(r.Context(), recordFrameKey{}, frame))
	return page.recordForm(), onRecord(r, record), nil
}

func (pg *resourcePages[U]) recordOptions(r *web.Request) *web.Response {
	page, r, err := pg.formOnRecord(r, r.PathValue("record"), r.PathValue("page"))
	if err != nil {
		return web.Fail(err)
	}
	operation, err := page.submitter(r)
	if err != nil {
		return web.Fail(err)
	}
	access, err := page.reach(r, operation)
	if err != nil {
		return web.Fail(err)
	}
	field := r.PathValue("field")
	for _, input := range access.inputs {
		if input.Field.Column != field || input.Options == nil {
			continue
		}
		if operation == schema.OperationView || !access.isShown(field) || !access.isWritable(field) {
			return web.Abort(http.StatusForbidden)
		}
		query := optionsQuery(r)
		if input.Related != nil {
			query.Related, err = pg.related(r, input.Related)
			if err != nil {
				return web.Fail(err)
			}
		}
		options, err := input.Options(r, boundQuery(r, query))
		if err != nil {
			return web.Fail(err)
		}
		return web.JSON(nonNil(options))
	}
	return web.Abort(http.StatusNotFound)
}
