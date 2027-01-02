package halogen

import (
	"context"
	"encoding/json/jsontext"
	"encoding/json/v2"
	"errors"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"
	"sync"

	"halogenhq.dev/halogen/action"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/callsite"
	"halogenhq.dev/halogen/internal/localize"
	"halogenhq.dev/halogen/internal/messages"
	"halogenhq.dev/halogen/internal/names"
	"halogenhq.dev/halogen/internal/upload"
	"halogenhq.dev/halogen/schema"
)

type actionPlace int

const (
	placeRecord actionPlace = iota
	placeToolbar
	placeEditHeader
	placeViewHeader
	placeIndexHeader
	placeCreateHeader
	// The headers of the record pages, and the actions on the owner in those of the relation managers, which each of them
	// holds too.
	placePageHeaders
	placeManagerHeaders
	places
)

var (
	placesOnRecord   = []actionPlace{placeRecord, placeEditHeader, placeViewHeader, placePageHeaders, placeManagerHeaders}
	placesOnNoRecord = []actionPlace{placeIndexHeader, placeCreateHeader, placeEditHeader, placeViewHeader, placePageHeaders, placeToolbar}
)

// The actions that a resource's setters place, and whether each place's are set.
type placedActions struct {
	declared [places][]action.Item
	set      [places]bool
}

// The actions that its boot binds, by place, and its form's.
type boundActions struct {
	bound [places][]bind.ActionItem
	form  []bind.FormAction
}

// RecordActions sets the actions of each row of the resource's list, by
// default a menu of the built-in Edit and Delete:
//
//	resource.RecordActions(action.NewRecordAction(Publish{}), action.NewActionGroup(action.NewEditAction(), action.NewDeleteAction()))
func (r *Resource[M, U]) RecordActions(items ...action.Item) *Resource[M, U] {
	r.engine.placeActions(placeRecord, items)

	return r
}

// ToolbarActions sets the bulk actions of the list's toolbar, which run on
// the selected records, by default the built-in bulk Delete.
func (r *Resource[M, U]) ToolbarActions(items ...action.Item) *Resource[M, U] {
	r.engine.placeActions(placeToolbar, items)

	return r
}

// EditHeaderActions sets the actions in the header of a record's edit page,
// by default the built-in Delete, and View unless the record's
// sub-navigation lists the View page.
func (r *Resource[M, U]) EditHeaderActions(items ...action.Item) *Resource[M, U] {
	r.engine.placeActions(placeEditHeader, items)

	return r
}

// ViewHeaderActions sets the actions in the header of a record's View page,
// by default the built-in Edit, unless the record's sub-navigation lists the
// edit page.
func (r *Resource[M, U]) ViewHeaderActions(items ...action.Item) *Resource[M, U] {
	r.engine.placeActions(placeViewHeader, items)

	return r
}

// IndexHeaderActions sets the actions in the header of the resource's list,
// which run on no record, such as an action.NewResourceAction. It shows none
// by default.
func (r *Resource[M, U]) IndexHeaderActions(items ...action.Item) *Resource[M, U] {
	r.engine.placeActions(placeIndexHeader, items)

	return r
}

// CreateHeaderActions sets the actions in the header of the resource's
// create page, which run on no record. It shows none by default.
func (r *Resource[M, U]) CreateHeaderActions(items ...action.Item) *Resource[M, U] {
	r.engine.placeActions(placeCreateHeader, items)

	return r
}

func (r *resource) placeActions(place actionPlace, items []action.Item) {
	r.actions.declared[place], r.actions.set[place] = items, true
}

