package halogentest

import (
	"encoding/json/v2"
	"net/url"
	"slices"
	"strings"
	"testing"

	"go.laravel.com/eventtest"
	"go.laravel.com/webtest"

	"halogenhq.dev/halogen"
	"halogenhq.dev/halogen/schema"
)

// ActionEvent is the event of an action's run, which a panel dispatches
// inside the run's transaction.
type ActionEvent interface {
	halogen.ActionRan | halogen.BulkActionRan
}

// CallAction runs the action named name on the record whose page is at
// record, such as /admin/posts/5, with input as the modal's values, as the
// browser that the page's trigger runs it from:
//
//	halogentest.CallAction(editor, "/admin/forge/posts/5", "publish", nil).AssertFound()
func CallAction(browser *webtest.Client, record, name string, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.PostJSON(record+"/actions/"+url.PathEscape(name), input)
}

// CallActionAsShown runs the action named name on the record whose page is
// at record, as CallAction does, from the record's version as the page
// showed it, which an action that requires the version compares with the
// record's: the version of the action's state that
// AssertRecordActionVisible returns.
func CallActionAsShown(browser *webtest.Client, record, name string, version schema.RecordVersion, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}
	query := url.Values{"version": {version.String()}}

	return browser.PostJSON(record+"/actions/"+url.PathEscape(name)+"?"+query.Encode(), input)
}

// CallResourceAction runs the action named name that runs on no record, of
// the resource whose list is at resource, such as /admin/posts, with input
// as the modal's values, as a page's header or the table's toolbar runs it:
//
//	halogentest.CallResourceAction(editor, "/admin/forge/posts", "sync-partner-feed", nil).AssertFound()
func CallResourceAction(browser *webtest.Client, resource, name string, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.PostJSON(resource+"/actions/"+url.PathEscape(name), input)
}

// ActionModal returns what the modal of the record action named name shows
// of the record whose route key is key, as the page at page, such as
// /admin/posts or /admin/posts/5/edit, loads it as the modal opens: its
// heading, its description and the input its fields start from.
func ActionModal(t testing.TB, browser *webtest.Client, page, name, key string) schema.ActionModal {
	t.Helper()
	query := url.Values{"action": {name}, "record": {key}}
	reloaded := browser.Get(page + "?" + query.Encode()).AssertOK().ReloadOnly("actionModal").AssertOK()
	var modal schema.ActionModal
	readPart(t, reloaded.Prop[any]("actionModal"), &modal)

	return modal
}

// DefinitionFormActionResult is the contract's definition of what a form action changed in its
// form, with its toast and where it leads.
const DefinitionFormActionResult = "schema.schema.json#/$defs/FormActionResult"

// CallFormAction runs the form action named name of the resource whose list is at resource,
// such as /admin/forge/posts, over state, the create form's, or the edit form's of the record
// whose route key is key when key isn't "", as the browser sends it from browser. Its answer
// reads what the action set in the form, and its Response the toast and where it leads, as
// AssertJSONPath("notification.status", "warning"):
//
//	halogentest.CallFormAction(t, editor, "/admin/forge/posts", "publish-now", "5", state).
//		AssertSet("published", true)
func CallFormAction(t testing.TB, browser *webtest.Client, resource, name, key string, state map[string]any) *FormStateResponse {
	t.Helper()
	body := map[string]any{"action": "create", "state": state}
	if key != "" {
		body["action"], body["key"] = "update", key
	}
	response := browser.PostJSON(strings.TrimSuffix(resource, "/")+"/form-actions/"+name, body)

	return &FormStateResponse{t: t, Response: response, definition: DefinitionFormActionResult}
}

// CallBulkAction runs the toolbar action named name of the resource whose
// list is at resource, such as /admin/posts, on the records whose route
// keys are keys, with input as the modal's values. The flash of the page
// that the run goes back to holds each record's outcome, which
// AssertOutcome reads.
func CallBulkAction(browser *webtest.Client, resource, name string, keys []string, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.PostJSON(resource+"/bulk-actions/"+url.PathEscape(name), map[string]any{"keys": keys, "input": input})
}

// AssertRecordActionVisible fails t unless page shows the action named name
// on the record whose route key is key: a row of the list, or with key ""
// the record of an edit or View page, whose header shows it.
func AssertRecordActionVisible(t testing.TB, page *webtest.Response, key, name string) schema.RecordActionState {
	t.Helper()
	state, ok := recordActionState(t, page, key, name)
	if !ok {
		t.Fatalf("the page doesn't show the %s action on %s", name, recordName(key))
	}

	return state
}

// AssertRecordActionHidden fails t when page shows the action named name on
// the record whose route key is key, or with key "" in a record page's
// header.
func AssertRecordActionHidden(t testing.TB, page *webtest.Response, key, name string) {
	t.Helper()
	if _, ok := recordActionState(t, page, key, name); ok {
		t.Fatalf("the page shows the %s action on %s", name, recordName(key))
	}
}

