package halogen

import (
	"context"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/i18n"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

// actionPlace is where a resource's actions show.
type actionPlace int

// The places of a resource's actions.
const (
	placeRecord actionPlace = iota
	placeToolbar
	placeEditHeader
	placeViewHeader
	placeIndexHeader
	placeCreateHeader
	places
)

// resourceActions is a resource's actions in each place, as the host lists
// them, and once the panel registers, bound over its model.
type resourceActions struct {
	declared [places][]action.Item
	set      [places]bool
	bound    [places][]bind.ActionItem
	form     []bind.FormAction
}

// RecordActions sets the actions of each row of the resource's list, by
// default a menu of the built-in Edit and Delete:
//
//	resource.RecordActions(action.NewRecordAction(Publish{}), action.NewActionGroup(action.NewEditAction(), action.NewDeleteAction()))
func (r *Resource[M, U]) RecordActions(items ...action.Item) *Resource[M, U] {
	return r.placeActions(placeRecord, items)
}

// ToolbarActions sets the bulk actions of the list's toolbar, which run on
// the selected records, by default the built-in bulk Delete.
func (r *Resource[M, U]) ToolbarActions(items ...action.Item) *Resource[M, U] {
	return r.placeActions(placeToolbar, items)
}

// EditHeaderActions sets the actions in the header of a record's edit page,
// by default the built-in View and Delete.
func (r *Resource[M, U]) EditHeaderActions(items ...action.Item) *Resource[M, U] {
	return r.placeActions(placeEditHeader, items)
}

// ViewHeaderActions sets the actions in the header of a record's View page,
// by default the built-in Edit.
func (r *Resource[M, U]) ViewHeaderActions(items ...action.Item) *Resource[M, U] {
	return r.placeActions(placeViewHeader, items)
}

// IndexHeaderActions sets the actions in the header of the resource's list,
// which run on no record, such as an action.NewResourceAction. It shows none
// by default.
func (r *Resource[M, U]) IndexHeaderActions(items ...action.Item) *Resource[M, U] {
	return r.placeActions(placeIndexHeader, items)
}

// CreateHeaderActions sets the actions in the header of the resource's
// create page, which run on no record. It shows none by default.
func (r *Resource[M, U]) CreateHeaderActions(items ...action.Item) *Resource[M, U] {
	return r.placeActions(placeCreateHeader, items)
}

func (r *Resource[M, U]) placeActions(place actionPlace, items []action.Item) *Resource[M, U] {
	r.actions.declared[place], r.actions.set[place] = items, true

	return r
}

// bootActions binds the resource's actions over its model's probe, and the
// actions of its form, which form holds: a place that the host doesn't set
// shows its defaults. Each action shows where it can run: a record action
// where there is a record, a bulk action in the toolbar, and an action that
// runs on no record in a header or the toolbar.
func (r *Resource[M, U]) bootActions(probe *bind.Probe, form bind.Form) []error {
	target := bind.ActionTarget{Probe: probe, Model: reflect.TypeFor[M](), User: reflect.TypeFor[U]()}
	defaults := defaultActions()
	if r.withoutEdit {
		// The defaults open no edit page that the resource leaves out.
		defaults[placeRecord] = []bind.ActionItem{{Action: bind.NewBuiltinAction(bind.BuiltinDelete, bind.ActionRecord)}}
		defaults[placeEditHeader], defaults[placeViewHeader] = nil, nil
	}
	what := [places]string{"record", "toolbar", "edit page's header", "View page's header", "list's header", "create page's header"}
	var problems []error
	for _, header := range []struct {
		place  actionPlace
		setter string
	}{{placeCreateHeader, "CreateHeaderActions"}, {placeEditHeader, "EditHeaderActions"}} {
		if r.simple && r.actions.set[header.place] {
			problems = append(problems, fmt.Errorf("a simple resource creates and edits its records in its list's modals, which have no header, so it has no %s: remove it, or Simple to give the records their own pages", header.setter))
		}
	}
	for place := range places {
		if !r.actions.set[place] {
			r.actions.bound[place] = append(defaults[place], r.defaultTransfers(place)...)
			continue
		}
		r.actions.bound[place] = nil
		for i, item := range r.actions.declared[place] {
			bound, err := item.BindAction(target)
			if err != nil {
				problems = append(problems, fmt.Errorf("its %s action %d: %w", what[place], i+1, err))
				continue
			}
			r.actions.bound[place] = append(r.actions.bound[place], bound)
		}
		seen := map[string]bool{}
		for _, action := range bind.Actions(r.actions.bound[place]) {
			if r.withoutEdit && action.Builtin == bind.BuiltinEdit {
				problems = append(problems, fmt.Errorf("its %s actions hold EditAction, which opens the edit page that WithoutEditPage leaves out: remove the action, or WithoutEditPage", what[place]))
			}
			if problem := placeProblem(place, action); problem != "" {
				problems = append(problems, fmt.Errorf("its %s actions hold the %s action, %s", what[place], action.Schema.Name, problem))
			}
			if seen[action.Schema.Name] {
				problems = append(problems, fmt.Errorf("its %s actions hold the %s action twice: show it once", what[place], action.Schema.Name))
			}
			if problem := r.bindTransfer(action); problem != "" {
				problems = append(problems, fmt.Errorf("its %s actions hold the %s action, %s", what[place], action.Schema.Name, problem))
			}
			if problem := uploadProblem(action); problem != "" {
				problems = append(problems, fmt.Errorf("its %s actions hold the %s action, %s", what[place], action.Schema.Name, problem))
			}
			if problem := queuedProblem(action); problem != "" {
				problems = append(problems, fmt.Errorf("its %s actions hold the %s action, %s", what[place], action.Schema.Name, problem))
			}
			if action.Builtin == bind.BuiltinEdit && action.Save != nil && (place != placeRecord || !r.editsInModal()) {
				problems = append(problems, fmt.Errorf("its %s actions hold the Edit action with a SaveFunc, which replaces the write of the modal that a simple resource's list or a relation manager's rows edit in, but this Edit opens the edit page, whose save is the resource's own: drop the SaveFunc", what[place]))
			}
			seen[action.Schema.Name] = true
		}
	}
	for _, click := range r.list.ClickActions {
		action, ok := findActionOf(r.actions.bound[placeRecord], click.Type)
		if !ok {
			problems = append(problems, fmt.Errorf("its table's %s column runs the %s action on a click, which isn't among its RecordActions", click.Column, names.Kebab(bind.TypeName(click.Type))))
			continue
		}
		r.declared.Table.Columns = clicking(r.declared.Table.Columns, click.Column, action.Schema.Name)
	}
	emptyState, emptyProblems := r.emptyStateActions()
	problems = append(problems, emptyProblems...)
	r.declared.Table.EmptyStateActions = emptyState
	problems = append(problems, r.keyBindingProblems()...)
	r.actions.form = form.Actions
	names := map[string]bool{}
	for _, action := range form.Actions {
		if !action.IsServer() {
			continue
		}
		if names[action.Schema.Name] {
			problems = append(problems, fmt.Errorf("its form has the %s form action twice: show it once", action.Schema.Name))
		}
		names[action.Schema.Name] = true
		if action.User != nil && action.User != target.User {
			problems = append(problems, fmt.Errorf("its form's %s action takes the user type %s, but the panel's is %s", action.Schema.Name, action.User, target.User))
		}
	}

	return problems
}

// editsInModal reports whether the rows' Edit edits a record in a modal, as
// a simple resource's list and a relation manager's rows do.
func (r *Resource[M, U]) editsInModal() bool {
	return r.isSimple() || r.managed
}

// keyBindingProblems returns what is wrong with the key bindings of the
// resource's pages: those of the list's record and header actions that
// clash, those of its toolbar's bulk actions, which no shortcut runs since
// they run on a selection, and those of each other page's header actions
// that clash, the create and edit pages' taking their form's save.
func (r *Resource[M, U]) keyBindingProblems() []error {
	schemas := func(places ...actionPlace) []schema.Action {
		var found []schema.Action
		for _, place := range places {
			for _, action := range bind.Actions(r.actions.bound[place]) {
				found = append(found, action.Schema)
			}
		}
		return found
	}
	problems := keyBindingClashes("list", append(schemas(placeRecord, placeIndexHeader), flatActions(r.declared.Table.HeaderActions)...), nil)
	for _, action := range schemas(placeToolbar) {
		if action.KeyBindings != nil {
			problems = append(problems, fmt.Errorf("its toolbar's %s action has key bindings, which no shortcut runs: an action of the toolbar runs on the selected records, so remove them", action.Name))
		}
	}
	for _, page := range []struct {
		name  string
		place actionPlace
		taken map[string]string
	}{
		{"create page", placeCreateHeader, formSave},
		{"edit page", placeEditHeader, formSave},
		{"View page", placeViewHeader, nil},
	} {
		problems = append(problems, keyBindingClashes(page.name, schemas(page.place), page.taken)...)
	}

	return problems
}

// flatActions returns the actions of items, those of their groups included.
func flatActions(items []schema.ActionItem) []schema.Action {
	var actions []schema.Action
	for _, item := range items {
		switch {
		case item.Action != nil:
			actions = append(actions, *item.Action)
		case item.Group != nil:
			actions = append(actions, flatActions(item.Group.Group)...)
		}
	}

	return actions
}

// panelKeyBindings are the panel's own shortcuts, which no action may take,
// with what each does.
var panelKeyBindings = map[string]string{"mod+k": "opens the command palette", "?": "opens the keyboard shortcuts sheet"}

// formSave is the shortcut of the create and edit pages' save.
var formSave = map[string]string{"mod+s": "saves the form"}

// keyBindingClashes returns what is wrong with the key bindings of the
// actions of one page: two actions that share one, one that the panel or
// the page takes, and Enter without mod or alt, which would also press the
// focused button.
func keyBindingClashes(page string, actions []schema.Action, taken map[string]string) []error {
	var problems []error
	bound := map[string]string{}
	for _, action := range actions {
		if action.KeyBindings == nil {
			continue
		}
		for _, binding := range strings.Fields(*action.KeyBindings) {
			if strings.HasSuffix(binding, "enter") && !strings.Contains(binding, "mod+") && !strings.Contains(binding, "alt+") {
				problems = append(problems, fmt.Errorf("its %s's %s action binds %s, which also presses the focused button: hold mod or alt with it, as in action.NewKeyBinding(action.KeyEnter).Primary()", page, action.Name, binding))
			}
			if what, ok := panelKeyBindings[binding]; ok {
				problems = append(problems, fmt.Errorf("its %s's %s action binds %s, which %s: give it another key", page, action.Name, binding, what))
			}
			if what, ok := taken[binding]; ok {
				problems = append(problems, fmt.Errorf("its %s's %s action binds %s, which %s: give it another key", page, action.Name, binding, what))
			}
			if other, ok := bound[binding]; ok {
				problems = append(problems, fmt.Errorf("its %s's actions %s and %s both bind %s: give each its own", page, other, action.Name, binding))
				continue
			}
			bound[binding] = action.Name
		}
	}

	return problems
}

// uploadProblem says why action's modal can't upload files, or "" when it
// can: a bulk run takes no uploads, only a record or header action's does.
func uploadProblem(action *bind.Action) string {
	if action.Kind == bind.ActionBulk && slices.ContainsFunc(action.Inputs, upload.TakesUploads) {
		return "whose modal uploads files: a bulk action takes no uploads, only a record or header action does"
	}

	return ""
}

// managedProblems refuses what a relation manager's resource can't run: an
// action whose modal uploads files, since the upload route takes files only
// for a resource's own actions, and a form action that the server runs,
// since only a resource's own create and edit forms run them.
func (r *Resource[M, U]) managedProblems() error {
	var problems []error
	for place := range places {
		for _, action := range bind.Actions(r.actions.bound[place]) {
			if action.Builtin == bind.BuiltinReplicate {
				problems = append(problems, errors.New("its rows hold the Replicate action, which copies a record through its resource's create: show it on the related resource's own pages"))
			}
			if slices.ContainsFunc(action.Inputs, upload.TakesUploads) {
				problems = append(problems, fmt.Errorf("its %s action's modal uploads files, which a relation manager's actions take none of: run it from the related resource's own pages", action.Schema.Name))
			}
		}
	}
	if problem := bind.FormActionsProblem(r.actions.form, "its form"); problem != nil {
		problems = append(problems, problem)
	}
	if r.list.Reorder != nil {
		problems = append(problems, errors.New("its table is Reorderable, which orders every record of the related resource's scope: reorder the related records in their own resource"))
	}

	return errors.Join(problems...)
}

// placeProblem says why place can't show action, or "" when it can.
func placeProblem(place actionPlace, action *bind.Action) string {
	recordLess := place == placeIndexHeader || place == placeCreateHeader
	switch action.Kind {
	case bind.ActionBulk:
		if place != placeToolbar {
			return "which runs on the selected records: move it to ToolbarActions"
		}
	case bind.ActionPage:
		if place == placeRecord {
			return "which runs on no record: show it in a page's header actions or in ToolbarActions"
		}
	case bind.ActionURL:
		resourceURL := action.Schema.ResourceAction != nil && *action.Schema.ResourceAction
		switch {
		case resourceURL && !recordLess:
			return "which opens a URL for the user on no record: show it in IndexHeaderActions or CreateHeaderActions"
		case !resourceURL && (recordLess || place == placeToolbar):
			return "which opens a URL of a record: show it in RecordActions, EditHeaderActions or ViewHeaderActions"
		}
	default:
		if place == placeToolbar {
			return "which runs on one record: move it to RecordActions or a page's header"
		}
		if recordLess {
			return "which runs on a record, and the page has none: show it in RecordActions, EditHeaderActions or ViewHeaderActions"
		}
	}

	return ""
}

// defaultActions returns the actions that each place shows unless its
// resource sets its own: a menu of Edit and Delete on each row, the bulk
// Delete in the toolbar, View and Delete in the edit page's header and Edit
// in the View page's.
func defaultActions() [places][]bind.ActionItem {
	return [places][]bind.ActionItem{
		placeRecord: {{Group: &bind.ActionGroup{Items: []bind.ActionItem{
			{Action: bind.NewBuiltinAction(bind.BuiltinEdit, bind.ActionRecord)},
			{Action: bind.NewBuiltinAction(bind.BuiltinDelete, bind.ActionRecord)},
		}}}},
		placeToolbar: {{Action: bind.NewBuiltinAction(bind.BuiltinDelete, bind.ActionBulk)}},
		placeEditHeader: {
			{Action: bind.NewBuiltinAction(bind.BuiltinView, bind.ActionRecord)},
			{Action: bind.NewBuiltinAction(bind.BuiltinDelete, bind.ActionRecord)},
		},
		placeViewHeader: {{Action: bind.NewBuiltinAction(bind.BuiltinEdit, bind.ActionRecord)}},
	}
}

// declareActions sets the table's actions on declared, as actionSchema
// shows them for the request on ctx.
func (r *Resource[M, U]) declareActions(ctx context.Context, declared *schema.Resource) error {
	var err error
	if declared.Table.RecordActions, err = actionSchema(ctx, r.actions.bound[placeRecord]); err != nil {
		return err
	}
	if declared.Table.ToolbarActions, err = actionSchema(ctx, r.actions.bound[placeToolbar]); err != nil {
		return err
	}

	return r.declareAdditions(ctx, declared)
}

// boundActions returns the resource's actions in place.
func (r *Resource[M, U]) boundActions(place actionPlace) []bind.ActionItem {
	return r.actions.bound[place]
}

// boundFormActions returns the actions of the resource's form.
func (r *Resource[M, U]) boundFormActions() []bind.FormAction {
	return r.actions.form
}

// actionLists is a resource with actions, as the panel's pages read them.
type actionLists interface {
	boundActions(place actionPlace) []bind.ActionItem
	boundFormActions() []bind.FormAction
}

// actionSchema returns items as a page shows them for the request on ctx:
// each built-in's label in ctx's locale, and each modal's form as its
// adjustments change it for the request.
func actionSchema(ctx context.Context, items []bind.ActionItem) ([]schema.ActionItem, error) {
	shown := make([]schema.ActionItem, 0, len(items))
	for _, item := range items {
		switch {
		case item.Action != nil:
			action, err := shownAction(ctx, item.Action)
			if err != nil {
				return nil, err
			}
			shown = append(shown, schema.ActionItem{Action: &action})
		case item.Group != nil:
			group := item.Group.Schema
			items, err := actionSchema(ctx, item.Group.Items)
			if err != nil {
				return nil, err
			}
			group.Group = items
			shown = append(shown, schema.ActionItem{Group: &group})
		}
	}

	return shown, nil
}

// shownAction returns the schema of action, and of its footer actions, for
// the request on ctx: a built-in's label in its locale, and its modal's
// components as they are for its user.
func shownAction(ctx context.Context, action *bind.Action) (schema.Action, error) {
	shown := action.Schema
	switch {
	case action.LabelFunc != nil:
		shown.Label = action.LabelFunc(ctx)
	case action.LabelKey != "":
		shown.Label = translate(ctx, action.LabelKey, action.LabelReplace)
	}
	for key, field := range map[string]**string{
		"tooltip":                &shown.Tooltip,
		"modalHeading":           &shown.ModalHeading,
		"modalDescription":       &shown.ModalDescription,
		"modalSubmitActionLabel": &shown.ModalSubmitActionLabel,
	} {
		if text, ok := action.Texts[key]; ok {
			*field = new(text(ctx))
		}
	}
	if len(action.Adjustments) > 0 {
		modal, err := bind.Adjust(ctx, action.Adjustments, schema.Form{Components: shown.Schema})
		if err != nil {
			return shown, err
		}
		shown.Schema = modal.Components
	}
	if action.Content != nil && len(action.Content.Adjustments) > 0 {
		content, err := bind.Adjust(ctx, action.Content.Adjustments, schema.Form{Columns: action.Content.Schema.Columns, Components: action.Content.Schema.Components})
		if err != nil {
			return shown, err
		}
		shown.ModalContent = &schema.Infolist{Columns: action.Content.Schema.Columns, Components: content.Components}
	}
	if len(action.Footers) > 0 {
		shown.ExtraFooterActions = make([]schema.Action, len(action.Footers))
		for i, footer := range action.Footers {
			var err error
			if shown.ExtraFooterActions[i], err = shownAction(ctx, footer); err != nil {
				return shown, err
			}
		}
	}

	return shown, nil
}

// translate returns the message of key in ctx's locale, by the panel's
// catalogs on a panel's request, or else in en, with each :name placeholder
// replaced by its value in replace.
func translate(ctx context.Context, key string, replace map[string]string) string {
	if panel, ok := ctx.Value(panelKey{}).(requestPanel); ok {
		return panel.trans(ctx, key, replace)
	}
	translator, err := english()
	if err != nil {
		return key
	}

	return i18n.Replace(translator.Message(i18n.English, key), replace)
}

// english is the translator of Halogen's en catalog alone.
var english = sync.OnceValues(i18n.NewTranslator)

// findAction returns the action named name in items, through their groups,
// or a footer action under its parent's name, as publish.schedule-post.
func findAction(items []bind.ActionItem, name string) (*bind.Action, bool) {
	name, footer, isFooter := strings.Cut(name, ".")
	for _, action := range bind.Actions(items) {
		if action.Schema.Name != name {
			continue
		}
		if !isFooter {
			return action, true
		}
		footers := make([]bind.ActionItem, len(action.Footers))
		for i, footer := range action.Footers {
			footers[i] = bind.ActionItem{Action: footer}
		}

		return findAction(footers, footer)
	}

	return nil, false
}

// clicking returns columns with the one named column running the record
// action named action on a click, which the column took from the action's
// type name before the resource read the action's own.
func clicking(columns []schema.Column, column, action string) []schema.Column {
	columns = slices.Clone(columns)
	for i, shown := range columns {
		var name string
		if json.Unmarshal(shown.Props["name"], &name) != nil || name != column {
			continue
		}
		props := maps.Clone(shown.Props)
		props["action"], _ = json.Marshal(action)
		columns[i].Props = props
	}

	return columns
}

// findActionOf returns the action of the type t among items.
func findActionOf(items []bind.ActionItem, t reflect.Type) (*bind.Action, bool) {
	for _, action := range bind.Actions(items) {
		if action.Type == t {
			return action, true
		}
	}

	return nil, false
}

// ActionRan is a record action's run on a record of a resource.
type ActionRan struct {
	Changes  []FieldChange
	Panel    string
	Resource string
	Key      any
	// Action is the action's name, such as "publish".
	Action string
	Actor  string
}

// BulkActionRan is a bulk action's run on one of the records that it ran on.
type BulkActionRan struct {
	Changes  []FieldChange
	Batch    string
	Panel    string
	Resource string
	Key      any
	Action   string
	Actor    string
}
