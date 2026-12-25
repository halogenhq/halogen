package halogen

import (
	"context"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/rows"
)

// A host's function over a model M, as the engine holds it: over an any that holds the record's *M, and nil without one.

func resolvedOver[M, V any](resolve func(probe *bind.Probe, p *M) (V, error)) func(probe *bind.Probe) (V, error) {
	return func(probe *bind.Probe) (V, error) {
		return bind.Declared(func() (V, error) { return resolve(probe, rows.As[M](probe.Value())) })
	}
}

func hookOver[M any](hook func(ctx context.Context, record *M) error) func(ctx context.Context, record any) error {
	if hook == nil {
		return nil
	}

	return func(ctx context.Context, record any) error { return hook(ctx, rows.As[M](record)) }
}

func listHookOver[M any](hook func(ctx context.Context, records []*M) error) func(ctx context.Context, records []any) error {
	if hook == nil {
		return nil
	}

	return func(ctx context.Context, records []any) error {
		typed := make([]*M, len(records))
		for i, record := range records {
			typed[i] = rows.As[M](record)
		}

		return hook(ctx, typed)
	}
}

func readOver[M, V any](read func(ctx context.Context, record *M) (V, error)) func(ctx context.Context, record any) (V, error) {
	if read == nil {
		return nil
	}

	return func(ctx context.Context, record any) (V, error) { return read(ctx, rows.As[M](record)) }
}

// valueIn is valueOver for a function that reads the request on ctx.
func valueIn[M, V any](value func(ctx context.Context, record *M) V) func(ctx context.Context, record any) V {
	if value == nil {
		return nil
	}

	return func(ctx context.Context, record any) V { return value(ctx, rows.As[M](record)) }
}

func valueOver[M, V any](value func(record *M) V) func(record any) V {
	if value == nil {
		return nil
	}

	return func(record any) V { return value(rows.As[M](record)) }
}

func formDataOf[M any](record *M, values *bind.FormValues) *form.FormData[M] {
	data := &form.FormData[M]{}
	data.Hold(record, values)

	return data
}

// The values are those of data, a record that the form's fields fill.
func dataHookOver[M any](hook func(ctx context.Context, data *form.FormData[M], record *M) error) dataHook {
	if hook == nil {
		return nil
	}

	return func(ctx context.Context, data any, values *bind.FormValues, record any) error {
		return hook(ctx, formDataOf(rows.As[M](data), values), rows.As[M](record))
	}
}

func fillOver[M any](fill []func(data *form.FormData[M])) func(record any, values *bind.FormValues) {
	return func(record any, values *bind.FormValues) {
		data := formDataOf(rows.As[M](record), values)
		for _, set := range fill {
			set(data)
		}
	}
}

type dataHook func(ctx context.Context, data any, values *bind.FormValues, record any) error