func (r *resource) bootActions(probe *bind.Probe, form bind.Form) []error {
	target := bind.ActionTarget{Probe: probe, Model: r.model.Type(), User: r.users.Type()}
	defaults := r.defaultActions()
	what := [places]string{"record actions", "toolbar actions", "edit page's header actions", "View page's header actions", "list's header actions", "create page's header actions"}
	var problems []error
	for _, header := range []struct {
		place  actionPlace
		setter string
	}{{placeCreateHeader, "CreateHeaderActions"}, {placeEditHeader, "EditHeaderActions"}} {
		if r.simple && r.actions.set[header.place] {
			problems = append(problems, fmt.Errorf("a simple resource creates and edits its records in its list's modals, which have no header, so it has no %s: remove it, or Simple to give the records their own pages", header.setter))
		}
	}
	for place := range placePageHeaders {
		if !r.actions.set[place] {
			r.resolved.actions.bound[place] = append(defaults[place], r.defaultTransfers(place)...)
			continue
		}
		bound, placeProblems := r.bindPlace(place, what[place], r.actions.declared[place], target, form)
		r.resolved.actions.bound[place], problems = bound, append(problems, placeProblems...)
	}
	r.resolved.actions.bound[placePageHeaders], r.resolved.actions.bound[placeManagerHeaders] = nil, nil
	for _, page := range r.recordPages() {
		bound, pageProblems := r.bindPlace(placePageHeaders, page.slug+" page's header actions", page.headerActions, target, form)
		page.boundHeader, problems = bound, append(problems, pageProblems...)
		r.resolved.actions.bound[placePageHeaders] = append(r.resolved.actions.bound[placePageHeaders], bound...)
	}
	for _, entry := range r.relationManagers() {
		manager := entry.manager
		// A manager that doesn't resolve is among the problems of the managers.
		if manager.resolve() != nil || manager.nested == nil && manager.ownerModel() != target.Model {
			continue
		}
		bound := manager.ownerActions()
		problems = append(problems, r.placedProblems(placeManagerHeaders, manager.name()+" relation manager's header actions", bound, form)...)
		r.resolved.actions.bound[placeManagerHeaders] = append(r.resolved.actions.bound[placeManagerHeaders], bound...)
	}
	problems = append(problems, r.sharedNameProblems()...)
	for _, click := range r.resolved.list.ClickActions {
		action, ok := findActionOf(r.resolved.actions.bound[placeRecord], click.Type)
		if !ok {
			problems = append(problems, fmt.Errorf("its table's %s column runs the %s action on a click, which isn't among its RecordActions: add it there too", click.Column, names.Kebab(bind.TypeName(click.Type))))
			continue
		}
		r.resolved.declared.Table.Columns = clicking(r.resolved.declared.Table.Columns, click.Column, action.Schema.Name)
	}
	if r.deletesDiffer() {
		problems = append(problems, errors.New("its Delete actions share one URL, and their DeleteFunc differs: give each the same function, or the resource a DeleteRecordFunc. A resource that sets no EditHeaderActions has a Delete on its edit page"))
	}
	emptyState, emptyProblems := r.emptyStateActions()
	problems = append(problems, emptyProblems...)
	r.resolved.declared.Table.EmptyStateActions = emptyState
	problems = append(problems, r.keyBindingProblems()...)
	r.resolved.actions.form = form.Actions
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
			problems = append(problems, fmt.Errorf("its form's %s action takes the user type %s, but the panel's is %s: write it over *%[3]s", action.Schema.Name, action.User, target.User))
		}
	}

	return problems
}

func (r *resource) bindPlace(place actionPlace, what string, items []action.Item, target bind.ActionTarget, form bind.Form) ([]bind.ActionItem, []error) {
	var placed []bind.ActionItem
	var problems []error
	for _, item := range items {
		bound, err := item.BindAction(target)
		if err != nil {
			problems = append(problems, callsite.Within("its "+what, err))
			continue
		}
		r.askGrants(bound)
		placed = append(placed, bound)
	}

	return placed, append(problems, r.placedProblems(place, what, placed, form)...)
}

// An action that a package other than action binds, as accounts.ImpersonateAction, asks the grants too.
func (r *resource) askGrants(item bind.ActionItem) {
	for _, action := range bind.Actions([]bind.ActionItem{item}) {
		if action.Check == nil && action.Type != nil && action.Authorize != nil {
			action.AsksGrants(action.Kind != bind.ActionPage, r.users.Current)
		}
	}
}

