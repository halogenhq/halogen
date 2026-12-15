package halogentest

import (
	"encoding/json/v2"
	"net/url"
	"slices"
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
// of the record whose route key is key, as the modal reads it while it opens:
// its heading, its description, its content and the input its fields start
// from. The resource's list is at resource, such as /admin/posts, or a
// relation manager at /admin/staff/3/relations/posts.
func ActionModal(t testing.TB, browser *webtest.Client, resource, name string, key any) schema.ActionModal {
	t.Helper()
	response := getActionModal(browser, resource, key, url.Values{"action": {name}}).AssertOK()
	var modal schema.ActionModal
	readDefinition(t, response, DefinitionActionModal, &modal)

	return modal
}

// getActionModal reads the action's modal that query names on the record
// whose route key is key, of the resource or relation manager at resource.
func getActionModal(browser *webtest.Client, resource string, key any, query url.Values) *webtest.Response {
	return browser.WithHeader("Accept", "application/json").
		Get(resource + "/" + url.PathEscape(keyText(key)) + "/action-modal?" + query.Encode())
}

// CallBulkAction runs the toolbar action named name of the resource whose
// list is at resource, such as /admin/posts, on the records whose route
// keys are keys, with input as the modal's values. The flash of the page
// that the run goes back to holds each record's outcome, which
// AssertOutcome reads.
func CallBulkAction(browser *webtest.Client, resource, name string, keys []any, input any) *webtest.Response {
	if input == nil {
		input = map[string]any{}
	}

	return browser.PostJSON(resource+"/bulk-actions/"+url.PathEscape(name), map[string]any{"keys": keyTexts(keys), "input": input})
}

// AssertRecordActionVisible fails t unless page, an edit or View page,
// shows the action named name in its header, and returns the action's state
// on the page's record. A list's rows have ReadList's.
func AssertRecordActionVisible(t testing.TB, page *webtest.Response, name string) schema.RecordActionState {
	t.Helper()
	state, ok := pageActionStates(t, page)[name]
	if !ok {
		t.Fatalf("the page doesn't show the %s action on its record", name)
	}

	return state
}

// AssertRecordActionHidden fails t when page, an edit or View page, shows
// the action named name in its header.
func AssertRecordActionHidden(t testing.TB, page *webtest.Response, name string) {
	t.Helper()
	if _, ok := pageActionStates(t, page)[name]; ok {
		t.Fatalf("the page shows the %s action on its record", name)
	}
}

// AssertRecordActionDisabled fails t unless page, an edit or View page,
// shows the action named name disabled in its header, with tooltip as its
// tooltip when tooltip isn't empty, such as the policy's denial.
func AssertRecordActionDisabled(t testing.TB, page *webtest.Response, name, tooltip string) {
	t.Helper()
	state := AssertRecordActionVisible(t, page, name)
	if state.Disabled == nil || !*state.Disabled {
		t.Fatalf("the %s action is enabled on the page's record", name)
	}
	if tooltip != "" && (state.Tooltip == nil || *state.Tooltip != tooltip) {
		t.Fatalf("the %s action's tooltip on the page's record is %v, not %q", name, state.Tooltip, tooltip)
	}
}

// AssertRecordActionEnabled fails t unless page, an edit or View page,
// shows the action named name enabled in its header.
func AssertRecordActionEnabled(t testing.TB, page *webtest.Response, name string) {
	t.Helper()
	state := AssertRecordActionVisible(t, page, name)
	if state.Disabled != nil && *state.Disabled {
		t.Fatalf("the %s action is disabled on the page's record", name)
	}
}

// AssertRecordActionHasURL fails t unless the action named name in the
// header of page, an edit or View page, leads to want, as a URL action or a
// built-in that opens a page does.
func AssertRecordActionHasURL(t testing.TB, page *webtest.Response, name, want string) {
	t.Helper()
	state := AssertRecordActionVisible(t, page, name)
	if state.URL == nil || *state.URL != want {
		t.Fatalf("the %s action on the page's record leads to %v, not %q", name, state.URL, want)
	}
}

// AssertOutcome fails t unless the flash of page, the page that a bulk run
// went back to, says that the run's outcome on the record whose route key
// is key is want, and returns the record's outcome, with its reason.
func AssertOutcome(t testing.TB, page *webtest.Response, key any, want schema.Outcome) schema.RecordOutcome {
	t.Helper()
	var outcome schema.BulkOutcome
	readPart(t, page.Flash[any]("bulkOutcome"), &outcome)
	text := keyText(key)
	at := slices.IndexFunc(outcome.Records, func(record schema.RecordOutcome) bool { return record.Key == text })
	if at < 0 {
		t.Fatalf("the bulk run's outcome has no record %s", text)
	}
	if got := outcome.Records[at].Outcome; got != want {
		t.Fatalf("the bulk run's outcome on the record %s is %s, not %s", text, got, want)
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

// pageActionStates returns the states of the actions in the header of page,
// an edit or View page, on its record, by their names.
func pageActionStates(t testing.TB, page *webtest.Response) map[string]schema.RecordActionState {
	t.Helper()
	var states map[string]schema.RecordActionState
	readPart(t, page.Prop[any]("actionStates"), &states)

	return states
}

// keyTexts returns keys as the page writes route keys.
func keyTexts(keys []any) []string {
	texts := make([]string, len(keys))
	for i, key := range keys {
		texts[i] = keyText(key)
	}

	return texts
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
