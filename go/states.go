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
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// updateState takes a list item's field by its path, as speakers.1.name, sections.2.data.title for a block's, or
// customer.email for a related record's layout.
func updateState(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	return updateIn(ctx, inputs, operation, field, state, false)
}

func updateIn(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value, locked bool) (schema.FormStatePatch, error) {
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return schema.FormStatePatch{}, err
	}
	reach := reach{inputs: inputs, access: access, operation: operation}
	values := maps.Clone(state)
	if values == nil {
		values = map[string]jsontext.Value{}
	}
	access.Hide(values)
	notFound := web.Errorf(http.StatusNotFound, "Not Found")
	if list, path, nested := strings.Cut(field, "."); nested {
		at := slices.IndexFunc(inputs, func(input bind.Input) bool { return input.Field.Column == list && input.Items != nil })
		if at < 0 || !reach.isShown(list) {
			return schema.FormStatePatch{}, notFound
		}
		item, name, ok := itemAt(inputs[at].Items, list, values[list], path)
		if !ok {
			return schema.FormStatePatch{}, notFound
		}
		patch, err := updateIn(ctx, item.inputs, operation, name, item.values, locked || !reach.isWritable(list))
		if err != nil {
			return schema.FormStatePatch{}, err
		}
		patch = within(item.path, patch)
		if inputs[at].StateUpdated == nil {
			return patch, nil
		}
		// The change of an item is one of its list too.
		for path, value := range patch.State {
			setAt(values, path, value)
		}
		ofList, err := reach.run(ctx, inputs[at], values)
		if err != nil {
			return schema.FormStatePatch{}, err
		}
		return merged(patch, ofList), nil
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

	return reach.run(ctx, inputs[hooked], values)
}

func (r reach) run(ctx context.Context, hooked bind.Input, values map[string]jsontext.Value) (schema.FormStatePatch, error) {
	maps.DeleteFunc(values, func(name string, _ jsontext.Value) bool { return !r.isShown(name) })
	patch, err := hooked.StateUpdated(ctx, r.operation, values)
	if err != nil {
		return schema.FormStatePatch{}, err
	}

	return r.patch(patch), nil
}

// Sets the value at path, a field's name or an item's field's path, as sections.1.data.title.
func setAt(values map[string]jsontext.Value, path string, value jsontext.Value) {
	name, rest, nested := strings.Cut(path, ".")
	if !nested {
		values[name] = value
		return
	}
	var held any
	if raw := values[name]; raw.Kind() == '{' {
		var related map[string]jsontext.Value
		if json.Unmarshal(raw, &related) != nil {
			return
		}
		setAt(related, rest, value)
		held = related
	} else {
		var listed []map[string]jsontext.Value
		index, field, _ := strings.Cut(rest, ".")
		at, err := strconv.Atoi(index)
		if err != nil || json.Unmarshal(raw, &listed) != nil || at < 0 || at >= len(listed) || listed[at] == nil {
			return
		}
		setAt(listed[at], field, value)
		held = listed
	}
	if encoded, err := json.Marshal(held, json.Deterministic(true)); err == nil {
		values[name] = encoded
	}
}

func merged(patch, over schema.FormStatePatch) schema.FormStatePatch {
	if patch.State == nil {
		patch.State = over.State
	}
	maps.Copy(patch.State, over.State)
	if patch.Fields == nil {
		patch.Fields = over.Fields
	}
	maps.Copy(patch.Fields, over.Fields)
	patch.IconNodes = icons.Of(patch.Fields)

	return patch
}

// Keeps what the user may see and change of patch, and adds the drawings of the icons that it names.
func (r reach) patch(patch schema.FormStatePatch) schema.FormStatePatch {
	maps.DeleteFunc(patch.State, func(path string, _ jsontext.Value) bool { return !r.isSettable(path) })
	for path, value := range patch.State {
		// An item's own list is set whole as the form's are.
		of, name := r.holding(path)
		set := map[string]jsontext.Value{name: value}
		of.access.Hide(set)
		patch.State[path] = set[name]
	}
	maps.DeleteFunc(patch.Fields, func(path string, _ schema.FieldPatch) bool { return !r.isShown(path) })
	// An empty map would tell that the hook changed what the user may not see.
	if len(patch.State) == 0 {
		patch.State = nil
	}
	if len(patch.Fields) == 0 {
		patch.Fields = nil
	}
	patch.IconNodes = icons.Of(patch.Fields)

	return patch
}

type stateItem struct {
	inputs []bind.Input
	values map[string]jsontext.Value
	path   string
}

func itemAt(items *bind.Items, list string, raw jsontext.Value, path string) (stateItem, string, bool) {
	if items.One {
		var values map[string]jsontext.Value
		if len(raw) > 0 && json.Unmarshal(raw, &values) != nil {
			return stateItem{}, "", false
		}
		if values == nil {
			values = map[string]jsontext.Value{}
		}
		return stateItem{inputs: items.Kinds[0].Inputs, values: values, path: list}, path, true
	}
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

// The items that hold the field at path, as items.1.price, if a repeater's do.
func (r reach) items(path string) (list string, items reach, name string, nested bool) {
	list, rest, nested := strings.Cut(path, ".")
	if !nested {
		return "", r, path, false
	}
	at := slices.IndexFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == list && input.Items != nil && !input.Items.One && !input.Items.Blocks
	})
	if at < 0 {
		return "", r, path, false
	}
	_, name, _ = strings.Cut(rest, ".")

	return list, reach{inputs: r.inputs[at].Items.Kinds[0].Inputs, access: r.access.Items(list, ""), operation: r.operation}, name, true
}

