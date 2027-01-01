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
	"halogenhq.dev/halogen/internal/validate"
	"halogenhq.dev/halogen/schema"
)

// updateState takes a list item's field by its path, as speakers.1.name, sections.2.data.title for a block's, or
// customer.email for a related record's layout.
func updateState(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value) (schema.FormStatePatch, error) {
	patch, _, err := updateIn(ctx, inputs, operation, field, state, false)

	return patch, err
}

// updateIn returns what the hooks changed, and the form's values after them.
func updateIn(ctx context.Context, inputs []bind.Input, operation schema.Operation, field string, state map[string]jsontext.Value, locked bool) (schema.FormStatePatch, map[string]jsontext.Value, error) {
	access, err := bind.ResolveAccess(ctx, inputs)
	if err != nil {
		return schema.FormStatePatch{}, nil, err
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
			return schema.FormStatePatch{}, nil, notFound
		}
		item, name, ok := itemAt(inputs[at].Items, list, values[list], path)
		if !ok {
			return schema.FormStatePatch{}, nil, notFound
		}
		patch, set, err := updateIn(ctx, item.inputs, operation, name, item.values, locked || !reach.isWritable(list))
		if err != nil {
			return schema.FormStatePatch{}, nil, err
		}
		patch = within(item.path, patch)
		for name, value := range set {
			setAt(values, item.path+"."+name, value)
		}
		if inputs[at].StateUpdated == nil {
			return patch, values, nil
		}
		// The change of an item is one of its list too.
		ofList, values, err := reach.run(ctx, inputs[at], values)
		if err != nil {
			return schema.FormStatePatch{}, nil, err
		}
		return then(patch, ofList, values), values, nil
	}
	hooked := slices.IndexFunc(inputs, func(input bind.Input) bool {
		return input.Field.Column == field && input.StateUpdated != nil
	})
	if hooked < 0 || !reach.isShown(field) {
		return schema.FormStatePatch{}, nil, notFound
	}
	if locked || !reach.isWritable(field) {
		return schema.FormStatePatch{}, nil, web.Errorf(http.StatusForbidden, "Forbidden")
	}

	return reach.run(ctx, inputs[hooked], values)
}

func (r reach) run(ctx context.Context, hooked bind.Input, values map[string]jsontext.Value) (schema.FormStatePatch, map[string]jsontext.Value, error) {
	held, err := r.state(ctx, values)
	if err != nil {
		return schema.FormStatePatch{}, nil, err
	}
	patch, err := hooked.StateUpdated(ctx, held)
	if err != nil {
		return schema.FormStatePatch{}, nil, err
	}
	patch = r.patch(patch)

	return patch, applied(values, patch, held.Lists), nil
}

// The form of values as a hook reads and changes it.
func (r reach) state(ctx context.Context, values map[string]jsontext.Value) (bind.FormState, error) {
	lists, err := r.lists(ctx, false)
	if err != nil {
		return bind.FormState{}, err
	}
	shown := map[string]jsontext.Value{}
	for name, value := range values {
		if r.isShown(name) {
			shown[name] = value
		}
	}

	return bind.FormState{Operation: r.operation, Values: shown, Lists: lists}, nil
}

func (r reach) lists(ctx context.Context, locked bool) (map[string]bind.StateList, error) {
	lists := map[string]bind.StateList{}
	for _, input := range r.inputs {
		name := input.Field.Column
		if input.Items == nil || input.Items.One || input.Items.Blocks || !r.isShown(name) || slices.Contains(input.HiddenOn, r.operation) {
			continue
		}
		items := reach{inputs: input.Items.Kinds[0].Inputs, access: r.access.Items(name, ""), operation: r.operation}
		locked := locked || !r.isSettable(name)
		nested, err := items.lists(ctx, locked)
		if err != nil {
			return nil, err
		}
		start, err := items.start(ctx, nested)
		if err != nil {
			return nil, err
		}
		lists[name] = bind.StateList{Start: start, IsLocked: locked, MaxItems: input.Items.MaxItems, Lists: nested}
	}

	return lists, nil
}

// What an added item starts with.
func (r reach) start(ctx context.Context, lists map[string]bind.StateList) (map[string]jsontext.Value, error) {
	values := map[string]jsontext.Value{}
	for _, input := range r.inputs {
		name := input.Field.Column
		if !r.isShown(name) || slices.Contains(input.HiddenOn, r.operation) {
			continue
		}
		value := input.Default
		var err error
		if list, ok := lists[name]; ok && input.Items.Start > 0 {
			value, err = json.Marshal(slices.Repeat([]map[string]jsontext.Value{list.Start}, input.Items.Start))
		} else if input.DefaultFunc != nil {
			value, err = input.DefaultFunc(ctx)
		}
		if err != nil {
			return nil, err
		}
		if len(value) > 0 {
			values[name] = value
		}
	}

	return values, nil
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

	return tidied(patch)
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
