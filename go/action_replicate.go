package halogen

import (
	"bytes"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"net/http"
	"reflect"
	"slices"

	"go.laravel.com/web"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// replicates is a resource that copies a record through its create, as the
// built-in Replicate asks.
type replicates interface {
	replicate(req *web.Request, action *bind.Action, record any) (any, error)
}

// replicate copies record through the resource's create, in a transaction
// when the panel's writes run in one, and shows the create's toast and the
// copy's edit page, or the page of it that the user may open. Invalid
// values of the copy are the create's 422, which writes nothing.
func (pg *resourcePages[U]) replicate(r *web.Request, trace trace, action *bind.Action, record any) *web.Response {
	copies, ok := pg.resource.(replicates)
	if !ok {
		return web.Fail(web.Errorf(http.StatusNotFound, "Not Found"))
	}
	var created any
	err := trace.write(r, func(r *web.Request) error {
		return pg.transaction(r, func(r *web.Request) (err error) {
			created, err = copies.replicate(r, action, record)
			return err
		})
	})
	if err != nil {
		return pg.failed(r, err)
	}
	if err := pg.savedToast(r, created, true); err != nil {
		return web.Fail(err)
	}
	if pg.resource.IsSimple() {
		return web.Back()
	}

	return pg.savedRedirect(r, created, true, true)
}

// replicate creates a copy of record through Store, as the create page's
// save does, from record's values of the fields that a create writes,
// without passwords and action's excluded columns, as action's mutation
// changes them, under the policy's Create.
func (r *Resource[M, U]) replicate(req *web.Request, action *bind.Action, record any) (any, error) {
	if err := r.AuthorizeCreate(req); err != nil {
		return nil, err
	}
	source := record.(*M)
	copied := *source
	var inputs []bind.Input
	for _, input := range r.inputs {
		if input.Writes(schema.OperationCreate) && !input.Password && !slices.Contains(action.Excluded, input.Field.Column) {
			inputs = append(inputs, input)
		}
	}
	copyValue := reflect.ValueOf(&copied).Elem()
	if mutate, ok := action.Mutate.(func(*form.FormData[M], *M)); ok {
		values := &bind.FormValues{Written: inputs, Field: func(column string) (bind.Input, bool) {
			input, ok := r.input(column, schema.OperationCreate)
			return input, ok && input.Link == nil
		}}
		mutate(form.FormDataOf(&copied, values), source)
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
	request, err := http.NewRequestWithContext(req.Context(), http.MethodPost, req.URL.Path, bytes.NewReader(body))
	if err != nil {
		return nil, err
	}
	request.Header.Set("Content-Type", "application/json")
	request.Header.Set("Accept", "application/json")

	return r.Store(builtRequest(request))
}
