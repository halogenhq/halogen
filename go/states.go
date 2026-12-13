package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"maps"
	"net/http"
	"slices"
	"strconv"
	"strings"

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
// form of inputs, as UpdateState does. A field of a list's items is at its
// path, as speakers.1.name, or sections.2.data.title for a block's, and runs
// over its item's values, with what it changes under the item's path.
func updateState(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	return updateIn(ctx, inputs, operation, field, state, false)
}

// updateIn is updateState within a form whose fields the user may not
// change at all when locked, as the items of a list that they may not
// change.
func updateIn(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value, locked bool) (schema.FormStatePatch, error) {
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return schema.FormStatePatch{}, err
	}
	reach := reach{inputs: inputs, access: access, operation: operation}
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	if list, path, nested := strings.Cut(field, "."); nested {
		at := slices.IndexFunc(inputs, func(input bind.Input) bool { return input.Field.Column == list && input.Items != nil })
		if at < 0 || !reach.isShown(list) {
			return schema.FormStatePatch{}, notFound
		}
		item, name, ok := itemAt(inputs[at].Items, list, state[list], path)
		if !ok {
			return schema.FormStatePatch{}, notFound
		}
		patch, err := updateIn(ctx, item.inputs, operation, name, item.values, locked || !reach.isWritable(list))
		if err != nil {
			return schema.FormStatePatch{}, err
		}
		return within(item.path, patch), nil
	}
	hooked := slices.IndexFunc(inputs, func(input bind.Input) bool {
		return input.Field.Column == field && input.StateUpdated != nil
	})
	if hooked < 0 || !reach.isShown(field) {
		return schema.FormStatePatch{}, notFound
	}
	if locked || !reach.isWritable(field) {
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

// stateItem is an item of a list whose field changed: the inputs of its
// kind, its values, and its path in the form's state.
type stateItem struct {
	inputs []bind.Input
	values map[string]jsontext.Value
	path   string
}

// itemAt returns the item of the list named list, whose state is raw, that
// path, as 1.name or 2.data.title, leads into, with the name of its field
// that path names, and false when none is there.
func itemAt(items *bind.Items, list string, raw jsontext.Value, path string) (stateItem, string, bool) {
	index, rest, ok := strings.Cut(path, ".")
	position, err := strconv.Atoi(index)
	var listed []jsontext.Value
	if !ok || err != nil || position < 0 || json.Unmarshal(raw, &listed) != nil || position >= len(listed) {
		return stateItem{}, "", false
	}
	var values map[string]jsontext.Value
	if json.Unmarshal(listed[position], &values) != nil {
		return stateItem{}, "", false
	}
	item := stateItem{path: list + "." + index}
	block := ""
	if items.Blocks {
		name, ok := strings.CutPrefix(rest, "data.")
		var kind string
		if !ok || json.Unmarshal(values["type"], &kind) != nil {
			return stateItem{}, "", false
		}
		var data map[string]jsontext.Value
		if raw := values["data"]; len(raw) > 0 && json.Unmarshal(raw, &data) != nil {
			return stateItem{}, "", false
		}
		block, rest, values, item.path = kind, name, data, item.path+".data"
	}
	kind, ok := items.Kind(block)
	if !ok {
		return stateItem{}, "", false
	}
	if values == nil {
		values = map[string]jsontext.Value{}
	}
	item.inputs, item.values = kind.Inputs, values

	return item, rest, true
}

// within returns patch, of an item's fields, keyed by their paths in the
// form, under path, the path of the item's values.
func within(path string, patch schema.FormStatePatch) schema.FormStatePatch {
	moved := schema.FormStatePatch{}
	for name, value := range patch.State {
		if moved.State == nil {
			moved.State = map[string]jsontext.Value{}
		}
		moved.State[path+"."+name] = value
	}
	for name, field := range patch.Fields {
		if moved.Fields == nil {
			moved.Fields = map[string]schema.FieldPatch{}
		}
		moved.Fields[path+"."+name] = field
	}

	return moved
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
