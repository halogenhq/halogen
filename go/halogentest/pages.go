package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"fmt"
	"maps"
	"reflect"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/web"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/internal/bind"
	"halogenhq.dev/halogen/internal/contract"
	"halogenhq.dev/halogen/internal/testhook"
	"halogenhq.dev/halogen/schema"
)

// The assertions on what a page offers the user: its header's actions and
// the toasts that the write it followed flashed. Each reads response, a page
// of the panel, checks its props and its flash against the contract, and
// fails t with what it expected and what the page holds. A list's table has
// its own, which ReadList gives.

// AssertHeaderActionVisible asserts that the header of a resource's page
// shows the action named name: an edit or View page's action that has a
// state on its record, such as delete, an action of the list's or the
// create page's that runs on no record and that the user may run, or the
// list table's, such as create.
func AssertHeaderActionVisible(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if shown := headerActions(t, response); !slices.Contains(shown, name) {
		t.Fatalf("expected the page's header to show the %s action, but it shows %v", name, shown)
	}
}

// AssertHeaderActionHidden asserts that the header of a resource's page
// hides the action named name.
func AssertHeaderActionHidden(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if shown := headerActions(t, response); slices.Contains(shown, name) {
		t.Fatalf("expected the page's header to hide the %s action, but it shows it", name)
	}
	assertDeclared(t, response.Request, readCheckedPage(t, response).Props, name)
}

var builtins = []bind.Builtin{
	bind.BuiltinView, bind.BuiltinEdit, bind.BuiltinDelete, bind.BuiltinRestore, bind.BuiltinForceDelete, bind.BuiltinCreate, bind.BuiltinReplicate,
	bind.BuiltinAttach, bind.BuiltinDetach, bind.BuiltinAssociate, bind.BuiltinDissociate, bind.BuiltinExport, bind.BuiltinImport,
}

// assertDeclared fails t when no part of the panel declares the action named
// name, which every page would hide, such as one that was renamed since.
func assertDeclared(t testing.TB, request *web.Request, props map[string]jsontext.Value, name string) {
	t.Helper()
	if request == nil || slices.Contains(builtins, bind.Builtin(name)) {
		return
	}
	declared := testhook.DeclaredActions(request)
	if declared == nil || slices.ContainsFunc(slices.Collect(maps.Values(declared)), func(names []string) bool { return slices.Contains(names, name) }) {
		return
	}
	var resource struct {
		Slug string `json:"slug"`
	}
	_ = json.Unmarshal(props["resource"], &resource, json.RejectUnknownMembers(false))
	owner, names := "the panel", slices.Concat(slices.Collect(maps.Values(declared))...)
	if own := declared[resource.Slug]; resource.Slug != "" && len(own) > 0 {
		owner, names = "the "+resource.Slug+" resource", slices.Clone(own)
	}
	slices.Sort(names)
	t.Fatalf("%s declares no action %s: it has %s", owner, name, strings.Join(slices.Compact(names), ", "))
}

// AssertActionHasLabel asserts the label of the action named name,
// wherever the page shows it: the table's record, toolbar or header
// actions, or the page's header.
func AssertActionHasLabel(t testing.TB, response *webtest.Response, name, label string) {
	t.Helper()
	p := readCheckedPage(t, response)
	lists := []jsontext.Value{p.Props["headerActions"]}
	if table, ok := tableOf(t, p); ok {
		lists = append(lists, table.actionLists()...)
	}
	assertActionLabel(t, lists, name, label)
}

// AssertNotified asserts that the page shows a toast of status whose title
// is title, whatever its body and actions, which AssertNotification checks. A
// write flashes its toasts for the page that it redirects to.
func AssertNotified(t testing.TB, response *webtest.Response, status schema.Status, title string) {
	t.Helper()
	toasts := readToasts(t, response)
	if !slices.ContainsFunc(toasts, func(toast schema.Notification) bool {
		return toast.Status == status && toast.Title == title
	}) {
		t.Fatalf("expected the %s toast %q, but the page shows %s", status, title, describeToasts(toasts))
	}
}

