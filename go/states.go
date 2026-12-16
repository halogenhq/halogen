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
	"halogenhq.dev/halogen/internal/icons"
	"halogenhq.dev/halogen/schema"
)

// updateState takes a list item's field by its path, as speakers.1.name, or sections.2.data.title for a block's.
func (r *Resource[M, U]) updateState(ctx context.Context, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	return updateState(ctx, r.inputs, operation, field, state)
}

func updateState(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	return updateIn(ctx, inputs, operation, field, state, false)
}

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

	return reach.patch(patch), nil
}

// Keeps what the user may see and change of patch, and adds the drawings of the icons that it names.
func (r reach) patch(patch schema.FormStatePatch) schema.FormStatePatch {
	maps.DeleteFunc(patch.State, func(name string, _ jsontext.Value) bool { return !r.isWritable(name) })
	maps.DeleteFunc(patch.Fields, func(name string, _ schema.FieldPatch) bool { return !r.isShown(name) })
	patch.IconNodes = icons.Of(patch.Fields)

	return patch
}

type stateItem struct {
	inputs []bind.Input
	values map[string]jsontext.Value
	path   string
}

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

func within(path string, patch schema.FormStatePatch) schema.FormStatePatch {
	moved := schema.FormStatePatch{IconNodes: patch.IconNodes}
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

type reach struct {
	inputs    []bind.Input
	access    bind.Access
	operation schema.Operation
}

func (r reach) isShown(column string) bool {
	return !r.access.IsHidden(column) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == column && !slices.Contains(input.HiddenOn, r.operation)
	})
}

func (r reach) isWritable(column string) bool {
	return !r.access.IsLocked(column) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == column && input.Writes(r.operation)
	})
}

type formStateUpdate struct {
	Action string         `json:"action"`
	Key    string         `json:"key"`
	Field  string         `json:"field"`
	State  map[string]any `json:"state"`
}

// It shares Precognition's throttle, so a form's live changes and live validation have one budget a user.
func (pg *resourcePages[U]) formState(r *web.Request) *web.Response {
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
		record, err := pg.resource.find(r, update.Key)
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
	patch, err := pg.resource.updateState(r, operation, update.Field, state)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(patch)
}
