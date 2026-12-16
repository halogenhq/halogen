package bind

import "context"

type extraKey struct{}

// WithExtra returns ctx with extra, the pointer to a form's extra input,
// for the form's hooks.
func WithExtra(ctx context.Context, extra any) context.Context {
	return context.WithValue(ctx, extraKey{}, extra)
}

// ExtraOf returns the pointer to the extra input of the form whose hooks
// run on ctx, or nil for a form without one.
func ExtraOf(ctx context.Context) any {
	return ctx.Value(extraKey{})
}
