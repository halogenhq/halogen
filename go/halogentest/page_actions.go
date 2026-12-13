package halogentest

import (
	"encoding/json/v2"
	"maps"
	"slices"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// AssertPageActionVisible asserts that the header of a page, a schema page,
// a custom page or a dashboard, shows the action named name, and returns
// what it is for the user: the header shows an action that has a state.
func AssertPageActionVisible(t testing.TB, response *webtest.Response, name string) schema.RecordActionState {
	t.Helper()
	states := pageActionStates(t, response)
	state, ok := states[name]
	if !ok {
		t.Fatalf("expected the page's header to show the %s action, but it shows %v", name, slices.Sorted(maps.Keys(states)))
	}

	return state
}

// AssertPageActionHidden asserts that the header of a page hides the action
// named name, which its user may not see.
func AssertPageActionHidden(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if _, ok := pageActionStates(t, response)[name]; ok {
		t.Fatalf("expected the page's header to hide the %s action, but it shows it", name)
	}
}

// AssertPageActionEnabled asserts that the header of a page shows the action
// named name enabled.
func AssertPageActionEnabled(t testing.TB, response *webtest.Response, name string) {
	t.Helper()
	if state := AssertPageActionVisible(t, response, name); state.Disabled != nil && *state.Disabled {
		t.Fatalf("expected the page's %s action to be enabled, but it is disabled", name)
	}
}

// AssertPageActionDisabled asserts that the header of a page shows the
// action named name disabled, with tooltip as its tooltip when tooltip isn't
// empty, such as the policy's denial.
func AssertPageActionDisabled(t testing.TB, response *webtest.Response, name, tooltip string) {
	t.Helper()
	state := AssertPageActionVisible(t, response, name)
	if state.Disabled == nil || !*state.Disabled {
		t.Fatalf("expected the page's %s action to be disabled, but it is enabled", name)
	}
	if tooltip != "" && (state.Tooltip == nil || *state.Tooltip != tooltip) {
		t.Fatalf("expected the page's %s action to have the tooltip %q, but it has %v", name, tooltip, state.Tooltip)
	}
}

// pageActionStates returns the states of the page's header actions, by name.
func pageActionStates(t testing.TB, response *webtest.Response) map[string]schema.RecordActionState {
	t.Helper()
	p := readCheckedPage(t, response)
	states := map[string]schema.RecordActionState{}
	if raw, ok := p.Props["actionStates"]; ok {
		if err := json.Unmarshal(raw, &states); err != nil {
			t.Fatalf("the page's actionStates don't read: %v", err)
		}
	}

	return states
}