func (r *resource) placedProblems(place actionPlace, what string, placed []bind.ActionItem, form bind.Form) []error {
	var problems []error
	seen := map[string]bool{}
	for _, action := range bind.Actions(placed) {
		held := func(problem string) {
			if problem != "" {
				problems = append(problems, action.Site.At(fmt.Errorf("its %s hold the %s action, %s", what, action.Schema.Name, problem)))
			}
		}
		if r.pages.withoutEdit && action.Builtin == bind.BuiltinEdit {
			problems = append(problems, action.Site.At(fmt.Errorf("its %s hold EditAction, which opens the edit page that WithoutEditPage leaves out: remove the action, or WithoutEditPage", what)))
		}
		if r.pages.withoutView && action.Builtin == bind.BuiltinView {
			problems = append(problems, action.Site.At(fmt.Errorf("its %s hold ViewAction, which opens the View page that WithoutViewPage leaves out: remove the action, or WithoutViewPage", what)))
		}
		held(placeProblem(place, action))
		if seen[action.Schema.Name] {
			problems = append(problems, action.Site.At(fmt.Errorf("its %s hold the %s action twice: show it once", what, action.Schema.Name)))
		}
		held(r.bindTransfer(action))
		held(uploadProblem(action))
		held(queuedProblem(action))
		held(replicaProblem(action, form))
		if action.Builtin == bind.BuiltinEdit && action.Save != nil && (place != placeRecord || !r.editsInModal()) {
			problems = append(problems, action.Site.At(fmt.Errorf("its %s hold the Edit action with a SaveFunc, which replaces the write of the modal that a simple resource's list or a relation manager's rows edit in, but this Edit opens the edit page: replace its save with the resource's SaveRecordFunc", what)))
		}
		seen[action.Schema.Name] = true
	}

	return problems
}

// The record's URL names an action and no place, so two actions of one name can't both run there.
func (r *resource) sharedNameProblems() []error {
	var problems []error
	for _, places := range [][]actionPlace{placesOnRecord, placesOnNoRecord} {
		first := map[string]*bind.Action{}
		for _, place := range places {
			for _, action := range bind.Actions(r.resolved.actions.bound[place]) {
				if action.Kind == bind.ActionBulk || (action.Kind == bind.ActionPage) == (places[0] == placeRecord) {
					continue
				}
				name := action.Schema.Name
				other, ok := first[name]
				if !ok {
					first[name] = action
					continue
				}
				isSame := other.Kind == action.Kind && other.Type == action.Type && other.Builtin == action.Builtin
				if !isSame && (place == placePageHeaders || place == placeManagerHeaders) {
					problems = append(problems, action.Site.At(fmt.Errorf("two of its actions are named %s, and a record page's or a relation manager's header holds one of them, which its URL can't tell from the other: give one of them another name", name)))
				}
			}
		}
	}

	return problems
}

// POST {resource}/{record}/actions/delete names no button, so it can't tell two writes apart.
func (r *resource) deletesDiffer() bool {
	// The defaults fill a header that no page shows.
	places := []actionPlace{placeRecord}
	if !r.editsInModal() && !r.pages.withoutEdit {
		places = append(places, placeEditHeader)
	}
	if !r.managed && !r.pages.withoutView {
		places = append(places, placeViewHeader)
	}
	places = append(places, placePageHeaders)
	var deletes []*bind.Action
	for _, place := range places {
		for _, action := range bind.Actions(r.resolved.actions.bound[place]) {
			if action.Builtin == bind.BuiltinDelete {
				deletes = append(deletes, action)
			}
		}
	}

	return slices.ContainsFunc(deletes, func(action *bind.Action) bool { return action.DeleteWrite != deletes[0].DeleteWrite })
}

func (r *resource) editsInModal() bool {
	return r.isSimple() || r.managed
}

