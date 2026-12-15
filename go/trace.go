package halogen

import (
	"go.laravel.com/tracing"
	"go.laravel.com/web"
)

// The spans carry the resource and the action, and never a record's values.
type trace struct {
	resource, action string
}

func newTrace(resource anyResource, action string) trace {
	return trace{resource: resource.Labels().Slug, action: action}
}

func (t trace) start(r *web.Request, stage string) (*web.Request, tracing.Span) {
	ctx, span := tracing.Start(r.Context(), "halogen."+stage, "halogen.resource", t.resource, "halogen.action", t.action)

	return r.WithContext(ctx), span
}

func (t trace) authorize(r *web.Request, check func(r *web.Request) error) error {
	r, span := t.start(r, "authorize")
	defer span.End()

	return check(r)
}

func (t trace) write(r *web.Request, write func(r *web.Request) error) error {
	r, span := t.start(r, "write")
	defer span.End()

	return write(r)
}

func (t trace) query[T any](r *web.Request, read func(r *web.Request) (T, error)) (T, error) {
	r, span := t.start(r, "query")
	defer span.End()

	return read(r)
}