// AssertNotification asserts that the page shows notification as a toast,
// whole: its title, body, status, color and actions.
func AssertNotification(t testing.TB, response *webtest.Response, notification *halogen.Notification) {
	t.Helper()
	want := notification.Toast(t.Context())
	toasts := readToasts(t, response)
	if !slices.ContainsFunc(toasts, func(toast schema.Notification) bool { return reflect.DeepEqual(toast, want) }) {
		t.Fatalf("expected the toast %s, but the page shows %s", describeToast(want), describeToasts(toasts))
	}
}

// AssertNotNotified asserts that the page shows no toast: the write that it
// followed notified nobody.
func AssertNotNotified(t testing.TB, response *webtest.Response) {
	t.Helper()
	if toasts := readToasts(t, response); len(toasts) > 0 {
		t.Fatalf("expected no toast, but the page shows %s", describeToasts(toasts))
	}
}

// AssertActionHalted asserts that the action that the page followed halted:
// it went back to the page with a danger toast, which keeps its modal open
// with what the user entered, since its Handle failed with a client error,
// which rolled its writes back, or its result is a danger notification.
func AssertActionHalted(t testing.TB, response *webtest.Response) {
	t.Helper()
	toasts := readToasts(t, response)
	if !slices.ContainsFunc(toasts, func(toast schema.Notification) bool { return toast.Status == schema.StatusDanger }) {
		t.Fatalf("expected the action to halt with a danger toast, but the page shows %s", describeToasts(toasts))
	}
}

// ReadPage returns the props of the page that response holds, which pass
// the contract, read into P, the go/schema type of the page's props with
// the shared props that it embeds, such as schema.ResourcesIndexProps. It
// fails t when the page's props are another type's.
func ReadPage[P any](t testing.TB, response *webtest.Response) P {
	t.Helper()
	p := readCheckedPage(t, response)
	definition, err := contract.PageDefinition(p.Component)
	if err != nil {
		t.Fatal(err)
	}
	// The contract writes OAuth as Oauth.
	if name := reflect.TypeFor[P]().Name(); !strings.EqualFold(definition[strings.LastIndex(definition, "/")+1:], name) {
		t.Fatalf("expected a page whose props are %s, but the page is %s", name, p.Component)
	}
	own := maps.Clone(p.Props)
	for _, name := range contract.FrameworkProps {
		delete(own, name)
	}
	encoded, err := json.Marshal(own)
	if err != nil {
		t.Fatal(err)
	}
	var props P
	if err := json.Unmarshal(encoded, &props); err != nil {
		t.Fatalf("the props of the page %s don't read as %T: %v", p.Component, props, err)
	}

	return props
}

func readCheckedPage(t testing.TB, response *webtest.Response) *contract.Page {
	t.Helper()
	p, err := contract.ReadPage(response)
	if err != nil {
		t.Fatalf("expected a page of the panel: %v", err)
	}
	isPartial := response.Request != nil && response.Request.Header.Get("X-Inertia-Partial-Component") != ""
	if problems := contract.CheckPage(p, isPartial); len(problems) > 0 {
		t.Fatalf("the page %s breaks the contract: %v", p.Component, problems)
	}

	return p
}

func readToasts(t testing.TB, response *webtest.Response) []schema.Notification {
	t.Helper()
	p := readCheckedPage(t, response)
	var flash struct {
		Toasts []schema.Notification `json:"toasts"`
	}
	if len(p.Flash) > 0 && string(p.Flash) != "null" {
		if err := json.Unmarshal(p.Flash, &flash, json.RejectUnknownMembers(false)); err != nil {
			t.Fatalf("the page's flash doesn't read: %v", err)
		}
	}

	return flash.Toasts
}

func describeToasts(toasts []schema.Notification) string {
	if len(toasts) == 0 {
		return "none"
	}
	described := make([]string, len(toasts))
	for i, toast := range toasts {
		described[i] = describeToast(toast)
	}

	return fmt.Sprint(described)
}

func describeToast(toast schema.Notification) string {
	if toast.Body == nil {
		return fmt.Sprintf("%s %q", toast.Status, toast.Title)
	}

	return fmt.Sprintf("%s %q (%q)", toast.Status, toast.Title, *toast.Body)
}

