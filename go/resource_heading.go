package halogen

import (
	"context"

	"go.laravel.com/auth"

	"halogenhq.dev/halogen/internal/rows"
	"halogenhq.dev/halogen/schema"
)

// RecordLessPage identifies a page that has no current record.
type RecordLessPage string

const (
	// RecordLessPageIndex is the list.
	RecordLessPageIndex RecordLessPage = "index"
	// RecordLessPageCreate is the create form.
	RecordLessPageCreate RecordLessPage = "create"
)

// PageHeadingFunc words the title, heading, subheading and last breadcrumb
// of the resource's list or create page for the user, each part that the
// returned heading sets. RecordHeadingFunc words a record's pages.
func (r *Resource[M, U]) PageHeadingFunc(heading func(context.Context, RecordLessPage, *U) (schema.PageHeading, error)) *Resource[M, U] {
	r.engine.pages.heading = nil
	if heading != nil {
		r.engine.pages.heading = func(ctx context.Context, page RecordLessPage) (schema.PageHeading, error) {
			return heading(ctx, page, auth.User[U](ctx))
		}
	}
	return r
}

// RecordHeadingFunc words the title, heading, subheading and last
// breadcrumb of record's edit page, for operation OperationEdit, and View
// page, for OperationView, for the user, each part that the returned
// heading sets, such as a shipped order's subheading. It runs on every
// visit to the page.
func (r *Resource[M, U]) RecordHeadingFunc(heading func(ctx context.Context, operation schema.Operation, user *U, record *M) (schema.PageHeading, error)) *Resource[M, U] {
	r.engine.pages.recordHeading = nil
	if heading != nil {
		r.engine.pages.recordHeading = func(ctx context.Context, operation schema.Operation, record any) (schema.PageHeading, error) {
			return heading(ctx, operation, auth.User[U](ctx), rows.As[M](record))
		}
	}
	return r
}

func (r *resource) pageHeading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error) {
	if r.lens != nil && page == RecordLessPageIndex {
		return r.lens.heading(ctx), nil
	}
	if r.pages.heading == nil {
		return nil, nil
	}
	return heading(r.pages.heading(ctx, page))
}

func (r *resource) recordPageHeading(ctx context.Context, operation schema.Operation, record any) (*schema.PageHeading, error) {
	if r.pages.recordHeading == nil {
		return nil, nil
	}
	return heading(r.pages.recordHeading(ctx, operation, record))
}

func heading(value schema.PageHeading, err error) (*schema.PageHeading, error) {
	if err != nil || value == (schema.PageHeading{}) {
		return nil, err
	}
	return &value, nil
}

func (pg *resourcePages) heading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error) {
	return pg.resource.pageHeading(ctx, page)
}

func (pg *resourcePages) recordHeading(ctx context.Context, operation schema.Operation, record any) (*schema.PageHeading, error) {
	return pg.resource.recordPageHeading(ctx, operation, record)
}