// The reach of the innermost items that hold the field at path, or the form's own, with the field's name there.
func (r reach) holding(path string) (reach, string) {
	if _, items, name, nested := r.items(path); nested {
		return items.holding(name)
	}

	return r, path
}

func (r reach) isShown(path string) bool {
	if list, items, name, nested := r.items(path); nested {
		return r.isShown(list) && items.isShown(name)
	}

	return !r.access.IsHidden(path) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == path && !slices.Contains(input.HiddenOn, r.operation)
	})
}

func (r reach) isWritable(column string) bool {
	return !r.access.IsLocked(column) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == column && input.Writes(r.operation)
	})
}

// A read-only field shows what a hook sets, though no save writes it.
func (r reach) isSettable(path string) bool {
	if list, items, name, nested := r.items(path); nested {
		return r.isSettable(list) && items.isSettable(name)
	}

	return r.isWritable(path) || r.isShown(path) && !r.access.IsLocked(path) && slices.ContainsFunc(r.inputs, func(input bind.Input) bool {
		return input.Field.Column == path && slices.Contains(input.ReadOnlyOn, r.operation)
	})
}

type formStateUpdate struct {
	Action string         `json:"action"`
	Key    string         `json:"key"`
	Field  string         `json:"field"`
	State  map[string]any `json:"state"`
}

// The browser names the save that the state is authorized as where the route serves two.
func saveStateOf(r *web.Request) (formStateUpdate, schema.Operation, error) {
	var update formStateUpdate
	if err := r.ValidateInto(&update, validate.Worded(
		rule.Field(&update.Action, rule.Required, rule.In("create", "update")),
		rule.Field(&update.Field, rule.Required),
	)...); err != nil {
		return update, "", err
	}
	if update.Action == "create" {
		return update, schema.OperationCreate, nil
	}
	if update.Key == "" {
		return update, "", web.Errorf(http.StatusNotFound, "Not Found")
	}

	return update, schema.OperationEdit, nil
}

// It shares Precognition's throttle, so a form's live changes and live validation have one budget a user.
func (pg *resourcePages) formState(r *web.Request) *web.Response {
	update, operation, err := saveStateOf(r)
	if err != nil {
		return web.Fail(err)
	}
	var record any
	var ability schema.RecordAbility
	if operation == schema.OperationEdit {
		if record, err = pg.resource.find(r, update.Key); err != nil {
			return web.Fail(err)
		}
		ability = schema.RecordAbilityUpdate
	}
	if _, err := pg.writes(r, record, ability); err != nil {
		return web.Fail(err)
	}

	return update.answer(r, pg.resource.resolved.inputs, operation)
}

func (pg *resourcePages) relationFormState(r *web.Request) *web.Response {
	update, operation, err := saveStateOf(r)
	if err != nil {
		return web.Fail(err)
	}
	mp, err := pg.bindForms(r)
	if err != nil {
		return web.Fail(err)
	}
	if operation == schema.OperationCreate {
		if _, err := mp.offersHeader(r, string(bind.BuiltinCreate)); err != nil {
			return web.Fail(err)
		}
		if _, err := mp.writes(r, nil, ""); err != nil {
			return web.Fail(err)
		}
		return update.answer(r, mp.resource.resolved.inputs, operation)
	}
	action, err := mp.offersRow(bind.BuiltinEdit)
	if err != nil {
		return web.Fail(err)
	}
	record, err := mp.findShowing(r, action, update.Key)
	if err != nil {
		return web.Fail(err)
	}
	if _, err := mp.writes(r, record, schema.RecordAbilityUpdate); err != nil {
		return web.Fail(err)
	}
	locked, err := mp.resource.lockedForm(r, record)
	if err != nil {
		return web.Fail(err)
	}
	if locked != nil {
		return web.Abort(http.StatusForbidden)
	}

	return update.answer(r, mp.resource.resolved.inputs, operation)
}

func answerState(r *web.Request, inputs []bind.Input, operation schema.Operation) *web.Response {
	var update formStateUpdate
	if err := r.ValidateInto(&update, validate.Worded(rule.Field(&update.Field, rule.Required))...); err != nil {
		return web.Fail(err)
	}

	return update.answer(r, inputs, operation)
}

func (u formStateUpdate) answer(r *web.Request, inputs []bind.Input, operation schema.Operation) *web.Response {
	state, err := stateOf(u.State)
	if err != nil {
		return web.Fail(err)
	}
	patch, err := updateState(r, inputs, operation, u.Field, state)
	if err != nil {
		return web.Fail(err)
	}

	return web.JSON(patch)
}

