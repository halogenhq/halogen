package halogentest

import (
	"encoding/json/jsontext"
	"encoding/json/v2"
	"slices"
	"testing"

	"go.laravel.com/webtest"

	"halogenhq.dev/halogen/schema"
)

// listAssertions are the assertions on a table of records that a list page
// and a relation manager's table share: the records that the table shows
// and counts, its columns and filters, what its rows let the user do, and
// its toolbar's and header's actions. L is the type that embeds them, which
// each assertion returns. A record is named by its route key, an id or a
// slug, of any type that writes it.
type listAssertions[L any] struct {
	self  L
	table *table
}

// Keys returns the route keys of the table's records, in its order.
func (l *listAssertions[L]) Keys() []string {
	l.table.t.Helper()

	return l.table.keys()
}

// AssertCanSeeTableRecords asserts that the table shows the records whose
// route keys are keys.
func (l *listAssertions[L]) AssertCanSeeTableRecords(keys ...any) L {
	l.table.t.Helper()
	shown := l.table.keys()
	for _, key := range keys {
		if text := keyText(key); !slices.Contains(shown, text) {
			l.table.t.Errorf("expected %s to show the record %s, but it shows %v", l.table.name, text, shown)
		}
	}

	return l.self
}

// AssertCanNotSeeTableRecords asserts that the table doesn't show the
// records whose route keys are keys.
func (l *listAssertions[L]) AssertCanNotSeeTableRecords(keys ...any) L {
	l.table.t.Helper()
	shown := l.table.keys()
	for _, key := range keys {
		if text := keyText(key); slices.Contains(shown, text) {
			l.table.t.Errorf("expected %s not to show the record %s, but it shows %v", l.table.name, text, shown)
		}
	}

	return l.self
}

// AssertCountTableRecords asserts the number of records that the table
// matches, its paginator's total. A table that pages without counting, by
// number or by cursor, counts the rows of its page.
func (l *listAssertions[L]) AssertCountTableRecords(count int) L {
	l.table.t.Helper()
	records := l.table.records()
	actual := len(records.Data)
	if records.Total != nil {
		actual = *records.Total
	}
	if actual != count {
		l.table.t.Errorf("expected %s to have %d records, but it has %d", l.table.name, count, actual)
	}

	return l.self
}

// AssertTableColumnExists asserts that the table has the column name: a
// column of the model by its column's name, a relationship's by the names
// that its constructor gives, such as author__name or comments_count, and a
// computed one by the name that it was given.
func (l *listAssertions[L]) AssertTableColumnExists(name string) L {
	l.table.t.Helper()
	if names := l.table.componentNames("columns"); !slices.Contains(names, name) {
		l.table.t.Errorf("expected %s to have the column %s, but it has %v", l.table.name, name, names)
	}

	return l.self
}

// AssertTableFilterExists asserts that the table has the filter name, which
// reads filter[name]: a column's filter is named after the column, a
// relationship's after the relationship, and a query filter as it was
// constructed.
func (l *listAssertions[L]) AssertTableFilterExists(name string) L {
	l.table.t.Helper()
	if names := l.table.componentNames("filters"); !slices.Contains(names, name) {
		l.table.t.Errorf("expected %s to have the filter %s, but it has %v", l.table.name, name, names)
	}

	return l.self
}

// AssertRecordAllowed asserts that the table lets the user ability the
// record whose route key is key, as its can prop tells the table: view,
// update or delete.
func (l *listAssertions[L]) AssertRecordAllowed(ability schema.RecordAbility, key any) L {
	l.table.t.Helper()
	l.table.assertAbility(ability, key, true)

	return l.self
}

// AssertRecordForbidden asserts that the table doesn't let the user ability
// the record whose route key is key: the policy denies it, so the request
// would be refused.
func (l *listAssertions[L]) AssertRecordForbidden(ability schema.RecordAbility, key any) L {
	l.table.t.Helper()
	l.table.assertAbility(ability, key, false)

	return l.self
}

// RecordActionState returns the state of the action named name on the row
// of the record whose route key is key, failing when the row hides it:
// whether it is disabled, its tooltip and URL, and the record's version,
// which CallActionAsShown takes.
func (l *listAssertions[L]) RecordActionState(key any, name string) schema.RecordActionState {
	l.table.t.Helper()
	states := l.table.rowActions(key)
	state, ok := states[name]
	if !ok {
		l.table.t.Fatalf("expected the row %s of %s to show the %s action, but it shows %v", keyText(key), l.table.name, name, stateNames(states))
	}

	return state
}

