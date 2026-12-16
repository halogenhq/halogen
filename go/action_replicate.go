package halogen

import (
	"bytes"
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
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

func (r *resource) replicate(req *web.Request, action *bind.Action, record any) (any, error) {
	if err := r.authorizeCreate(req); err != nil {
		return nil, err
	}
	copied := r.model.Copy(record)
	var inputs []bind.Input
	for _, input := range r.inputs {
		// A related record stays the record's own.
		if input.Writes(schema.OperationCreate) && input.Children == nil && !input.Field.Extra && !input.Password && !slices.Contains(action.Excluded, input.Field.Column) {
			inputs = append(inputs, input)
		}
	}
	copyValue := reflect.ValueOf(copied).Elem()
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
	values := map[string]jsontext.Value{}
	for _, input := range inputs {
		encoded, err := json.Marshal(copyValue.FieldByIndex(input.Field.Index).Interface())
		if err != nil {
			return nil, err
		}
		values[input.Field.Column] = encoded
	}
	body, err := json.Marshal(values)
	if err != nil {
		return nil, err
	}
	request, err := http.NewRequestWithContext(context.WithValue(req.Context(), formlessKey{}, true), http.MethodPost, req.URL.Path, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Accept", "application/json")

	return r.store(builtRequest(request))
}
