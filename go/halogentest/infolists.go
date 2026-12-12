package halogentest

import (
	"encoding/json/v2"
	"reflect"
	"strings"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// InfolistPage is a page that shows a record's entries, as a test reads it: a View page's
// infolist, or the form of another page, whose entries show beside its fields. Its assertions
// report a failure on the test with the page's component and URL, and return the page for
// chaining:
//
//	halogentest.ReadInfolist(t, admin.Get("/admin/forge/posts/2")).
//		AssertInfolistEntryState("fee", 2000000).
//		AssertInfolistEntryHidden("reviewed_by")
type InfolistPage struct {
	form *FormPage
}

// ReadInfolist reads response, an Inertia page that a panel rendered, after checking it against
// the contract as [ReadFormPage] does.
func ReadInfolist(t testing.TB, response *webtest.Response) *InfolistPage {
	t.Helper()

	return &InfolistPage{form: ReadFormPage(t, response)}
}

// Entry returns the entry name, the name of its column, as title, of its relationship's column, as
// author.name, or of its computed state, inside a layout or not, with its props, such as
// entry["numeric"]. It stops the test when the page has no such entry.
func (p *InfolistPage) Entry(name string) map[string]any {
	p.form.t.Helper()
	entry, _, found := findEntry(p.components(), name, "")
	if !found {
		var names []string
		entryNames(p.components(), &names)
		p.form.fatal("want the page to have the entry %s, but it has %v", name, names)
	}

	return entry
}

// AssertInfolistEntryExists fails the test unless the page has the entry name.
func (p *InfolistPage) AssertInfolistEntryExists(name string) *InfolistPage {
	p.form.t.Helper()
	p.Entry(name)

	return p
}

// AssertInfolistEntryHidden fails the test unless the page hides the entry name: its VisibleFor
// leaves it out of the page, or its HiddenOn or a layout around it hides it on the page's
// operation, so that the page receives nothing of its state.
func (p *InfolistPage) AssertInfolistEntryHidden(name string) *InfolistPage {
	p.form.t.Helper()
	if p.isShown(p.components(), name) {
		p.form.fail("want the page to hide the entry %s, but it shows it", name)
	}
	if _, sent := p.record()[name]; sent {
		p.form.fail("want the page to send nothing of the hidden entry %s, but its record holds it", name)
	}

	return p
}

// AssertInfolistEntryState fails the test unless the page shows the entry name with the state
// expected, compared as JSON, as the record's column or the entry's computed state gives it. A
// lazy section's entries load once it shows, apart from the page: read them from the reload of
// lazyEntries.<section>.
func (p *InfolistPage) AssertInfolistEntryState(name string, expected any) *InfolistPage {
	p.form.t.Helper()
	p.Entry(name)
	if _, lazy, _ := findEntry(p.components(), name, ""); lazy != "" {
		p.form.fail("want the state of the entry %s, whose lazy section loads once it shows: read lazyEntries.%s.values.%s from the page's reload of lazyEntries.%s", name, lazy, name, lazy)

		return p
	}
	if !p.isShown(p.components(), name) {
		p.form.fail("want the page to show the entry %s, but it hides it", name)
	}
	data, err := json.Marshal(expected)
	if err != nil {
		p.form.fatal("the expected state of the entry %s isn't JSON: %v", name, err)
	}
	want, err := decode(data)
	if err != nil {
		p.form.fatal("the expected state of the entry %s isn't JSON: %v", name, err)
	}
	if actual, sent := p.record()[name]; !sent || !reflect.DeepEqual(want, actual) {
		shown := "nothing"
		if sent {
			shown = encode(actual)
		}
		p.form.fail("want the entry %s to show %s, but it shows %s", name, encode(want), shown)
	}

	return p
}

// components returns the components that hold the page's entries: the View page's infolist, or
// else the page's form.
func (p *InfolistPage) components() []any {
	p.form.t.Helper()
	if components, ok := dig(p.form.props, "resource", "infolist", "components").([]any); ok && p.form.page.Component == "Halogen/Resources/View" {
		return components
	}

	return p.form.components()
}

// record returns the page's record.
func (p *InfolistPage) record() map[string]any {
	record, _ := p.form.props["record"].(map[string]any)

	return record
}

// isShown reports whether the page shows the entry name among components: the entry and every
// layout around it are shown on the page's operation.
func (p *InfolistPage) isShown(components []any, name string) bool {
	operation := p.operation()
	for _, item := range components {
		component, _ := item.(map[string]any)
		if includes(component["hiddenOn"], operation) {
			continue
		}
		if component["name"] == name && isEntry(component) {
			return true
		}
		children, _ := component["children"].([]any)
		if p.isShown(children, name) {
			return true
		}
	}

	return false
}

// operation returns the operation of the page.
func (p *InfolistPage) operation() schema.Operation {
	switch p.form.page.Component {
	case "Halogen/Resources/View":
		return schema.OperationView
	case "Halogen/Resources/Edit":
		return schema.OperationEdit
	}

	return schema.OperationCreate
}

// isEntry reports whether component is an entry, which shows a value and writes nothing.
func isEntry(component map[string]any) bool {
	name, _ := component["component"].(string)

	return strings.HasSuffix(name, "Entry")
}

// findEntry returns the entry name among components, or among a layout's children, with the key
// of the innermost lazy section around it, starting from lazy.
func findEntry(components []any, name, lazy string) (map[string]any, string, bool) {
	for _, item := range components {
		component, _ := item.(map[string]any)
		if component["name"] == name && isEntry(component) {
			return component, lazy, true
		}
		inner := lazy
		if key, ok := component["lazy"].(string); ok {
			inner = key
		}
		children, _ := component["children"].([]any)
		if entry, at, found := findEntry(children, name, inner); found {
			return entry, at, true
		}
	}

	return nil, "", false
}

// entryNames adds the names of the entries among components to names.
func entryNames(components []any, names *[]string) {
	for _, item := range components {
		component, _ := item.(map[string]any)
		if name, ok := component["name"].(string); ok && isEntry(component) {
			*names = append(*names, name)
		}
		children, _ := component["children"].([]any)
		entryNames(children, names)
	}
}