// AssertRecordActionVisible asserts that the row of the record whose route
// key is key shows the action named name, enabled or not.
func (l *listAssertions[L]) AssertRecordActionVisible(key any, name string) L {
	l.table.t.Helper()
	l.RecordActionState(key, name)

	return l.self
}

// AssertRecordActionHidden asserts that the row of the record whose route
// key is key doesn't show the action named name.
func (l *listAssertions[L]) AssertRecordActionHidden(key any, name string) L {
	l.table.t.Helper()
	if _, ok := l.table.rowActions(key)[name]; ok {
		l.table.t.Fatalf("expected the row %s of %s to hide the %s action, but it shows it", keyText(key), l.table.name, name)
	}

	return l.self
}

// AssertRecordActionDisabled asserts that the row of the record whose route
// key is key shows the action named name disabled, with tooltip as its
// tooltip when tooltip isn't empty, such as the policy's denial.
func (l *listAssertions[L]) AssertRecordActionDisabled(key any, name, tooltip string) L {
	l.table.t.Helper()
	state := l.RecordActionState(key, name)
	if state.Disabled == nil || !*state.Disabled {
		l.table.t.Fatalf("expected the %s action to be disabled on the row %s of %s, but it is enabled", name, keyText(key), l.table.name)
	}
	if tooltip != "" && (state.Tooltip == nil || *state.Tooltip != tooltip) {
		l.table.t.Fatalf("expected the %s action's tooltip on the row %s of %s to be %q, but it is %v", name, keyText(key), l.table.name, tooltip, state.Tooltip)
	}

	return l.self
}

// AssertRecordActionEnabled asserts that the row of the record whose route
// key is key shows the action named name, enabled.
func (l *listAssertions[L]) AssertRecordActionEnabled(key any, name string) L {
	l.table.t.Helper()
	if state := l.RecordActionState(key, name); state.Disabled != nil && *state.Disabled {
		l.table.t.Fatalf("expected the %s action to be enabled on the row %s of %s, but it is disabled", name, keyText(key), l.table.name)
	}

	return l.self
}

// AssertRecordActionHasURL asserts that the action named name leads to url
// on the row of the record whose route key is key, as a URL action or a
// built-in that opens a page does.
func (l *listAssertions[L]) AssertRecordActionHasURL(key any, name, url string) L {
	l.table.t.Helper()
	if state := l.RecordActionState(key, name); state.URL == nil || *state.URL != url {
		l.table.t.Fatalf("expected the %s action on the row %s of %s to lead to %q, but it leads to %v", name, keyText(key), l.table.name, url, state.URL)
	}

	return l.self
}

// AssertCellDisabled asserts that the cell of the column name on the row of
// the record whose route key is key is read-only, as the column's
// DisabledFunc makes it.
func (l *listAssertions[L]) AssertCellDisabled(key any, name string) L {
	l.table.t.Helper()
	if state := l.table.cell(key, name); state.Disabled == nil || !*state.Disabled {
		l.table.t.Errorf("expected the %s cell of the record %s to be read-only, but it is editable", name, keyText(key))
	}

	return l.self
}

// AssertCellEnabled asserts that the cell of the column name on the row of
// the record whose route key is key is editable.
func (l *listAssertions[L]) AssertCellEnabled(key any, name string) L {
	l.table.t.Helper()
	if state := l.table.cell(key, name); state.Disabled != nil && *state.Disabled {
		l.table.t.Errorf("expected the %s cell of the record %s to be editable, but it is read-only", name, keyText(key))
	}

	return l.self
}

// AssertCellLabel asserts that the cell of the column name on the row of
// the record whose route key is key shows label for its value, as a select
// over related records does.
func (l *listAssertions[L]) AssertCellLabel(key any, name, label string) L {
	l.table.t.Helper()
	if state := l.table.cell(key, name); state.Label == nil || *state.Label != label {
		l.table.t.Errorf("expected the %s cell of the record %s to show %q, but its state is %+v", name, keyText(key), label, state)
	}

	return l.self
}

// AssertBulkActionVisible asserts that the table offers the toolbar action
// named name on the selected records: the toolbar holds it, in a group or
// not, and a record of the page allows it.
func (l *listAssertions[L]) AssertBulkActionVisible(name string) L {
	l.table.t.Helper()
	l.table.assertBulkAction(name, true)

	return l.self
}

// AssertBulkActionHidden asserts that the table doesn't offer the toolbar
// action named name: no record of the page allows it.
func (l *listAssertions[L]) AssertBulkActionHidden(name string) L {
	l.table.t.Helper()
	l.table.assertBulkAction(name, false)

	return l.self
}

