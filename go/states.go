package halogen

import (
	"context"
	"encoding/json/jsontext"
	"maps"
	"net/http"
	"slices"

	"go.laravel.com/validation/rule"
	"go.laravel.com/web"

	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/schema"
)

// ResourceFormState is how a resource runs the AfterStateUpdated of its
// form's live fields.
type ResourceFormState interface {
	// UpdateState runs the AfterStateUpdated of the form's field under
	// field on operation's page, over state, the form's values by field as
	// the browser holds them, for the user on ctx, and returns what it
	// changed: the values that it set among the fields that the user may
	// change there, and what it changed of how the page shows those that they
	// may see. The hook reads only the values of the fields that they may
	// see. A field that the page doesn't show or that has no hook is a 404,
	// and one that the user may not change a 403.
	UpdateState(ctx context.Context, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error)
}

// UpdateState runs the AfterStateUpdated of the form's field under field.
func (r *Resource[M, U]) UpdateState(ctx context.Context, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	return updateState(ctx, r.inputs, operation, field, state)
}

// updateState runs the AfterStateUpdated of the field under field of a
// form of inputs, as UpdateState does.
func updateState(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return schema.FormStatePatch{}, err
	}
	reach := reach{inputs: inputs, access: access, operation: operation}
	hooked := slices.IndexFunc(inputs, func(input bind.Input) bool {
		return input.Field.Column == field && input.StateUpdated != nil
	})
	if hooked < 0 || !reach.isShown(field) {
		return schema.FormStatePatch{}, web.Errorf(http.StatusNotFound, "Not Found")
	}
	if !reach.isWritable(field) {
		return schema.FormStatePatch{}, web.Errorf(http.StatusForbidden, "Forbidden")
	}
	values := maps.Clone(state)
	maps.DeleteFunc(values, func(name string, _ jsontext.Value) bool { return !reach.isShown(name) })
	if values == nil {
		values = map[string]jsontext.Value{}
	}
	patch, err := inputs[hooked].StateUpdated(ctx, operation, values)
	if err != nil {
		return schema.FormStatePatch{}, err
	}
	maps.DeleteFunc(patch.State, func(name string, _ jsontext.Value) bool { return !reach.isWritable(name) })
	maps.DeleteFunc(patch.Fields, func(name string, _ schema.FieldPatch) bool { return !reach.isShown(name) })

	return patch, nil
}

// reach is what one user may read and change of a form's state on one
// page: the fields that the page shows them, and of those, the ones that
// they may change there.
type reach struct {
	inputs    []bind.Input
	access    bind.Access
	operation schema.Operation
}

// isShown reports whether the page shows the user the field of column.
func (r reach) isShown(column string) bool {
	return !r.access.IsHidden(column) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == column && !slices.Contains(input.HiddenOn, r.operation)
	})
}

// isWritable reports whether the user may change the field of column on
// the page.
func (r reach) isWritable(column string) bool {
	return !r.access.IsLocked(column) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == column && input.Writes(r.operation)
	})
}

// formStateUpdate is a live field's change: the save of the page that the
// form is on, the record's route key on the edit page, the field that
// changed, and the form's state, by field, as the browser holds it.
type formStateUpdate struct {
	Action string         `json:"action"`
	Key    string         `json:"key"`
	Field  string         `json:"field"`
	State  map[string]any `json:"state"`
}

// formState answers POST {resource}/form-state, a live field's change, with
// what its AfterStateUpdated changed in the form, a FormStatePatch. It
// writes nothing, and is authorized as the page's save is: the policy's
// Create, or its Update of the record whose route key is key, within the
// resource's scope, and the fields' VisibleFor and EditableFor. A key
// outside the scope, or none on the edit page, is a 404. The route shares
// Precognition's throttle: a form's live changes and its live validation
// count against one budget a user.
func (pg *resourcePages[U]) formState(r *web.Request) *web.Response {
	states, ok := pg.resource.(ResourceFormState)
	if !ok {
		return web.Abort(http.StatusNotFound)
	}
	var update formStateUpdate
	if err := r.ValidateInto(&update,
		rule.Field(&update.Action, rule.Required, rule.In("create", "update")),
		rule.Field(&update.Field, rule.Required),
	); err != nil {
		return web.Fail(err)
	}
	operation := schema.OperationCreate
	if update.Action == "update" {
		operation = schema.OperationEdit
		if update.Key == "" {
			return web.Abort(http.StatusNotFound)
		}
		record, err := pg.resource.Find(r, update.Key)
		if err != nil {
			return web.Fail(err)
		}
		if _, err := pg.writes(r, record, schema.RecordAbilityUpdate); err != nil {
			return web.Fail(err)
		}
	} else if _, err := pg.writes(r, nil, ""); err != nil {
		return web.Fail(err)
	}
	state, err := stateOf(update.State)
	if err != nil {
		return web.Fail(err)
	}
	patch, err := states.UpdateState(r, operation, update.Field, state)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(patch)
}
