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

// PageHeadingFunc chooses a heading for the list or create page.
func (r *Resource[M, U]) PageHeadingFunc(heading func(context.Context, RecordLessPage, *U) (schema.PageHeading, error)) *Resource[M, U] {
	r.heading = heading
	return r
}

func (r *Resource[M, U]) pageHeading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error) {
	if r.heading == nil {
		return nil, nil
	}
	value, err := r.heading(ctx, page, auth.User[U](ctx))
	if value == (schema.PageHeading{}) {
		return nil, err
	}
	return &value, err
}

func (pg *resourcePages[U]) heading(ctx context.Context, page RecordLessPage) (*schema.PageHeading, error) {
	if source, ok := pg.resource.(interface {
		pageHeading(context.Context, RecordLessPage) (*schema.PageHeading, error)
	}); ok {
		return source.pageHeading(ctx, page)
	}
	return nil, nil
}
