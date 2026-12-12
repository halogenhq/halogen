package halogen

import (
	"go.laravel.com/tracing"
	"go.laravel.com/web"
)

// trace names the spans of one resource request, action on the resource
// whose slug is resource. Its stages run in spans of their own under the
// request's, halogen.authorize, halogen.validate, halogen.write and
// halogen.query, each with the attributes halogen.resource and
// halogen.action and never a record's values, so that a trace tells which
// resource and which action took the time without carrying what the
// records hold. The spans are no-ops unless the application exports traces.
type trace struct {
	resource, action string
}

// newTrace returns the spans of action on resource.
func newTrace(resource AnyResource, action string) trace {
	return trace{resource: resource.Labels().Slug, action: action}
}

// start opens the stage's span under r's and returns r with it, which the
// stage's queries run under, and the span, which the stage ends.
func (t trace) start(r *web.Request, stage string) (*web.Request, tracing.Span) {
	ctx, span := tracing.Start(r.Context(), "halogen."+stage, "halogen.resource", t.resource, "halogen.action", t.action)

	return r.WithContext(ctx), span
}

// authorize runs check, a policy check, in a halogen.authorize span.
func (t trace) authorize(r *web.Request, check func(r *web.Request) error) error {
	r, span := t.start(r, "authorize")
	defer span.End()

	return check(r)
}

// write runs write, a write to the database, in a halogen.write span.
func (t trace) write(r *web.Request, write func(r *web.Request) error) error {
	r, span := t.start(r, "write")
	defer span.End()

	return write(r)
}

// query runs read, a read of the records, in a halogen.query span.
func (t trace) query[T any](r *web.Request, read func(r *web.Request) (T, error)) (T, error) {
	r, span := t.start(r, "query")
	defer span.End()

	return read(r)
}