func (r *resource) keyBindingProblems() []error {
	schemas := func(places ...actionPlace) []schema.Action {
		var found []schema.Action
		for _, place := range places {
			for _, action := range bind.Actions(r.resolved.actions.bound[place]) {
				found = append(found, action.Schema)
			}
		}
		return found
	}
	problems := keyBindingClashes("list", append(schemas(placeRecord, placeIndexHeader), flatActions(r.resolved.declared.Table.HeaderActions)...), nil)
	onRecord := map[string]string{}
	if r.hasRecordNavigation() {
		onRecord = map[string]string{"j": "opens the next record", "k": "opens the previous record"}
	}
	onEdit := maps.Clone(onRecord)
	maps.Copy(onEdit, formSave)
	for _, page := range []struct {
		name  string
		place actionPlace
		taken map[string]string
	}{
		{"create page", placeCreateHeader, formSave},
		{"edit page", placeEditHeader, onEdit},
		{"View page", placeViewHeader, onRecord},
	} {
		problems = append(problems, keyBindingClashes(page.name, schemas(page.place), page.taken)...)
	}
	for _, page := range r.recordPages() {
		taken := map[string]string{}
		if page.submit != nil {
			taken = formSave
		}
		var header []schema.Action
		for _, action := range bind.Actions(page.boundHeader) {
			header = append(header, action.Schema)
		}
		problems = append(problems, keyBindingClashes(page.slug+" page", header, taken)...)
	}

	return problems
}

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

var panelKeyBindings = map[string]string{
	"mod+k": "opens the command palette",
	"?":     "opens the keyboard shortcuts sheet",
	"mod+j": "opens the assistant",
	"mod+b": "shows or hides the sidebar",
}

var formSave = map[string]string{"mod+s": "saves the form"}

// Enter without mod or alt clashes too, since it also presses the focused button.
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

// A copy leaves out a related value, and takes the items of a repeater, by its field, which the form must keep.
func replicaProblem(action *bind.Action, form bind.Form) string {
	for _, name := range action.ExcludedRelatedValues {
		keeps := func(input bind.Input) bool { return input.Field.Column == name && input.RelatedValue != nil }
		if !slices.ContainsFunc(form.Inputs, keeps) {
			return fmt.Sprintf("whose ExcludedAttributes leaves the related value %s out of its copies, but no field of the form keeps one under that name: name a field that form.NewRelatedCustomField declares", name)
		}
	}
	for _, name := range action.CopiedItems {
		repeats := func(input bind.Input) bool {
			return input.Field.Column == name && (input.JoinRows != nil || input.Children != nil && !input.Children.One()) && input.Writes(schema.OperationCreate)
		}
		if !slices.ContainsFunc(form.Inputs, repeats) {
			return fmt.Sprintf("whose CopiedItems copies the items of %s, which the create form has no repeater of: add one, or leave it out", name)
		}
		if slices.Contains(action.Excluded, name) {
			return fmt.Sprintf("which both copies %s and leaves it out: name it in CopiedItems or in ExcludedAttributes", name)
		}
	}

	return ""
}

func uploadProblem(action *bind.Action) string {
	if action.Kind == bind.ActionBulk && slices.ContainsFunc(action.Inputs, upload.TakesFiles) {
		return "whose modal uploads files: a bulk action takes no uploads, only a record or header action does"
	}

	return ""
}

