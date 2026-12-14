package halogen

import (
	"context"

	"go.laravel.com/auth"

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
	r.heading = heading
	return r
}

// RecordHeadingFunc words the title, heading, subheading and last
// breadcrumb of record's edit page, for operation OperationEdit, and View
// page, for OperationView, for the user, each part that the returned
// heading sets, such as a shipped order's subheading. It runs on every
// visit to the page.
func (r *Resource[M, U]) RecordHeadingFunc(heading func(ctx context.Context, operation schema.Operation, user *U, record *M) (schema.PageHeading, error)) *Resource[M, U] {
	r.recordHeading = heading
	return r
}

func (r *Resource[M, U]) pageHeading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error) {
	if r.heading == nil {
		return nil, nil
	}
	return heading(r.heading(ctx, page, auth.User[U](ctx)))
}

func (r *Resource[M, U]) recordPageHeading(ctx context.Context, operation schema.Operation, record any) (*schema.PageHeading, error) {
	if r.recordHeading == nil {
		return nil, nil
	}
	return heading(r.recordHeading(ctx, operation, auth.User[U](ctx), record.(*M)))
}

// heading returns value, a page's heading, or nil for one that keeps every
// default.
func heading(value schema.PageHeading, err error) (*schema.PageHeading, error) {
	if err != nil || value == (schema.PageHeading{}) {
		return nil, err
	}
	return &value, nil
}

func (pg *resourcePages[U]) heading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error) {
	if source, ok := pg.resource.(interface {
		pageHeading(context.Context, RecordLessPage) (*schema.PageHeading, error)
	}); ok {
		return source.pageHeading(ctx, page)
	}
	return nil, nil
}

// recordHeading returns the heading of record's page of operation, edit or
// View, as the resource's RecordHeadingFunc words it.
func (pg *resourcePages[U]) recordHeading(ctx context.Context, operation schema.Operation, record any) (*schema.PageHeading, error) {
	if source, ok := pg.resource.(interface {
		recordPageHeading(context.Context, schema.Operation, any) (*schema.PageHeading, error)
	}); ok {
		return source.recordPageHeading(ctx, operation, record)
	}
	return nil, nil
}