// AssertBulkActionAllowed asserts that the table lets the toolbar action
// named name run on the record whose route key is key.
func (l *listAssertions[L]) AssertBulkActionAllowed(key any, name string) L {
	l.table.t.Helper()
	if !slices.Contains(l.table.bulkAllowed(key), name) {
		l.table.t.Fatalf("expected %s to let the %s action run on the record %s, but it doesn't", l.table.name, name, keyText(key))
	}

	return l.self
}

// AssertBulkActionNotAllowed asserts that the table doesn't let the toolbar
// action named name run on the record whose route key is key.
func (l *listAssertions[L]) AssertBulkActionNotAllowed(key any, name string) L {
	l.table.t.Helper()
	if slices.Contains(l.table.bulkAllowed(key), name) {
		l.table.t.Fatalf("expected %s not to let the %s action run on the record %s, but it does", l.table.name, name, keyText(key))
	}

	return l.self
}

// AssertHeaderActionVisible asserts that the table's header shows the
// action named name, such as create, attach or associate.
func (l *listAssertions[L]) AssertHeaderActionVisible(name string) L {
	l.table.t.Helper()
	if shown := actionNames(l.table.t, l.table.resource().Table.HeaderActions); !slices.Contains(shown, name) {
		l.table.t.Fatalf("expected the header of %s to show the %s action, but it shows %v", l.table.name, name, shown)
	}

	return l.self
}

// AssertHeaderActionHidden asserts that the table's header doesn't show the
// action named name.
func (l *listAssertions[L]) AssertHeaderActionHidden(name string) L {
	l.table.t.Helper()
	if shown := actionNames(l.table.t, l.table.resource().Table.HeaderActions); slices.Contains(shown, name) {
		l.table.t.Fatalf("expected the header of %s to hide the %s action, but it shows it", l.table.name, name)
	}

	return l.self
}

// AssertActionHasLabel asserts the label of the action named name among
// the table's record, toolbar and header actions.
func (l *listAssertions[L]) AssertActionHasLabel(name, label string) L {
	l.table.t.Helper()
	assertActionLabel(l.table.t, l.table.actionLists(), name, label)

	return l.self
}

// ListPage is a resource's list page as a test reads it, whose assertions
// read its table:
//
//	halogentest.ReadList(t, editor.Get("/admin/forge/posts")).
//		AssertCanSeeTableRecords(58).
//		AssertRecordActionVisible(58, "publish")
type ListPage struct {
	listAssertions[*ListPage]
}

// ReadList returns the list page that response holds, a resource's list
// page or a partial reload of its table, failing t when the page breaks the
// contract or holds no records. A list whose table loads after the page
// holds them once LoadTable has loaded it.
func ReadList(t testing.TB, response *webtest.Response) *ListPage {
	t.Helper()
	p := listPage(t, response)
	if _, ok := p.Props["records"]; !ok {
		t.Fatal("expected the list page to hold its records, but its table loads after the page: read LoadTable's response")
	}
	list := &ListPage{}
	list.self, list.table = list, &table{t: t, name: "the list", props: p.Props}

	return list
}

// listPage returns the list page that response holds, failing t on another
// page and on props that the contract refuses.
func listPage(t testing.TB, response *webtest.Response) *page {
	t.Helper()
	p, err := readPage(response)
	if err != nil {
		t.Fatalf("expected a list page: %v", err)
	}
	if p.Component != "Halogen/Resources/Index" {
		t.Fatalf("expected a list page, but the page is %s", p.Component)
	}
	isPartial := response.Request != nil && response.Request.Header.Get("X-Inertia-Partial-Component") != ""
	if problems := checkPage(p, isPartial); len(problems) > 0 {
		t.Fatalf("the list page breaks the contract: %v", problems)
	}

	return p
}

// listRecords are the records of a table, and its paginator's total, which
// a table that pages without counting has none of.
type listRecords struct {
	Data  []map[string]jsontext.Value `json:"data"`
	Total *int                        `json:"total"`
}

// keyText returns key as the page writes a route key, a URL's segment
// spells it and an object of the page names a record by it: a string as it
// is, and any other value as JSON, as 5 for the number 5.
func keyText(key any) string {
	text, _ := json.Marshal(key)
	var plain string
	if json.Unmarshal(text, &plain) == nil {
		return plain
	}

	return string(text)
}

// stateNames returns the names of states, sorted.
func stateNames(states map[string]schema.RecordActionState) []string {
	names := make([]string, 0, len(states))
	for name := range states {
		names = append(names, name)
	}
	slices.Sort(names)

	return names
}