// What a request asks about the form of an action's modal. The handler of the action's run authorizes it as the run,
// and answers it in place of the run.
type modalQuestion string

const (
	modalStateQuestion      modalQuestion = "state"
	modalOptionsQuestion    modalQuestion = "options"
	modalOptionFormQuestion modalQuestion = "option-form"
)

type modalQuestionKey struct{}

func (q modalQuestion) ask(run web.Handler, r *web.Request) *web.Response {
	return run(r.WithContext(context.WithValue(r.Context(), modalQuestionKey{}, q)))
}

func modalQuestionOf(ctx context.Context) modalQuestion {
	question, _ := ctx.Value(modalQuestionKey{}).(modalQuestion)

	return question
}

// modalState is the route of a live field of an action's modal.
func modalState(run web.Handler) web.Handler {
	return func(r *web.Request) *web.Response {
		return precognitionThrottle.Handle(r, func(r *web.Request) *web.Response { return modalStateQuestion.ask(run, r) })
	}
}

// modalOptions is the route of the options of a select of an action's modal.
func modalOptions(run web.Handler) web.Handler {
	return func(r *web.Request) *web.Response { return modalOptionsQuestion.ask(run, r) }
}

// modalOptionForm is the route of the option form of a select of an action's modal.
func modalOptionForm(run web.Handler) web.Handler {
	return func(r *web.Request) *web.Response { return modalOptionFormQuestion.ask(run, r) }
}

// Whether the request asks about an action's input alone and runs nothing.
func asksOnly(r *web.Request) bool {
	return precognitionOf(r) != nil || modalQuestionOf(r) != ""
}

// The answer to a request that asks about the input of action alone, or nil for a run's.
func (pg *resourcePages) asked(r *web.Request, action *bind.Action) *web.Response {
	switch modalQuestionOf(r) {
	case modalStateQuestion:
		return answerState(r, action.Inputs, schema.OperationCreate)
	case modalOptionsQuestion:
		return pg.panel.formOptions(r, action.Inputs)
	case modalOptionFormQuestion:
		return pg.modalOptionForm(r, action.Inputs)
	}
	if precognitionOf(r) == nil {
		return nil
	}
	run, err := sentRun(r, action)
	if err != nil {
		return web.Fail(err)
	}
	_, err = pg.prepare(r, run)

	return prepared(r, run.values, action.Inputs, action.StepHooks, schema.OperationCreate, *run.check, err)
}

const (
	formStateSegment  = "form-state"
	optionFormSegment = "option-form"
	previewSegment    = "preview"
)

// The options and the option form of a modal that opens on no record, whose path the router reads as a record page's.
func (pg *resourcePages) recordLessModal(r *web.Request) *web.Response {
	r.SetPathValue("action", r.PathValue("page"))
	ask := modalOptions
	if r.PathValue("options") == optionFormSegment {
		ask = modalOptionForm
	}
	if r.PathValue("record") == "bulk-actions" {
		return ask(pg.bulkAction)(r)
	}

	return ask(pg.resourceAction)(r)
}

func (pg *resourcePages) storedPreviewOrOptionForm(r *web.Request) *web.Response {
	switch r.PathValue("fields") + "/" + r.PathValue("blocks") + "/" + r.PathValue("preview") {
	case "fields/blocks/" + previewSegment:
		return pg.storedBlockPreview(r)
	case "actions/fields/" + optionFormSegment, "bulk-actions/fields/" + optionFormSegment:
		r.SetPathValue("record", r.PathValue("fields"))
		r.SetPathValue("page", r.PathValue("field"))
		r.SetPathValue("field", r.PathValue("block"))
		r.SetPathValue("options", optionFormSegment)
		return pg.recordLessModal(r)
	}

	return web.Abort(http.StatusNotFound)
}

func (pg *resourcePages) relationBulkStateOrOptionForm(r *web.Request) *web.Response {
	switch r.PathValue("bulk") + "/" + r.PathValue("form") {
	case "bulk-actions/" + formStateSegment:
		return modalState(pg.relationBulkAction)(r)
	case "fields/" + optionFormSegment:
		r.SetPathValue("field", r.PathValue("action"))
		return pg.relationOptionForm(r)
	}

	return web.Abort(http.StatusNotFound)
}

// A modal's state has the shape of an option form's post, so they share its route.
func (pg *resourcePages) optionFormOrModalState(r *web.Request) *web.Response {
	var run web.Handler
	switch r.PathValue("fields") + "/" + r.PathValue("form") {
	case "fields/" + optionFormSegment:
		return pg.formOptionForm(r)
	case "actions/" + formStateSegment:
		run = pg.resourceAction
	case "bulk-actions/" + formStateSegment:
		run = pg.bulkAction
	default:
		return web.Abort(http.StatusNotFound)
	}
	r.SetPathValue("action", r.PathValue("field"))

	return modalState(run)(r)
}

// The routes of a modal's state and of a block's preview that the router can't tell from one that writes the session.
func isPartOfPage(r *web.Request) bool {
	return r.PathValue("form") == formStateSegment || r.PathValue("preview") == previewSegment
}