func headerActions(t testing.TB, response *webtest.Response) []string {
	t.Helper()
	p := readCheckedPage(t, response)
	var shown []string
	header, headed := p.Props["headerActions"]
	if headed {
		shown = actionNames(t, header)
	}
	table, listed := tableOf(t, p)
	if !listed && !headed {
		t.Fatalf("expected a resource's page, but the page is %s", p.Component)
	}
	if listed {
		shown = append(shown, actionNames(t, table.resource().Table.HeaderActions)...)
	}

	return shown
}

type table struct {
	t     testing.TB
	name  string
	props map[string]jsontext.Value
	// Nil for a table that no request of the panel's answered.
	request *web.Request
}

func readTable(t testing.TB, response *webtest.Response) *table {
	t.Helper()
	p := readCheckedPage(t, response)
	listed, ok := tableOf(t, p)
	if !ok {
		t.Fatalf("expected a list page, but the page is %s", p.Component)
	}
	listed.request = response.Request

	return listed
}

func tableOf(t testing.TB, p *contract.Page) (*table, bool) {
	if _, ok := p.Props["can"]; !ok {
		return nil, false
	}

	return &table{t: t, name: "the list", props: p.Props}, true
}

type tableResource struct {
	RecordRouteKeyName string `json:"recordRouteKeyName"`
	Table              struct {
		RecordActions  jsontext.Value `json:"recordActions"`
		ToolbarActions jsontext.Value `json:"toolbarActions"`
		HeaderActions  jsontext.Value `json:"headerActions"`
		Columns        []struct {
			Name string `json:"name"`
		} `json:"columns"`
		Filters []struct {
			Name string `json:"name"`
		} `json:"filters"`
	} `json:"table"`
}

func (tb *table) resource() tableResource {
	tb.t.Helper()
	var resource tableResource
	if err := json.Unmarshal(tb.props["resource"], &resource, json.RejectUnknownMembers(false)); err != nil {
		tb.t.Fatalf("%s has no resource: %v", tb.name, err)
	}

	return resource
}

func (tb *table) actionLists() []jsontext.Value {
	resource := tb.resource()

	return []jsontext.Value{resource.Table.RecordActions, resource.Table.ToolbarActions, resource.Table.HeaderActions}
}

func (tb *table) records() listRecords {
	tb.t.Helper()
	var records listRecords
	if err := json.Unmarshal(tb.props["records"], &records, json.RejectUnknownMembers(false)); err != nil {
		tb.t.Fatalf("%s has no records: %v", tb.name, err)
	}

	return records
}

func (tb *table) keys() []string {
	tb.t.Helper()
	records := tb.records()
	name := tb.resource().RecordRouteKeyName
	keys := make([]string, 0, len(records.Data))
	for _, record := range records.Data {
		key, ok := record[name]
		if !ok {
			tb.t.Fatalf("a record of %s has no %s, its route key", tb.name, name)
		}
		keys = append(keys, keyText(key))
	}

	return keys
}

func (tb *table) componentNames(kind string) []string {
	tb.t.Helper()
	listed := tb.resource().Table
	var names []string
	switch kind {
	case "columns":
		for _, column := range listed.Columns {
			names = append(names, column.Name)
		}
	case "filters":
		for _, filter := range listed.Filters {
			names = append(names, filter.Name)
		}
	}

	return names
}

func (tb *table) rowActions(key any) map[string]schema.RecordActionState {
	tb.t.Helper()
	var rows schema.RecordActionStates
	if raw, ok := tb.props["recordActions"]; ok {
		if err := json.Unmarshal(raw, &rows); err != nil {
			tb.t.Fatalf("%s's recordActions don't read: %v", tb.name, err)
		}
	}

	return rows[keyText(key)]
}