// AssertRecordActionDisabled fails t unless page shows the action named
// name disabled on the record whose route key is key, with tooltip as its
// tooltip when tooltip isn't empty, such as the policy's denial.
func AssertRecordActionDisabled(t testing.TB, page *webtest.Response, key, name, tooltip string) {
	t.Helper()
	state := AssertRecordActionVisible(t, page, key, name)
	if state.Disabled == nil || !*state.Disabled {
		t.Fatalf("the %s action is enabled on %s", name, recordName(key))
	}
	if tooltip != "" && (state.Tooltip == nil || *state.Tooltip != tooltip) {
		t.Fatalf("the %s action's tooltip on %s is %v, not %q", name, recordName(key), state.Tooltip, tooltip)
	}
}

// AssertRecordActionEnabled fails t unless page shows the action named name
// on the record whose route key is key, enabled.
func AssertRecordActionEnabled(t testing.TB, page *webtest.Response, key, name string) {
	t.Helper()
	state := AssertRecordActionVisible(t, page, key, name)
	if state.Disabled != nil && *state.Disabled {
		t.Fatalf("the %s action is disabled on %s", name, recordName(key))
	}
}

// AssertRecordActionURL fails t unless the action named name leads to want
// on the record whose route key is key, as a URL action or a built-in that
// opens a page does.
func AssertRecordActionURL(t testing.TB, page *webtest.Response, key, name, want string) {
	t.Helper()
	state := AssertRecordActionVisible(t, page, key, name)
	if state.URL == nil || *state.URL != want {
		t.Fatalf("the %s action on %s leads to %v, not %q", name, recordName(key), state.URL, want)
	}
}

// AssertBulkActionAllowed fails t unless the list on page lets the toolbar
// action named name run on the record whose route key is key.
func AssertBulkActionAllowed(t testing.TB, page *webtest.Response, key, name string) {
	t.Helper()
	if !slices.Contains(page.Prop[map[string][]string]("bulkActions")[key], name) {
		t.Fatalf("the list doesn't let the %s action run on the record %s", name, key)
	}
}

// AssertBulkActionNotAllowed fails t when the list on page lets the toolbar
// action named name run on the record whose route key is key.
func AssertBulkActionNotAllowed(t testing.TB, page *webtest.Response, key, name string) {
	t.Helper()
	if slices.Contains(page.Prop[map[string][]string]("bulkActions")[key], name) {
		t.Fatalf("the list lets the %s action run on the record %s", name, key)
	}
}

// AssertOutcome fails t unless the flash of page, the page that a bulk run
// went back to, says that the run's outcome on the record whose route key
// is key is want, and returns the record's outcome, with its reason.
func AssertOutcome(t testing.TB, page *webtest.Response, key string, want schema.Outcome) schema.RecordOutcome {
	t.Helper()
	var outcome schema.BulkOutcome
	readPart(t, page.Flash[any]("bulkOutcome"), &outcome)
	at := slices.IndexFunc(outcome.Records, func(record schema.RecordOutcome) bool { return record.Key == key })
	if at < 0 {
		t.Fatalf("the bulk run's outcome has no record %s", key)
	}
	if got := outcome.Records[at].Outcome; got != want {
		t.Fatalf("the bulk run's outcome on the record %s is %s, not %s", key, got, want)
	}

	return outcome.Records[at]
}

// AssertActionEvent fails t unless the panel dispatched an action event of
// type E that match accepts, as Laravel's event fake recorded it:
//
//	events := eventtest.New(client)
//	halogentest.CallAction(editor, "/admin/forge/posts/5", "publish", nil)
//	halogentest.AssertActionEvent(t, events, func(e halogen.ActionRan) bool { return e.Action == "publish" })
//
// Inside a database transaction, the fake records an event when the
// transaction commits, so a run that rolled back dispatched none.
func AssertActionEvent[E ActionEvent](t testing.TB, events *eventtest.Fake, match func(E) bool) {
	t.Helper()
	assertDispatched(t, "action", events, match)
}

// recordActionState returns what page says the action named name is on the
// record whose route key is key, or with key "" on a record page's record.
func recordActionState(t testing.TB, page *webtest.Response, key, name string) (schema.RecordActionState, bool) {
	t.Helper()
	var states map[string]schema.RecordActionState
	if key == "" {
		readPart(t, page.Prop[any]("actionStates"), &states)
	} else {
		var rows schema.RecordActionStates
		readPart(t, page.Prop[any]("recordActions"), &rows)
		states = rows[key]
	}
	state, ok := states[name]

	return state, ok
}

// readPart reads value, a part of a page as webtest decodes it, into the
// contract's type at target.
func readPart(t testing.TB, value, target any) {
	t.Helper()
	encoded, err := json.Marshal(value)
	if err == nil {
		err = json.Unmarshal(encoded, target)
	}
	if err != nil {
		t.Fatalf("the page's %T doesn't read: %v", target, err)
	}
}

// recordName names the record whose route key is key, or a record page's
// record for "".
func recordName(key string) string {
	if key == "" {
		return "the page's record"
	}

	return "the record " + key
}