// The upload route takes files only for a resource's own actions, and only a resource's own forms run form actions.
func (r *resource) managedProblems() error {
	var problems []error
	for place := range places {
		for _, action := range bind.Actions(r.resolved.actions.bound[place]) {
			if action.Builtin == bind.BuiltinReplicate {
				problems = append(problems, action.Site.At(errors.New("its rows hold the Replicate action, which copies a record through its resource's create: show it on the related resource's own pages")))
			}
			if slices.ContainsFunc(action.Inputs, upload.TakesFiles) {
				problems = append(problems, action.Site.At(fmt.Errorf("its %s action's modal uploads files, which a relation manager's actions take none of: run it from the related resource's own pages", action.Schema.Name)))
			}
		}
	}
	if problem := bind.FormActionsProblem(r.resolved.actions.form, "its form"); problem != nil {
		problems = append(problems, problem)
	}
	if problem := r.managedRelatedProblem(); problem != nil {
		problems = append(problems, problem)
	}
	if r.resolved.list.Board != nil {
		problems = append(problems, errors.New("its table has a Board, which a resource's list and its lenses offer: remove it"))
	}
	if r.resolved.list.Calendar != nil {
		problems = append(problems, errors.New("its table has a Calendar, which a resource's list, its lenses and a CalendarWidget offer: remove it"))
	}
	if r.resolved.list.Tree != nil {
		problems = append(problems, errors.New("its table has a Tree, which needs every record of the related resource's scope: show the tree in the resource's own table"))
	}
	if r.resolved.list.Reorder != nil {
		problems = append(problems, errors.New("its table is Reorderable, which orders every record of the related resource's scope: reorder the related records in their own resource"))
	}

	return errors.Join(problems...)
}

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
		if place == placePageHeaders && (action.Builtin == bind.BuiltinExport || action.Builtin == bind.BuiltinImport) {
			return "which opens a dialog of the list: show it in IndexHeaderActions or ToolbarActions"
		}
		if action.WithoutTransactions {
			return "which runs in no transaction already: remove its WithoutDatabaseTransactions"
		}
	case bind.ActionURL:
		resourceURL := action.Schema.ResourceAction != nil && *action.Schema.ResourceAction
		switch {
		case action.OnPage:
			return "which opens a URL from a page's header: declare it with action.NewURLAction for a record's, or with action.NewResourceURLAction for a list's or a create page's header"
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

// The defaults offer what the resource does: they open no page that it leaves out, and delete no record that its store
// keeps.
func (r *resource) defaultActions() [places][]bind.ActionItem {
	item := func(builtin bind.Builtin, kind bind.ActionKind) bind.ActionItem {
		return bind.ActionItem{Action: bind.NewBuiltinAction(builtin, kind)}
	}
	store := r.stored()
	deletes := store == nil || store.delete != nil
	var defaults [places][]bind.ActionItem
	var row []bind.ActionItem
	if !r.pages.withoutEdit {
		row = append(row, item(bind.BuiltinEdit, bind.ActionRecord))
		if !r.isTab("edit") {
			defaults[placeViewHeader] = []bind.ActionItem{item(bind.BuiltinEdit, bind.ActionRecord)}
		}
		if !r.pages.withoutView && !r.isTab("view") {
			defaults[placeEditHeader] = []bind.ActionItem{item(bind.BuiltinView, bind.ActionRecord)}
		}
	}
	if deletes {
		row = append(row, item(bind.BuiltinDelete, bind.ActionRecord))
		defaults[placeToolbar] = []bind.ActionItem{item(bind.BuiltinDelete, bind.ActionBulk)}
		if !r.pages.withoutEdit {
			defaults[placeEditHeader] = append(defaults[placeEditHeader], item(bind.BuiltinDelete, bind.ActionRecord))
		}
	}
	if len(row) > 0 {
		defaults[placeRecord] = []bind.ActionItem{{Group: &bind.ActionGroup{Items: row}}}
	}

	return defaults
}

// The record's tabs hold a page that its sub-navigation lists, which its header then doesn't link again.
func (r *resource) isTab(key string) bool {
	return slices.ContainsFunc(r.subPages(), func(sub subPage) bool { return sub.key == key })
}

func (r *resource) boundActions(place actionPlace) []bind.ActionItem {
	return r.resolved.actions.bound[place]
}

func (r *resource) boundFormActions() []bind.FormAction {
	return r.resolved.actions.form
}

// An actionAnswer is what a request makes of an action's schema, or of a group's: its words in the request's locale,
// and what the user may see and change of its modal.
type actionAnswer struct {
	Label *string `json:"label,omitzero"`
	// By their schema's key.
	Texts  map[string]string   `json:"texts,omitempty"`
	Modal  *bind.Adjusted      `json:"modal,omitzero"`
	Access *bind.Access        `json:"access,omitzero"`
	Labels schema.OptionLabels `json:"labels,omitempty"`
	// What the modal's fields that compute their default start with.
	Defaults map[string]jsontext.Value `json:"defaults,omitempty"`
	Content  *bind.InfolistAccess      `json:"content,omitzero"`
	Footers  []actionAnswer            `json:"footers,omitempty"`
	// A group's actions.
	Items []actionAnswer `json:"items,omitempty"`
}

func actionSchema(ctx context.Context, items []bind.ActionItem) ([]schema.ActionItem, error) {
	answers, err := answerActions(grantingModals(ctx), items)
	if err != nil {
		return nil, err
	}

	return shownActions(items, answers)
}

// The actions of a page's header that its user sees, which are those with a state.
func headerSchema(ctx context.Context, items []bind.ActionItem, states map[string]schema.RecordActionState) ([]schema.ActionItem, error) {
	return actionSchema(ctx, withState(items, states))
}

func withState(items []bind.ActionItem, states map[string]schema.RecordActionState) []bind.ActionItem {
	var kept []bind.ActionItem
	for _, item := range items {
		if item.Group != nil {
			group := *item.Group
			if group.Items = withState(group.Items, states); len(group.Items) > 0 {
				kept = append(kept, bind.ActionItem{Group: &group})
			}
			continue
		}
		if _, ok := states[item.Action.Schema.Name]; ok {
			kept = append(kept, item)
		}
	}

	return kept
}

func answerActions(ctx context.Context, items []bind.ActionItem) ([]actionAnswer, error) {
	answers := make([]actionAnswer, len(items))
	for i, item := range items {
		var err error
		switch {
		case item.Action != nil:
			answers[i], err = answerAction(ctx, item.Action)
		case item.Group != nil:
			answers[i], err = answerGroup(ctx, item.Group)
		}
		if err != nil {
			return nil, err
		}
	}

	return answers, nil
}

func answerGroup(ctx context.Context, group *bind.ActionGroup) (actionAnswer, error) {
	var answer actionAnswer
	if group.LabelFunc != nil {
		answer.Label = new(group.LabelFunc(ctx))
	}
	if group.TooltipFunc != nil {
		answer.Texts = map[string]string{"tooltip": group.TooltipFunc(ctx)}
	}
	var err error
	answer.Items, err = answerActions(ctx, group.Items)

	return answer, err
}

func answerAction(ctx context.Context, action *bind.Action) (actionAnswer, error) {
	var answer actionAnswer
	switch {
	case action.LabelFunc != nil:
		answer.Label = new(action.LabelFunc(ctx))
	case action.LabelKey != "":
		answer.Label = new(translate(ctx, action.LabelKey, action.LabelReplace))
	}
	for _, key := range []string{"tooltip", "modalHeading", "modalDescription", "modalSubmitActionLabel"} {
		text, ok := action.Texts[key]
		if !ok {
			continue
		}
		if answer.Texts == nil {
			answer.Texts = map[string]string{}
		}
		answer.Texts[key] = text(ctx)
	}
	if len(action.Adjustments) > 0 {
		modal, err := bind.ResolveAdjustments(ctx, action.Adjustments)
		if err != nil {
			return answer, err
		}
		answer.Modal = &modal
	}
	if len(action.Inputs) > 0 {
		access, err := bind.ResolveAccess(ctx, action.Inputs)
		if err != nil {
			return answer, err
		}
		answer.Access = &access
		if answer.Defaults, answer.Labels, err = modalStart(ctx, action.Inputs, access); err != nil {
			return answer, err
		}
	}
	if action.Content != nil {
		content, err := bind.ResolveInfolistAccess(ctx, action.Content)
		if err != nil {
			return answer, err
		}
		answer.Content = &content
	}
	for _, footer := range action.Footers {
		shown, err := answerAction(ctx, footer)
		if err != nil {
			return answer, err
		}
		answer.Footers = append(answer.Footers, shown)
	}

	return answer, nil
}

func shownActions(items []bind.ActionItem, answers []actionAnswer) ([]schema.ActionItem, error) {
	shown := make([]schema.ActionItem, 0, len(items))
	for i, item := range items {
		switch {
		case item.Action != nil:
			action, err := answers[i].action(item.Action)
			if err != nil {
				return nil, err
			}
			shown = append(shown, schema.ActionItem{Action: &action})
		case item.Group != nil:
			group := item.Group.Schema
			if label := answers[i].Label; label != nil {
				group.Label = label
			}
			if tooltip, ok := answers[i].Texts["tooltip"]; ok {
				group.Tooltip = &tooltip
			}
			items, err := shownActions(item.Group.Items, answers[i].Items)
			if err != nil {
				return nil, err
			}
			group.Group = items
			shown = append(shown, schema.ActionItem{Group: &group})
		}
	}

	return shown, nil
}

func shownAction(ctx context.Context, action *bind.Action) (schema.Action, error) {
	answer, err := answerAction(ctx, action)
	if err != nil {
		return action.Schema, err
	}

	return answer.action(action)
}

func (a actionAnswer) action(action *bind.Action) (schema.Action, error) {
	shown := action.Schema
	if a.Label != nil {
		shown.Label = *a.Label
	}
	for key, field := range map[string]**string{
		"tooltip":                &shown.Tooltip,
		"pastLabel":              &shown.PastLabel,
		"modalHeading":           &shown.ModalHeading,
		"modalDescription":       &shown.ModalDescription,
		"modalSubmitActionLabel": &shown.ModalSubmitActionLabel,
	} {
		if text, ok := a.Texts[key]; ok {
			*field = &text
		}
	}
	if a.Modal != nil {
		modal, err := a.Modal.Form(schema.Form{Components: shown.Schema})
		if err != nil {
			return shown, err
		}
		shown.Schema = modal.Components
	}
	if a.Access != nil {
		shown.Schema = bind.Fill(a.Access.Form(schema.Form{Components: shown.Schema}), a.Defaults).Components
	}
	shown.OptionLabels = a.Labels
	if a.Content != nil {
		content, err := a.Content.Infolist(action.Content.Schema)
		if err != nil {
			return shown, err
		}
		shown.ModalContent = &content
	}
	if len(action.Footers) > 0 {
		shown.ExtraFooterActions = make([]schema.Action, len(action.Footers))
		for i, footer := range action.Footers {
			var err error
			if shown.ExtraFooterActions[i], err = a.Footers[i].action(footer); err != nil {
				return shown, err
			}
		}
	}

	return shown, nil
}

func translate(ctx context.Context, key string, replace map[string]string) string {
	if panel, ok := ctx.Value(panelKey{}).(*panel); ok {
		return panel.trans(ctx, key, replace)
	}
	translator, err := english()
	if err != nil {
		return key
	}

	return localize.Replace(translator.Message(ctx, key), replace)
}

var english = sync.OnceValues(messages.New)

// A footer action is found under its parent's name, as publish.schedule-post.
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

// The column took its action from the type's name before the resource read the name that the action sets.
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
	Changes []FieldChange
	// ActionChanges are what the action reported with action.Changed that it
	// changed of the record beyond the form's fields.
	ActionChanges []ActionChange
	Panel         string
	Resource      string
	Key           any
	Title         string
	// Action is the action's name, such as "publish".
	Action string
	Actor  string
	Origin Origin
}

// BulkActionRan is a bulk action's run on one of the records that it ran on.
type BulkActionRan struct {
	Changes []FieldChange
	// ActionChanges are what the action reported with action.Changed that it
	// changed of the record beyond the form's fields.
	ActionChanges []ActionChange
	Batch         string
	Panel         string
	Resource      string
	Key           any
	Title         string
	Action        string
	Actor         string
	Origin        Origin
}

// ResourceActionRan is the run of a resource's action on no record, such as
// one of its list's header.
type ResourceActionRan struct {
	Panel    string
	Resource string
	// Action is the action's name, such as "sync-partner-feed".
	Action string
	Actor  string
	Origin Origin
}

// PageActionRan is the run of a header action of a schema page, a custom
// page or a dashboard.
type PageActionRan struct {
	Panel string
	// Page is the page's path under the panel, such as website/settings,
	// and empty for the home dashboard.
	Page   string
	Action string
	Actor  string
	Origin Origin
}

// PanelActionRan is the run of an action of the panel itself, such as one of
// its user menu.
type PanelActionRan struct {
	Panel  string
	Action string
	Actor  string
	Origin Origin
}
