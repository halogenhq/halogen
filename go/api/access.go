package api

import (
	"encoding/json/v2"
	"fmt"
	"reflect"

	"halogenhq.dev/halogen/form"
	"halogenhq.dev/halogen/internal/bind"
)

// Access is what a resource opens to scripts through the panel's HTTP API,
// which its API function returns: nothing unless set, since an API route asks
// no client for consent. Opening something to the API opens nothing to the
// MCP server, nor the other way round.
type Access struct {
	apiAccessBinding

	exposure bind.Exposure
	excluded []any
	managers []any
	// The model that Representation and Input are declared over.
	model reflect.Type
}

// NewAccess returns an access that opens nothing, as a resource without an API
// function opens.
func NewAccess() *Access {
	return newAccess(bind.Exposure{})
}

func newAccess(exposure bind.Exposure) *Access {
	a := &Access{exposure: exposure}
	a.apiAccessBinding = a.bindAPIAccess

	return a
}

// Its own name keeps the binding's type out of the documentation.
type apiAccessBinding = bind.APIAccessBinding

// NewReadAccess returns an access that opens the records' reads: listing and
// reading them.
//
//	resource.API(func(p *models.Comment) *api.Access {
//		return api.NewReadAccess().BulkAction[actions.ApproveSelected]().WithoutFields(&p.AuthorIP)
//	})
func NewReadAccess() *Access {
	return newAccess(bind.Exposure{Reads: true})
}

// Description says what the resource is for, which the API's document
// describes it with.
func (a *Access) Description(description string) *Access {
	a.exposure.Description = description

	return a
}

// Create opens creating a record.
func (a *Access) Create() *Access {
	a.exposure.Creates = true

	return a
}

// Update opens updating a record.
func (a *Access) Update() *Access {
	a.exposure.Updates = true

	return a
}

// Delete opens deleting a record, through the Delete action that the resource
// shows on a record.
func (a *Access) Delete() *Access {
	a.exposure.Deletes = true

	return a
}

// Action opens the action A, which the resource runs on a record or on none.
func (a *Access) Action[A any]() *Access {
	a.exposure.Actions = bind.AddActionRef(a.exposure.Actions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

// BulkAction opens the bulk action A, which the resource's toolbar runs on
// selected records.
func (a *Access) BulkAction[A any]() *Access {
	a.exposure.BulkActions = bind.AddActionRef(a.exposure.BulkActions, bind.ActionRefOf(reflect.TypeFor[A]()))

	return a
}

// RelationManager opens the attach, detach, associate and dissociate of the
// relation manager over the relationship that relation points to in the
// probe, as the resource lists it among its relation managers.
func (a *Access) RelationManager(relation any) *Access {
	a.managers = append(a.managers, relation)

	return a
}

// WithoutFields keeps the columns that fields point to in the probe out of
// every answer, whoever asks, and so out of every search, filter and sort
// too, though the user sees them in the panel. What shows a relationship
// leaves with its foreign key, as the customer's name does with
// &p.CustomerID.
func (a *Access) WithoutFields(fields ...any) *Access {
	a.excluded = append(a.excluded, fields...)

	return a
}

// Representation answers for a record with what represent builds from it, in
// place of the pages' projection, so that a script reads a shape that a change
// to the View page or the table leaves alone. Its type's JSON Schema describes
// it in the API's document, and the fields that the user may not see are
// taken out of it by name.
//
//	api.NewReadAccess().Representation(func(post *models.Post) PostSummary { ... })
func (a *Access) Representation[M, T any](represent func(record *M) T) *Access {
	a.model = reflect.TypeFor[M]()
	a.exposure.Representation = reflect.TypeFor[T]()
	a.exposure.Represent = func(record any) any { return represent(record.(*M)) }

	return a
}

// Input takes I for a write in place of the form's input, which fill turns
// into the form's values, so that a script writes a simpler or stabler shape
// than the form's. The form's rules still validate the values that it sets,
// and a member that I doesn't declare is refused.
//
//	api.NewAccess().Update().Input(func(input Retitle, data *form.FormData[models.Post]) {
//		data.Set(&data.Record().SeoTitle, input.Title)
//	})
func (a *Access) Input[M, I any](fill func(input I, data *form.FormData[M])) *Access {
	a.model = reflect.TypeFor[M]()
	a.exposure.InputType = reflect.TypeFor[I]()
	a.exposure.Input = func(body []byte, field func(column string) (bind.Input, bool)) (map[string]any, error) {
		var input I
		if err := json.Unmarshal(body, &input, json.RejectUnknownMembers(true)); err != nil {
			return nil, err
		}
		record := new(M)
		values := &bind.FormValues{Field: field}
		data := &form.FormData[M]{}
		data.Hold(record, values)
		fill(input, data)
		if values.Err != nil {
			return nil, values.Err
		}
		fields := reflect.ValueOf(record).Elem()
		written := map[string]any{}
		for _, input := range values.Written {
			written[input.Field.Column] = fields.FieldByIndex(input.Field.Index).Interface()
		}

		return written, nil
	}

	return a
}

func (a *Access) bindAPIAccess(probe *bind.Probe) (bind.Exposure, error) {
	kept, err := probe.KeptOut(a.excluded)
	if err != nil {
		return bind.Exposure{}, fmt.Errorf("its WithoutFields: %w", err)
	}
	if a.model != nil && a.model != probe.Type() {
		return bind.Exposure{}, fmt.Errorf("its Representation or Input is over %s, but the resource's model is %s: write it over *%s", a.model, probe.Type(), probe.Type().Name())
	}
	exposure := a.exposure
	exposure.KeptOut = kept
	for _, manager := range a.managers {
		relation, err := probe.Relation(manager)
		if err != nil {
			return bind.Exposure{}, fmt.Errorf("its RelationManager: %w", err)
		}
		exposure.RelationManagers = append(exposure.RelationManagers, relation.Name)
	}

	return exposure, nil
}
