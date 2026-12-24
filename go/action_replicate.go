package halogen

import (
	"context"
	"encoding/json/jsontext"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

func (pg *resourcePages) replicate(r *web.Request, trace trace, action *bind.Action, record any) *web.Response {
	var created any
	err := trace.write(r, func(r *web.Request) error {
		return pg.transaction(r, func(r *web.Request) (err error) {
			created, err = pg.resource.replicate(r, action, record)
			return err
		})
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if err := pg.savedToast(r, created, true); err != nil {
		return web.Fail(err)
	}
	if pg.resource.isSimple() {
		return web.Back()
	}

	return pg.savedRedirect(r, created, true, true)
}

func (r *resource) replicate(ctx context.Context, action *bind.Action, record any) (any, error) {
	if err := r.authorizeCreate(ctx); err != nil {
		return nil, err
	}
	copied := r.model.Copy(record)
	var inputs []bind.Input
	for _, input := range r.resolved.inputs {
		// The related records stay the record's own. A plugin's value copies itself through its Replicate, if it has one.
		if input.Writes(schema.OperationCreate) && input.Children == nil && input.Link == nil && input.RelatedValue == nil && !input.Field.Extra && !input.Password && !slices.Contains(action.Excluded, input.Field.Column) {
			inputs = append(inputs, input)
		}
	}
	// The save takes a path only from the record that holds it, which the copy isn't.
	if err := upload.Detach(ctx, inputs, reflect.ValueOf(copied)); err != nil {
		return nil, err
	}
	if action.Mutate != nil {
		values := &bind.FormValues{Written: inputs, Field: func(column string) (bind.Input, bool) {
			input, ok := r.input(column, schema.OperationCreate)
			return input, ok && input.Link == nil && input.Children == nil
		}}
		action.Mutate(copied, values, record)
		if values.Err != nil {
			return nil, values.Err
		}
		inputs = values.Written
	}
	attributes, err := r.formAttributes(copied)
	if err != nil {
		return nil, err
	}
	values := map[string]jsontext.Value{}
	for _, input := range inputs {
		if value, ok := attributes[input.Field.Column]; ok {
			values[input.Field.Column] = value
		}
	}

	return r.store(ctx, write{kind: writeReplica, values: values, source: record, excludedRelatedValues: action.ExcludedRelatedValues})
}