func (tb *table) cell(key any, name string) schema.CellState {
	tb.t.Helper()
	index := slices.Index(tb.keys(), keyText(key))
	if index < 0 {
		tb.t.Fatalf("expected %s to show the record %s, but it doesn't", tb.name, keyText(key))
	}
	var cells map[string]schema.CellState
	if states, ok := tb.records().Data[index][schema.CellStates]; ok {
		if err := json.Unmarshal(states, &cells); err != nil {
			tb.t.Fatalf("the cells of the record %s don't read: %v", keyText(key), err)
		}
	}

	return cells[name]
}

func (tb *table) bulkAllowed(key any) []string {
	tb.t.Helper()
	var allows schema.BulkActionNames
	if raw, ok := tb.props["bulkActions"]; ok {
		if err := json.Unmarshal(raw, &allows); err != nil {
			tb.t.Fatalf("%s's bulkActions don't read: %v", tb.name, err)
		}
	}

	return allows[keyText(key)]
}

func (tb *table) assertAbility(ability schema.RecordAbility, key any, allowed bool) {
	tb.t.Helper()
	var can schema.RecordAbilities
	if err := json.Unmarshal(tb.props["can"], &can); err != nil {
		tb.t.Fatalf("%s has no can prop: %v", tb.name, err)
	}
	text := keyText(key)
	abilities, ok := can[text]
	if !ok {
		tb.t.Fatalf("expected %s to show the record %s, but it shows %v", tb.name, text, tb.keys())
	}
	if slices.Contains(abilities, ability) != allowed {
		verb := "allowed"
		if !allowed {
			verb = "forbidden"
		}
		tb.t.Fatalf("expected the user to be %s to %s the record %s in %s, but they may %v", verb, ability, text, tb.name, abilities)
	}
}

func (tb *table) assertBulkAction(name string, offered bool) {
	tb.t.Helper()
	listed := slices.Contains(actionNames(tb.t, tb.resource().Table.ToolbarActions), name)
	var allows schema.BulkActionNames
	if raw, ok := tb.props["bulkActions"]; ok {
		if err := json.Unmarshal(raw, &allows); err != nil {
			tb.t.Fatalf("%s's bulkActions don't read: %v", tb.name, err)
		}
	}
	allowed := false
	for _, names := range allows {
		allowed = allowed || slices.Contains(names, name)
	}
	switch {
	case offered && !listed:
		tb.t.Fatalf("expected the toolbar of %s to hold the %s action, but it holds %v", tb.name, name, actionNames(tb.t, tb.resource().Table.ToolbarActions))
	case offered && !allowed:
		tb.t.Fatalf("expected a record of %s to allow the %s action, but none does", tb.name, name)
	case !offered && listed && allowed:
		tb.t.Fatalf("expected %s not to offer the %s action, but a record allows it", tb.name, name)
	case !offered:
		assertDeclared(tb.t, tb.request, tb.props, name)
	}
}

func actionNames(t testing.TB, items jsontext.Value) []string {
	t.Helper()
	var names []string
	for _, action := range flattenActions(t, items) {
		names = append(names, action.Name)
	}

	return names
}

type listedAction struct {
	Name  string         `json:"name"`
	Label string         `json:"label"`
	Group jsontext.Value `json:"group"`
}

func flattenActions(t testing.TB, items jsontext.Value) []listedAction {
	t.Helper()
	if len(items) == 0 {
		return nil
	}
	var listed []listedAction
	if err := json.Unmarshal(items, &listed, json.RejectUnknownMembers(false)); err != nil {
		t.Fatalf("a list of actions doesn't read: %v", err)
	}
	var actions []listedAction
	for _, item := range listed {
		if len(item.Group) > 0 {
			actions = append(actions, flattenActions(t, item.Group)...)
			continue
		}
		actions = append(actions, item)
	}

	return actions
}

func assertActionLabel(t testing.TB, lists []jsontext.Value, name, label string) {
	t.Helper()
	var shown []string
	for _, list := range lists {
		for _, action := range flattenActions(t, list) {
			if action.Name == name {
				if action.Label != label {
					t.Fatalf("expected the %s action to be labelled %q, but it's %q", name, label, action.Label)
				}
				return
			}
			shown = append(shown, action.Name)
		}
	}
	t.Fatalf("expected the page to show the %s action, but it shows %v", name, shown)
}
